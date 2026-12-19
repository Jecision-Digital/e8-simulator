//! `sim-cli run --spec` 的多套件分派（c2/c3/m1/g2/g3）。

use std::fs;
use std::path::{Path, PathBuf};

use sim_core::io::MeshView;
use sim_core::traits::SymmetricEigensolver;
use sim_geom::lattice::DecComplex;

use sim_search::backend::ComputeBackend;
use sim_search::hash::sha256_hex;
use sim_search::manifest::RunManifest;
use sim_search::spec::{SuiteSpec, TomlSubsetLoader};
use sim_search::vtu::write_mesh_vtu;

fn atomic_text(path: &Path, text: &[u8]) -> Result<(), String> {
    let tmp = path.with_file_name(format!(
        ".{}.{}.tmp",
        path.file_name().and_then(|v| v.to_str()).unwrap_or("out"),
        std::process::id()
    ));
    fs::write(&tmp, text).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|e| format!("rename {}: {e}", path.display()))?;
    Ok(())
}

fn vtu_from_dec(path: &Path, dec: &DecComplex) -> Result<(), String> {
    vtu_from_dec_with(path, dec, &[])
}

fn vtu_from_dec_with(
    path: &Path,
    dec: &DecComplex,
    extra: &[(&str, &[f64])],
) -> Result<(), String> {
    let weights = vec![1.0_f64; dec.vol.len()];
    let edge_u: Vec<u32> = dec.edges.iter().map(|(u, _)| *u as u32).collect();
    let edge_v: Vec<u32> = dec.edges.iter().map(|(_, v)| *v as u32).collect();
    let view = MeshView {
        coords_par: &dec.pos,
        coords_perp: &dec.pos,
        window_weight: &weights,
        star0: &dec.vol,
        edge_u: &edge_u,
        edge_v: &edge_v,
        star1: &dec.star1,
    };
    write_mesh_vtu(path, &view, extra).map_err(|e| format!("{e:?}"))
}

fn vtu_from_geo_with(
    path: &Path,
    geo: &sim_search::cg3_self_gravity::Geo,
    extra: &[(&str, &[f64])],
) -> Result<(), String> {
    let weights = vec![1.0_f64; geo.vol.len()];
    let edge_u: Vec<u32> = geo.edges.iter().map(|(u, _)| *u as u32).collect();
    let edge_v: Vec<u32> = geo.edges.iter().map(|(_, v)| *v as u32).collect();
    let view = MeshView {
        coords_par: &geo.pos,
        coords_perp: &geo.pos,
        window_weight: &weights,
        star0: &geo.vol,
        edge_u: &edge_u,
        edge_v: &edge_v,
        star1: &geo.star1,
    };
    write_mesh_vtu(path, &view, extra).map_err(|e| format!("{e:?}"))
}

fn snapshot(spec_text: &str, out_dir: &Path) -> Result<(), String> {
    atomic_text(&out_dir.join("spec.snapshot.toml"), spec_text.as_bytes())
}

fn write_manifest(
    out_dir: &Path,
    name: &str,
    kind: &str,
    spec_path: &Path,
    spec_sha: &str,
    backend: ComputeBackend,
) -> Result<(), String> {
    let mut manifest = RunManifest::new(
        name,
        kind,
        spec_path.display().to_string(),
        spec_sha,
        backend.backend_meta(),
    );
    let mut files: Vec<PathBuf> = fs::read_dir(out_dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    for file in files {
        manifest
            .push_artifact(&file)
            .map_err(|e| format!("{e:?}"))?;
    }
    manifest
        .write_to(out_dir.join("run_manifest.json"))
        .map_err(|e| format!("{e:?}"))
}

/// 跑非 C-1 套件；成功回傳 `Ok(())`。
pub fn run_suite_file(spec_path: &Path, out_dir: &Path, export_vtu: bool) -> Result<(), String> {
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let loader = TomlSubsetLoader::new();
    let (suite, raw) = loader
        .load_suite_file(spec_path)
        .map_err(|e| e.to_string())?;
    let spec_sha = sha256_hex(raw.as_bytes());
    let backend = ComputeBackend::select();
    let solver: Box<dyn SymmetricEigensolver> = backend.symmetric();
    let mut table = String::from("| item | value |\n| :--- | ---: |\n");
    let name;
    let kind;
    match suite {
        SuiteSpec::C1(_) => return Err("run_suite_file: c1 must use the C-1 path".to_string()),
        SuiteSpec::C2(spec) => {
            name = spec.name;
            kind = "c2".to_string();
            let towers =
                sim_search::c2_harmonic_rge::analytic_towers().map_err(|e| e.to_string())?;
            for tower in towers {
                table.push_str(&format!("| {} x* | {:.6e} |\n", tower.name, tower.x_star));
            }
            table.push_str(&format!("| r_perps | {:?} |\n", spec.r_perps));
            table.push_str(&format!("| b_kks | {:?} |\n", spec.b_kks));
            table.push_str(&format!("| r_cut | {} |\n", spec.r_cut));
            if export_vtu {
                let dec = sim_search::suites::common::d6_geometry(spec.r_cut, [0.0; 3]);
                vtu_from_dec(&out_dir.join("mesh.vtu"), &dec)?;
            }
        }
        SuiteSpec::C3(spec) => {
            name = spec.name;
            kind = "c3".to_string();
            let r_cut = spec.r_cuts.first().copied().unwrap_or(7.5);
            let d6 = sim_search::suites::common::d6_geometry(r_cut, [0.0; 3]);
            let z3 = sim_search::suites::common::z3_geometry(r_cut);
            let potential = spec.potentials.first().map(String::as_str).unwrap_or("ho4");
            let pot = match potential {
                "woods_saxon" => sim_search::c3_dwave::Potential::WoodsSaxon,
                "coulomb" => sim_search::c3_dwave::Potential::Coulomb,
                _ => sim_search::c3_dwave::Potential::Ho4,
            };
            let a = sim_search::c3_dwave::analyze(&d6, pot, None, solver.as_ref())
                .map_err(|e| e.to_string())?;
            let b = sim_search::c3_dwave::analyze(&z3, pot, None, solver.as_ref())
                .map_err(|e| e.to_string())?;
            table.push_str(&format!("| D6 d_split | {:.3e} |\n", a.d_split()));
            table.push_str(&format!("| Z3 d_split | {:.3e} |\n", b.d_split()));
            table.push_str(&format!("| D6 pattern | {} |\n", a.d_pattern()));
            table.push_str(&format!("| Z3 pattern | {} |\n", b.d_pattern()));
            if export_vtu {
                let (density, mode0) =
                    sim_search::c3_dwave::d_wave_densities(&d6, pot, None, solver.as_ref())
                        .map_err(|e| e.to_string())?;
                vtu_from_dec_with(
                    &out_dir.join("mesh.vtu"),
                    &d6,
                    &[("d_wave_density", &density), ("d_wave_mode0", &mode0)],
                )?;
            }
        }
        SuiteSpec::M1(spec) => {
            name = spec.name;
            kind = "m1".to_string();
            let r_cut = spec.r_cuts.first().copied().unwrap_or(7.5);
            let dec = sim_search::suites::common::d6_geometry(r_cut, [0.0; 3]);
            let n1 = spec.n_north;
            for &n_d in &spec.charges {
                let (e, _) = sim_search::cm1_monopole::spectrum(&dec, n1, n_d, backend.hermitian())
                    .map_err(|e| e.to_string())?;
                table.push_str(&format!("| n_D={n_d} E0 | {:.6} |\n", e[0]));
            }
            if export_vtu {
                let n_d = spec
                    .charges
                    .iter()
                    .copied()
                    .find(|value| value.fract() == 0.0 && (*value as i64) % 2 != 0)
                    .unwrap_or(5.0);
                let density =
                    sim_search::cm1_monopole::ground_density(&dec, n1, n_d, backend.hermitian())
                        .map_err(|e| e.to_string())?;
                vtu_from_dec_with(
                    &out_dir.join("mesh.vtu"),
                    &dec,
                    &[("monopole_gs_density", &density)],
                )?;
            }
        }
        SuiteSpec::G2(spec) => {
            name = spec.name;
            kind = "g2".to_string();
            for &eps in &spec.epsilons {
                let stretches = sim_search::cg_metric_probe::stretches_for_eps(eps);
                let (fixed, _, _) =
                    sim_search::cg_metric_probe::fixed_d6(spec.r_cut, stretches, solver.as_ref())
                        .map_err(|e| e.to_string())?;
                table.push_str(&format!("| eps={eps:.0e} fixed d_split | {fixed:.6e} |\n"));
            }
            if export_vtu {
                let eps = spec
                    .epsilons
                    .iter()
                    .copied()
                    .filter(|value| *value != 0.0)
                    .fold(0.0_f64, f64::max);
                let eps = if eps == 0.0 { 0.01 } else { eps };
                let wave = sim_search::cg_metric_probe::stretched_d_wavefunctions(
                    spec.r_cut,
                    sim_search::cg_metric_probe::stretches_for_eps(eps),
                    solver.as_ref(),
                )
                .map_err(|e| e.to_string())?;
                let edge_u: Vec<u32> = wave.edges.iter().map(|(u, _)| *u as u32).collect();
                let edge_v: Vec<u32> = wave.edges.iter().map(|(_, v)| *v as u32).collect();
                let view = MeshView {
                    coords_par: &wave.coords,
                    coords_perp: &wave.coords,
                    window_weight: &vec![1.0_f64; wave.coords.len()],
                    star0: &wave.star0,
                    edge_u: &edge_u,
                    edge_v: &edge_v,
                    star1: &wave.star1,
                };
                write_mesh_vtu(
                    &out_dir.join("mesh.vtu"),
                    &view,
                    &[
                        ("d_wave_density", &wave.density),
                        ("d_wave_mode0", &wave.mode0),
                    ],
                )
                .map_err(|e| format!("{e:?}"))?;
            }
        }
        SuiteSpec::G3(spec) => {
            name = spec.name;
            kind = "g3".to_string();
            let r_int = spec.r_ints.first().copied().unwrap_or(8.2);
            let g_grav = spec.g_grav_values.first().copied().unwrap_or(20.0);
            let geo = sim_search::cg3_self_gravity::Geo::d6(r_int + 3.0);
            let mut representative: Option<(f64, sim_search::cg3_self_gravity::Soliton)> = None;
            for &alpha in &spec.alpha_pn_values {
                let sol = sim_search::cg3_self_gravity::solve_soliton_sparse(
                    &geo,
                    g_grav,
                    r_int,
                    alpha,
                    0.0,
                    0xC3_0001,
                    solver.as_ref(),
                )
                .map_err(|e| e.to_string())?;
                table.push_str(&format!(
                    "| alpha={alpha:.2} virial | {:.6} |\n",
                    sol.virial
                ));
                let prefer = representative
                    .as_ref()
                    .map(|(stored, _)| *stored == 0.0 && alpha != 0.0)
                    .unwrap_or(true);
                if prefer {
                    representative = Some((alpha, sol.clone()));
                }
            }
            if export_vtu {
                let (alpha, sol) = representative
                    .as_ref()
                    .ok_or_else(|| "g3: no soliton representative".to_string())?;
                let prob_density: Vec<f64> = sol
                    .phi
                    .iter()
                    .zip(geo.vol.iter())
                    .map(|(value, vol)| value * value / vol)
                    .collect();
                let adm_psi_c: Vec<f64> = sol
                    .potential
                    .iter()
                    .map(|potential| 1.0 - alpha * potential)
                    .collect();
                vtu_from_geo_with(
                    &out_dir.join("mesh.vtu"),
                    &geo,
                    &[
                        ("prob_density", &prob_density),
                        ("grav_potential", &sol.potential),
                        ("adm_psi_c", &adm_psi_c),
                    ],
                )?;
            }
        }
        SuiteSpec::V06(spec) => {
            table = crate::playground::run(&spec.suite, out_dir, export_vtu, &backend)?;
            name = spec.name;
            kind = spec.suite;
        }
    }
    atomic_text(&out_dir.join("tables.txt"), table.as_bytes())?;
    snapshot(&raw, out_dir)?;
    write_manifest(out_dir, &name, &kind, spec_path, &spec_sha, backend)?;
    Ok(())
}
