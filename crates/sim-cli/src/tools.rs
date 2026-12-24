//! `sim-cli` 工具子命令：`list`／`doctor`／`inspect`／`export`（純 std、零外部依賴）。

use std::fs;
use std::path::{Path, PathBuf};

use sim_search::backend::ComputeBackend;
use sim_search::io::{E8BinReader, MeshBinReader};
use sim_search::vtu::write_mesh_vtu;

fn want<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|item| item == flag)
        .and_then(|index| args.get(index + 1))
        .map(String::as_str)
}

fn has(args: &[String], flag: &str) -> bool {
    args.iter().any(|item| item == flag)
}

fn temp_sibling(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("export");
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

fn atomic_write(path: &Path, text: &str) -> Result<(), String> {
    let tmp = temp_sibling(path);
    fs::write(&tmp, text).map_err(|error| format!("write {}: {error:?}", tmp.display()))?;
    fs::rename(&tmp, path).map_err(|error| format!("rename {}: {error:?}", path.display()))?;
    Ok(())
}

fn field(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(&format!("{key} =")) {
            let value = rest.trim().trim_matches('"');
            return Some(value.to_string());
        }
    }
    None
}

fn collect_toml(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if recursive {
                collect_toml(&path, true, out);
            }
            continue;
        }
        if path.extension().and_then(|value| value.to_str()) == Some("toml") {
            out.push(path);
        }
    }
}

/// `sim-cli list [--dir DIR] [--all]`。
pub fn run_list(args: &[String]) -> u8 {
    let dir = want(args, "--dir").unwrap_or("experiments");
    let all = has(args, "--all");
    let mut files = Vec::new();
    collect_toml(Path::new(dir), all, &mut files);
    files.sort();
    println!("| file | kind | name | description |");
    println!("| :--- | :--- | :--- | :--- |");
    for path in files {
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("sim-cli list: {}: {error:?}", path.display());
                return 1;
            }
        };
        let kind = field(&text, "kind").unwrap_or_else(|| "c1".to_string());
        let name = field(&text, "name").unwrap_or_else(|| "(unnamed)".to_string());
        let description = field(&text, "description").unwrap_or_default();
        println!("| {} | {kind} | {name} | {description} |", path.display());
    }
    0
}

/// `sim-cli doctor`。
pub fn run_doctor() -> u8 {
    println!("e8-simulator doctor");
    println!(
        "  os/arch      = {} / {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!(
        "  cpu threads  = {}",
        std::thread::available_parallelism()
            .map(|value| value.get())
            .unwrap_or(1)
    );
    println!(
        "  VECLIB_MAX   = {}",
        std::env::var("VECLIB_MAXIMUM_THREADS").unwrap_or_else(|_| "unset".to_string())
    );
    println!(
        "  features     = sim-search/accel-accelerate={} sim-search/accel-openblas={}",
        sim_search::backend::ACCEL_ACCELERATE_ENABLED,
        sim_search::backend::ACCEL_OPENBLAS_ENABLED
    );
    let backend = ComputeBackend::select();
    let meta = backend.backend_meta();
    println!(
        "  backend      = gemm={} solver={} mode={}",
        meta.gemm, meta.solver, meta.solver_mode
    );
    let lean_candidates = [
        std::env::var("ELAN_HOME").ok().map(PathBuf::from),
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".elan")),
        Some(PathBuf::from("../.lean/elan")),
    ];
    let mut lean_found = false;
    for home in lean_candidates.into_iter().flatten() {
        if home.join("bin/lean").exists() {
            println!("  lean 4       = {}", home.join("bin/lean").display());
            lean_found = true;
            break;
        }
    }
    if !lean_found {
        println!("  lean 4       = not detected (set ELAN_HOME)");
    }
    0
}

fn finite_stats(values: &[f64]) -> (usize, f64, f64) {
    let mut finite = 0usize;
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for &value in values {
        if value.is_finite() {
            finite += 1;
            min = min.min(value);
            max = max.max(value);
        }
    }
    (finite, min, max)
}

/// `sim-cli inspect <FILE>`（自動辨識 `.e8bin` / `.e8mesh`）。
pub fn run_inspect(args: &[String]) -> u8 {
    let Some(path_text) = args.first() else {
        eprintln!("usage: sim-cli inspect <FILE>");
        return 2;
    };
    let path = Path::new(path_text);
    match path.extension().and_then(|value| value.to_str()) {
        Some("e8bin") => match E8BinReader::open(path) {
            Ok(reader) => {
                println!(".e8bin  = {}", path.display());
                println!("  records = {}", reader.records.len());
                println!("  header.record_count = {}", reader.header.record_count);
                let mut pass = 0usize;
                let mut fail = 0usize;
                for record in &reader.records {
                    if record.verdict == 0 {
                        fail += 1
                    } else {
                        pass += 1
                    }
                }
                println!("  verdict = pass_or_other {pass} / fail {fail}");
                for (name, values) in [
                    (
                        "dsi_amp",
                        reader.records.iter().map(|r| r.dsi_amp).collect::<Vec<_>>(),
                    ),
                    (
                        "m_gamma",
                        reader.records.iter().map(|r| r.m_gamma).collect::<Vec<_>>(),
                    ),
                    (
                        "c_em_sq",
                        reader.records.iter().map(|r| r.c_em_sq).collect::<Vec<_>>(),
                    ),
                ] {
                    let (finite, min, max) = finite_stats(&values);
                    println!(
                        "  {name}: finite {finite}/{} min {min:.6e} max {max:.6e}",
                        values.len()
                    );
                }
                0
            }
            Err(error) => {
                eprintln!("sim-cli inspect: {error:?}");
                1
            }
        },
        Some("e8mesh") => match MeshBinReader::open(path) {
            Ok(frame) => {
                println!(".e8mesh = {}", path.display());
                println!("  frame_id = {}", frame.frame_id);
                println!(
                    "  vertices = {}  edges = {}",
                    frame.coords_par.len(),
                    frame.edge_u.len()
                );
                let (finite, min, max) = finite_stats(&frame.star0);
                println!(
                    "  star0: finite {finite}/{} min {min:.6e} max {max:.6e}",
                    frame.star0.len()
                );
                0
            }
            Err(error) => {
                eprintln!("sim-cli inspect: {error:?}");
                1
            }
        },
        _ => {
            eprintln!("sim-cli inspect: unsupported file extension (expected .e8bin or .e8mesh)");
            2
        }
    }
}

/// `sim-cli export --input <FILE> --format <csv|vtu> --out <PATH>`。
pub fn run_export(args: &[String]) -> u8 {
    let Some(input) = want(args, "--input") else {
        eprintln!("usage: sim-cli export --input <FILE> --format <csv|vtu> --out <PATH>");
        return 2;
    };
    let Some(format) = want(args, "--format") else {
        eprintln!("sim-cli export: missing --format");
        return 2;
    };
    let Some(out) = want(args, "--out") else {
        eprintln!("sim-cli export: missing --out");
        return 2;
    };
    let out = Path::new(out);
    match format {
        "csv" => {
            let reader = match E8BinReader::open(input) {
                Ok(reader) => reader,
                Err(error) => {
                    eprintln!("sim-cli export: {error:?}");
                    return 1;
                }
            };
            let mut csv = String::from("id,stage_reached,verdict,w0,sigma_w,kappa_perp,a_tau,dsi_amp,m_gamma,c_em_sq,z_harm,total_chi2\n");
            for record in &reader.records {
                csv.push_str(&format!(
                    "{},{},{},{},{},{},{},{},{},{},{},{}\n",
                    record.id,
                    record.stage_reached,
                    record.verdict,
                    record.w0,
                    record.sigma_w,
                    record.kappa_perp,
                    record.a_tau,
                    record.dsi_amp,
                    record.m_gamma,
                    record.c_em_sq,
                    record.z_harm,
                    record.total_chi2
                ));
            }
            if let Err(error) = atomic_write(out, &csv) {
                eprintln!("sim-cli export: {error:?}");
                return 1;
            }
            0
        }
        "vtu" => {
            let frame = match MeshBinReader::open(input) {
                Ok(frame) => frame,
                Err(error) => {
                    eprintln!("sim-cli export: {error:?}");
                    return 1;
                }
            };
            let view = frame.as_view();
            match write_mesh_vtu(out, &view, &[]) {
                Ok(()) => 0,
                Err(error) => {
                    eprintln!("sim-cli export: {error:?}");
                    1
                }
            }
        }
        other => {
            eprintln!("sim-cli export: unsupported format '{other}' (expected csv|vtu)");
            2
        }
    }
}
