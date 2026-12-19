//! Phase D CLI 工具整合測試：list / doctor / inspect / export / multi-suite run。

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root")
}

fn temp_dir(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("e8sim-cli-tools-{}-{label}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("temp dir");
    path
}

fn vtu_scalar_values(text: &str, name: &str) -> Vec<f64> {
    let marker = format!("Name=\"{name}\"");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("missing {name}"));
    let tail = &text[start..];
    let body_start = tail.find('>').expect("dataarray") + 1;
    let body_end = tail[body_start..].find("</DataArray>").expect("end") + body_start;
    tail[body_start..body_end]
        .split_whitespace()
        .filter_map(|token| token.parse::<f64>().ok())
        .collect()
}

fn assert_vtu_scalar(text: &str, name: &str) {
    let marker = format!("Name=\"{name}\"");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("missing {name}"));
    let tail = &text[start..];
    let body_start = tail.find('>').expect("dataarray") + 1;
    let body_end = tail[body_start..].find("</DataArray>").expect("end") + body_start;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    let mut finite = 0usize;
    for token in tail[body_start..body_end].split_whitespace() {
        if let Ok(value) = token.parse::<f64>() {
            assert!(value.is_finite(), "{name}: non-finite value");
            min = min.min(value);
            max = max.max(value);
            finite += 1;
        }
    }
    assert!(finite > 0, "{name}: no values");
    assert!(max - min > 1.0e-12, "{name}: constant field");
}

fn cli(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_sim-cli"))
        .args(args)
        .current_dir(root())
        .output()
        .expect("run sim-cli")
}

#[test]
fn list_and_doctor_report_expected_fields() {
    let list = cli(&["list"]);
    assert!(list.status.success(), "list failed: {list:?}");
    let text = String::from_utf8_lossy(&list.stdout);
    assert!(text.contains("c1_smooth_window_v1_1.toml"));
    assert!(text.contains("c2_harmonic_rge.toml"));
    let doctor = cli(&["doctor"]);
    assert!(doctor.status.success());
    let text = String::from_utf8_lossy(&doctor.stdout);
    assert!(text.contains("backend"));
    assert!(text.contains("cpu threads"));
}

#[test]
fn inspect_and_export_bin_and_mesh() {
    let dir = temp_dir("export");
    let smoke = cli(&[
        "smoke",
        "--out-dir",
        dir.to_str().unwrap(),
        "--r-par-cut",
        "5.0",
    ]);
    assert!(smoke.status.success(), "smoke failed: {smoke:?}");
    let bin = dir.join("smoke.e8bin");
    let mesh = dir.join("smoke.e8mesh");
    let inspect_bin = cli(&["inspect", bin.to_str().unwrap()]);
    assert!(inspect_bin.status.success());
    let csv = dir.join("records.csv");
    let export_csv = cli(&[
        "export",
        "--input",
        bin.to_str().unwrap(),
        "--format",
        "csv",
        "--out",
        csv.to_str().unwrap(),
    ]);
    assert!(export_csv.status.success());
    let csv_text = std::fs::read_to_string(&csv).expect("csv");
    assert!(csv_text.starts_with("id,stage_reached,verdict"));
    let vtu = dir.join("mesh.vtu");
    let export_vtu = cli(&[
        "export",
        "--input",
        mesh.to_str().unwrap(),
        "--format",
        "vtu",
        "--out",
        vtu.to_str().unwrap(),
    ]);
    assert!(export_vtu.status.success());
    let vtu_text = std::fs::read_to_string(&vtu).expect("vtu");
    assert!(vtu_text.contains("NumberOfPoints"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn run_multi_suite_c2_and_g2_with_vtu_and_manifest() {
    let dir = temp_dir("suites");
    let c2 = dir.join("c2.toml");
    std::fs::write(
        &c2,
        "[experiment]\nkind = \"c2\"\nname = \"c2-test\"\n[c2]\nr_perps = [83.0]\nb_kks = [1.0]\ninclude_discrete_d6 = true\nr_cut = 7.0\n",
    )
    .unwrap();
    let c2_out = dir.join("c2-out");
    let run_c2 = cli(&[
        "run",
        "--spec",
        c2.to_str().unwrap(),
        "--out-dir",
        c2_out.to_str().unwrap(),
        "--export-vtu",
    ]);
    assert!(run_c2.status.success(), "c2 run failed: {run_c2:?}");
    assert!(c2_out.join("tables.txt").exists());
    assert!(c2_out.join("spec.snapshot.toml").exists());
    assert!(c2_out.join("run_manifest.json").exists());
    assert!(c2_out.join("mesh.vtu").exists());

    let g2 = dir.join("g2.toml");
    std::fs::write(
        &g2,
        "[experiment]\nkind = \"g2\"\nname = \"g2-test\"\n[g2]\nr_cut = 7.0\nepsilons = [1.0e-5]\ninclude_g1_summary = true\n",
    )
    .unwrap();
    let g2_out = dir.join("g2-out");
    let run_g2 = cli(&[
        "run",
        "--spec",
        g2.to_str().unwrap(),
        "--out-dir",
        g2_out.to_str().unwrap(),
        "--export-vtu",
    ]);
    assert!(run_g2.status.success(), "g2 run failed: {run_g2:?}");
    assert!(g2_out.join("tables.txt").exists());
    assert!(g2_out.join("run_manifest.json").exists());
    assert!(g2_out.join("mesh.vtu").exists());
    let g2_vtu = std::fs::read_to_string(g2_out.join("mesh.vtu")).unwrap();
    assert_vtu_scalar(&g2_vtu, "d_wave_density");
    assert_vtu_scalar(&g2_vtu, "d_wave_mode0");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn run_remaining_suites_emit_manifest_and_snapshot() {
    let dir = temp_dir("remaining");
    let cases = [
        ("c3", "[experiment]\nkind = \"c3\"\nname = \"c3-test\"\n[c3]\npotentials = [\"ho4\"]\nr_cuts = [5.0]\nphason_r_cut = 5.0\nn_phason = 4\nscale_factors = [1.0]\ninclude_f_wave = false\n"),
        ("m1", "[experiment]\nkind = \"m1\"\nname = \"m1-test\"\n[m1]\nr_cuts = [5.0]\ncharges = [1.0]\nn_north = [0.17, 0.29, 0.94]\nn_north_alt = [-0.61, 0.53, -0.59]\ntower_levels = 4\n"),
        ("g3", "[experiment]\nkind = \"g3\"\nname = \"g3-test\"\n[g3]\ng_grav_values = [20.0]\nr_ints = [4.0]\ncollapse_g_values = [80.0]\ncollapse_r_int = 3.5\norbital_g = 80.0\norbital_r_ints = [3.5]\nadm_g = 20.0\nadm_r_int = 4.0\nalpha_pn_values = [0.0, 0.05]\n"),
    ];
    for (kind, text) in cases {
        let spec = dir.join(format!("{kind}.toml"));
        std::fs::write(&spec, text).unwrap();
        let out = dir.join(format!("{kind}-out"));
        let run = cli(&[
            "run",
            "--spec",
            spec.to_str().unwrap(),
            "--out-dir",
            out.to_str().unwrap(),
            "--export-vtu",
        ]);
        assert!(run.status.success(), "{kind} run failed: {run:?}");
        assert!(out.join("spec.snapshot.toml").exists());
        let manifest = std::fs::read_to_string(out.join("run_manifest.json")).unwrap();
        assert!(manifest.contains("e8manifest/v1"));
        assert!(manifest.contains(&format!("\"kind\": \"{kind}\"")));
        assert!(manifest.contains("\"run_status\": \"complete\""));
        assert!(manifest.contains("artifacts"));
        assert!(manifest.contains("spec_sha256"));
        assert!(out.join("mesh.vtu").exists(), "{kind} mesh.vtu missing");
        let vtu_text = std::fs::read_to_string(out.join("mesh.vtu")).unwrap();
        if kind == "c3" {
            assert_vtu_scalar(&vtu_text, "d_wave_density");
            assert_vtu_scalar(&vtu_text, "d_wave_mode0");
        } else if kind == "m1" {
            assert_vtu_scalar(&vtu_text, "monopole_gs_density");
            let r_par = vtu_scalar_values(&vtu_text, "r_par");
            let density = vtu_scalar_values(&vtu_text, "monopole_gs_density");
            assert_eq!(r_par.len(), density.len());
            for (radius, value) in r_par.iter().zip(density.iter()) {
                if *radius < 1.0e-9 {
                    assert_eq!(*value, 0.0, "origin vertex density must be exactly zero");
                }
            }
        } else if kind == "g3" {
            assert_vtu_scalar(&vtu_text, "prob_density");
            assert_vtu_scalar(&vtu_text, "grav_potential");
            assert_vtu_scalar(&vtu_text, "adm_psi_c");
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn negative_inputs_fail_cleanly() {
    let dir = temp_dir("negative");
    let bad_toml = dir.join("bad.toml");
    std::fs::write(
        &bad_toml,
        "[experiment]\nkind = \"c2\"\nname = \"x\"\n[c2]\nr_perps = [\n  83.0\n",
    )
    .unwrap();
    let run = cli(&[
        "run",
        "--spec",
        bad_toml.to_str().unwrap(),
        "--out-dir",
        dir.join("out").to_str().unwrap(),
    ]);
    assert!(!run.status.success());
    let unknown = dir.join("unknown.toml");
    std::fs::write(&unknown, "[experiment]\nkind = \"c2\"\nname = \"x\"\n[c2]\nr_perps = [83.0]\nb_kks = [1.0]\ninclude_discrete_d6 = true\nr_cut = 7.0\nbogus = 1\n").unwrap();
    let run = cli(&[
        "run",
        "--spec",
        unknown.to_str().unwrap(),
        "--out-dir",
        dir.join("out2").to_str().unwrap(),
    ]);
    assert!(!run.status.success());
    let smoke = cli(&[
        "smoke",
        "--out-dir",
        dir.to_str().unwrap(),
        "--r-par-cut",
        "5.0",
    ]);
    assert!(smoke.status.success());
    let truncated = dir.join("trunc.e8bin");
    let bytes = std::fs::read(dir.join("smoke.e8bin")).unwrap();
    std::fs::write(&truncated, &bytes[..10]).unwrap();
    let inspect = cli(&["inspect", truncated.to_str().unwrap()]);
    assert!(!inspect.status.success());
    let bad_format = cli(&[
        "export",
        "--input",
        truncated.to_str().unwrap(),
        "--format",
        "xml",
        "--out",
        dir.join("x.out").to_str().unwrap(),
    ]);
    assert!(!bad_format.status.success());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn run_small_c1_emits_snapshot_and_manifest() {
    let dir = temp_dir("c1");
    let source =
        std::fs::read_to_string(root().join("experiments/c1_smooth_window_v1_1.toml")).unwrap();
    let text = source
        .replace("r_par_cut = 7.50", "r_par_cut = 4.50")
        .replace("w0_min = 0.65", "w0_min = 0.80")
        .replace("w0_max = 0.95", "w0_max = 0.80")
        .replace("w0_steps = 101", "w0_steps = 1")
        .replace("n_scales = 12", "n_scales = 2")
        .replace("m_phason = 32", "m_phason = 4")
        .replace("n_scales_2a = 4", "n_scales_2a = 2")
        .replace("top_k_per_window = 5", "top_k_per_window = 1")
        .replace("refined_top_n = 5", "refined_top_n = 1")
        .replace("refined_m_phason = 16", "refined_m_phason = 4")
        .replace("caliper_r_win = 3.80", "caliper_r_win = 1.00")
        .replace("enable_caliper = true", "enable_caliper = false");
    let spec = dir.join("c1.toml");
    std::fs::write(&spec, text).unwrap();
    let out = dir.join("out");
    let run = cli(&[
        "run",
        "--spec",
        spec.to_str().unwrap(),
        "--out-dir",
        out.to_str().unwrap(),
        "--allow-slow-reference",
    ]);
    assert!(run.status.success(), "c1 run failed: {run:?}");
    assert!(out.join("spec.snapshot.toml").exists());
    let manifest = std::fs::read_to_string(out.join("run_manifest.json")).unwrap();
    assert!(manifest.contains("\"kind\": \"c1\""));
    assert!(manifest.contains("\"run_status\": \"complete\""));
    assert!(manifest.contains("artifacts"));
    let _ = std::fs::remove_dir_all(dir);
}

/// v0.6／v0.7／v0.8／v0.9／v0.9.2 Playground：清單、每份 `.toml` 解析、以及輕量套件端到端。
#[test]
fn playground_templates_and_v06_suite_run() {
    let list = cli(&["list"]);
    assert!(list.status.success(), "list failed: {list:?}");
    let listed = String::from_utf8_lossy(&list.stdout);
    for name in [
        "c1_smooth_window_v1_1.toml",
        "c1_wide_window_v1.toml",
        "c2_harmonic_rge.toml",
        "c3_dwave.toml",
        "g1_g2_tidal.toml",
        "g3_self_gravity.toml",
        "m1_monopole.toml",
        "w1_zeeman.toml",
        "w2_gauge_higgs.toml",
        "w2_su2_monopole.toml",
        "w2_jackiw_rebbi.toml",
        "w3_double_wall.toml",
        "w3_self_consistent_qg.toml",
        "w3_collapse_phase.toml",
        "w3_c1_window_probe.toml",
        "w4_spin2_graviton.toml",
        "w4_quantum_bounce.toml",
        "w4_adaptive_horizon.toml",
        "w7_regge_hmc.toml",
        "w7_double_wall_regge.toml",
        "w7_chiral_quench.toml",
        "w7_collins_and_tower.toml",
        "w8_singlet_rge.toml",
        "w8_sm_bsm_scan.toml",
        "w8_d6_fopt.toml",
        "w9_radion_spectrum.toml",
        "w9_acoustic_universe.toml",
        "w10_lorentzian_wdw_chord.toml",
        "w10_lefschetz_thimble.toml",
    ] {
        assert!(listed.contains(name), "sim-cli list missing {name}");
    }

    let loader = sim_search::spec::TomlSubsetLoader::new();
    for id in sim_search::spec::V06_SUITES {
        let path = root().join("experiments").join(format!("{id}.toml"));
        let (spec, _) = loader
            .load_suite_file(&path)
            .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
        match spec {
            sim_search::spec::SuiteSpec::V06(v06) => assert_eq!(v06.suite, id),
            other => panic!("{id}: expected V06 spec, got {other:?}"),
        }
    }

    let dir = temp_dir("playground");
    let run = cli(&[
        "run",
        "--spec",
        "experiments/w4_quantum_bounce.toml",
        "--out-dir",
        dir.to_str().unwrap(),
    ]);
    assert!(
        run.status.success(),
        "playground run failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    let table = std::fs::read_to_string(dir.join("tables.txt")).expect("tables.txt");
    assert!(
        table.contains("A-3 fixed-coordinate zero-point energy"),
        "tables.txt missing Table 2A section"
    );
    assert!(table.contains("WDW:"), "tables.txt missing WDW summary");
    assert!(dir.join("spec.snapshot.toml").exists());
    let manifest = std::fs::read_to_string(dir.join("run_manifest.json")).expect("manifest");
    assert!(manifest.contains("w4_quantum_bounce"));
    let _ = std::fs::remove_dir_all(dir);

    let v07 = [
        ("w7_regge_hmc", "v0.7-W2 5-cell S^3 Regge HMC"),
        ("w7_double_wall_regge", "v0.7-W3 5-cell double-wall Regge"),
        ("w7_chiral_quench", "v0.7-W3 16V chiral zero-mode quench"),
        (
            "w7_collins_and_tower",
            "v0.7-W4 Wall 3 dynamic double-wall tower",
        ),
    ];
    for (id, section) in v07 {
        let out = temp_dir(&format!("playground-{id}"));
        let run = cli(&[
            "run",
            "--spec",
            &format!("experiments/{id}.toml"),
            "--out-dir",
            out.to_str().unwrap(),
        ]);
        assert!(
            run.status.success(),
            "{id} playground run failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let table = std::fs::read_to_string(out.join("tables.txt")).expect("tables.txt");
        assert!(
            table.contains(section),
            "{id}: tables.txt missing section {section}"
        );
        assert!(
            table.contains(&format!("=== v0.9.2 Playground: {id} ===")),
            "{id}: tables.txt missing v0.9.2 header"
        );
        let manifest = std::fs::read_to_string(out.join("run_manifest.json")).expect("manifest");
        assert!(manifest.contains(id), "{id}: run_manifest missing kind");
        assert!(out.join("spec.snapshot.toml").exists());
        let _ = std::fs::remove_dir_all(out);
    }

    let v08 = [
        ("w8_singlet_rge", "v0.8-W1 pure SM two-loop RGE benchmark"),
        ("w8_sm_bsm_scan", "v0.8-W2 FOPT benchmark points"),
        ("w8_d6_fopt", "v0.8-W3 0D FOPT scan"),
    ];
    for (id, section) in v08 {
        let out = temp_dir(&format!("playground-{id}"));
        let run = cli(&[
            "run",
            "--spec",
            &format!("experiments/{id}.toml"),
            "--out-dir",
            out.to_str().unwrap(),
        ]);
        assert!(
            run.status.success(),
            "{id} playground run failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let table = std::fs::read_to_string(out.join("tables.txt")).expect("tables.txt");
        assert!(
            table.contains(section),
            "{id}: tables.txt missing section {section}"
        );
        assert!(
            table.contains(&format!("=== v0.9.2 Playground: {id} ===")),
            "{id}: tables.txt missing v0.9.2 header"
        );
        let manifest = std::fs::read_to_string(out.join("run_manifest.json")).expect("manifest");
        assert!(manifest.contains(id), "{id}: run_manifest missing kind");
        assert!(out.join("spec.snapshot.toml").exists());
        let _ = std::fs::remove_dir_all(out);
    }

    let v09 = [
        ("w9_radion_spectrum", "v0.9 Radion trace-anomaly spectrum"),
        (
            "w9_acoustic_universe",
            "v0.9 Acoustic universe spectral dimension flow d_s(Lambda)",
        ),
    ];
    for (id, section) in v09 {
        let out = temp_dir(&format!("playground-{id}"));
        let run = cli(&[
            "run",
            "--spec",
            &format!("experiments/{id}.toml"),
            "--out-dir",
            out.to_str().unwrap(),
        ]);
        assert!(
            run.status.success(),
            "{id} playground run failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let table = std::fs::read_to_string(out.join("tables.txt")).expect("tables.txt");
        assert!(
            table.contains(section),
            "{id}: tables.txt missing section {section}"
        );
        assert!(
            table.contains(&format!("=== v0.9.2 Playground: {id} ===")),
            "{id}: tables.txt missing v0.9.2 header"
        );
        let manifest = std::fs::read_to_string(out.join("run_manifest.json")).expect("manifest");
        assert!(manifest.contains(id), "{id}: run_manifest missing kind");
        assert!(out.join("spec.snapshot.toml").exists());
        let _ = std::fs::remove_dir_all(out);
    }

    let v092 = [
        (
            "w10_lorentzian_wdw_chord",
            "QG-4A Mixmaster chord spectrum (M=1,2,4,8)",
        ),
        (
            "w10_lefschetz_thimble",
            "v0.9.2 Lorentzian Picard-Lefschetz thimble G_L and 4D WDW cross-check",
        ),
    ];
    for (id, section) in v092 {
        let out = temp_dir(&format!("playground-{id}"));
        let run = cli(&[
            "run",
            "--spec",
            &format!("experiments/{id}.toml"),
            "--out-dir",
            out.to_str().unwrap(),
        ]);
        assert!(
            run.status.success(),
            "{id} playground run failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        let table = std::fs::read_to_string(out.join("tables.txt")).expect("tables.txt");
        assert!(
            table.contains(section),
            "{id}: tables.txt missing section {section}"
        );
        assert!(
            table.contains(&format!("=== v0.9.2 Playground: {id} ===")),
            "{id}: tables.txt missing v0.9.2 header"
        );
        let manifest = std::fs::read_to_string(out.join("run_manifest.json")).expect("manifest");
        assert!(manifest.contains(id), "{id}: run_manifest missing kind");
        assert!(out.join("spec.snapshot.toml").exists());
        let _ = std::fs::remove_dir_all(out);
    }
}
