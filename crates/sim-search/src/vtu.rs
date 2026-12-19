//! 零依賴 VTK XML ASCII `.vtu`（UnstructuredGrid）匯出器。
//!
//! 只用 `std`：內域邊寫成 `VTK_LINE`（cell type 3），點資料含
//! `window_weight`、`star0`、`r_par` 與呼叫端自訂純量場；寫盤採同目錄 `.tmp` + `fs::rename`。

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use sim_core::io::{IoError, MeshView};

/// 同目錄暫存檔路徑。
fn temp_sibling(path: &Path) -> PathBuf {
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("e8mesh");
    path.with_file_name(format!(".{name}.{}.tmp", std::process::id()))
}

/// 原子寫入（同目錄 `.tmp` + `fs::rename`）。
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), IoError> {
    let tmp = temp_sibling(path);
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn validate_finite(values: &[f64], label: &str) -> Result<(), IoError> {
    if values.iter().any(|value| !value.is_finite()) {
        return Err(IoError::InvalidHeader("vtu: non-finite scalar"));
    }
    let _ = label;
    Ok(())
}

/// 將 `MeshView` 寫成 `.vtu`（ASCII UnstructuredGrid）。
///
/// 契約：`coords_par`／`coords_perp`／`window_weight`／`star0` 長度必須等於頂點數；
/// `edge_u`／`edge_v`／`star1` 長度必須等於邊數；所有數值必須有限；邊索引必須 `< V`。
pub fn write_mesh_vtu(
    path: &Path,
    mesh: &MeshView<'_>,
    extra_point_scalars: &[(&str, &[f64])],
) -> Result<(), IoError> {
    let n = mesh.coords_par.len();
    if mesh.coords_perp.len() != n || mesh.window_weight.len() != n || mesh.star0.len() != n {
        return Err(IoError::InvalidHeader("vtu: vertex array length mismatch"));
    }
    let e = mesh.edge_u.len();
    if mesh.edge_v.len() != e || mesh.star1.len() != e {
        return Err(IoError::InvalidHeader("vtu: edge array length mismatch"));
    }
    for &(name, values) in extra_point_scalars {
        if values.len() != n {
            return Err(IoError::InvalidHeader("vtu: extra scalar length mismatch"));
        }
        if name.is_empty() || name.chars().any(|c| c.is_whitespace()) {
            return Err(IoError::InvalidHeader("vtu: invalid scalar name"));
        }
        validate_finite(values, name)?;
    }
    for point in mesh.coords_par {
        for &value in point {
            if !value.is_finite() {
                return Err(IoError::InvalidHeader("vtu: non-finite coordinate"));
            }
        }
    }
    for eid in 0..e {
        let (u, v) = (mesh.edge_u[eid] as usize, mesh.edge_v[eid] as usize);
        if u >= n || v >= n || u == v {
            return Err(IoError::InvalidHeader("vtu: edge index out of range"));
        }
    }
    validate_finite(mesh.window_weight, "window_weight")?;
    validate_finite(mesh.star0, "star0")?;
    validate_finite(mesh.star1, "star1")?;

    let mut xml = String::with_capacity(256 + n * 96 + e * 24);
    xml.push_str("<?xml version=\"1.0\"?>\n");
    xml.push_str(
        "<VTKFile type=\"UnstructuredGrid\" version=\"0.1\" byte_order=\"LittleEndian\">\n",
    );
    xml.push_str("  <UnstructuredGrid>\n");
    writeln!(
        xml,
        "    <Piece NumberOfPoints=\"{n}\" NumberOfCells=\"{e}\">"
    )
    .unwrap();
    xml.push_str("      <Points>\n        <DataArray type=\"Float64\" NumberOfComponents=\"3\" format=\"ascii\">\n");
    for point in mesh.coords_par {
        writeln!(xml, "          {} {} {}", point[0], point[1], point[2]).unwrap();
    }
    xml.push_str("        </DataArray>\n      </Points>\n");
    xml.push_str("      <Cells>\n");
    writeln!(
        xml,
        "        <DataArray type=\"Int64\" Name=\"connectivity\" format=\"ascii\">"
    )
    .unwrap();
    for eid in 0..e {
        writeln!(xml, "          {} {}", mesh.edge_u[eid], mesh.edge_v[eid]).unwrap();
    }
    xml.push_str("        </DataArray>\n");
    writeln!(
        xml,
        "        <DataArray type=\"Int64\" Name=\"offsets\" format=\"ascii\">"
    )
    .unwrap();
    for cell in 1..=e {
        writeln!(xml, "          {}", cell * 2).unwrap();
    }
    xml.push_str("        </DataArray>\n");
    writeln!(
        xml,
        "        <DataArray type=\"UInt8\" Name=\"types\" format=\"ascii\">"
    )
    .unwrap();
    for _ in 0..e {
        xml.push_str("          3\n");
    }
    xml.push_str("        </DataArray>\n      </Cells>\n");
    xml.push_str("      <PointData Scalars=\"star0\">\n");
    let mut push_scalar = |name: &str, values: &[f64]| {
        writeln!(
            xml,
            "        <DataArray type=\"Float64\" Name=\"{name}\" format=\"ascii\">"
        )
        .unwrap();
        for &value in values {
            writeln!(xml, "          {value}").unwrap();
        }
        xml.push_str("        </DataArray>\n");
    };
    push_scalar("window_weight", mesh.window_weight);
    push_scalar("star0", mesh.star0);
    let mut r_par = Vec::with_capacity(n);
    for point in mesh.coords_par {
        r_par.push((point[0] * point[0] + point[1] * point[1] + point[2] * point[2]).sqrt());
    }
    push_scalar("r_par", &r_par);
    for &(name, values) in extra_point_scalars {
        push_scalar(name, values);
    }
    xml.push_str("      </PointData>\n");
    xml.push_str("    </Piece>\n  </UnstructuredGrid>\n</VTKFile>\n");
    atomic_write(path, xml.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_mesh<'a>(
        coords: &'a [[f64; 3]],
        weights: &'a [f64],
        star0: &'a [f64],
        u: &'a [u32],
        v: &'a [u32],
        star1: &'a [f64],
    ) -> MeshView<'a> {
        MeshView {
            coords_par: coords,
            coords_perp: coords,
            window_weight: weights,
            star0,
            edge_u: u,
            edge_v: v,
            star1,
        }
    }

    #[test]
    fn writes_well_formed_vtu_with_extra_scalars() {
        let coords = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let weights = [1.0, 0.5, 0.25];
        let star0 = [0.1, 0.2, 0.3];
        let u = [0u32, 1u32];
        let v = [1u32, 2u32];
        let star1 = [0.9, 0.8];
        let extra = [7.0, 8.0, 9.0];
        let mesh = sample_mesh(&coords, &weights, &star0, &u, &v, &star1);
        let path = std::env::temp_dir().join(format!("e8sim-vtu-{}.vtu", std::process::id()));
        write_mesh_vtu(&path, &mesh, &[("custom", &extra)]).expect("vtu");
        let text = std::fs::read_to_string(&path).expect("read vtu");
        assert!(text.contains("NumberOfPoints=\"3\""));
        assert!(text.contains("NumberOfCells=\"2\""));
        assert!(text.contains("Name=\"window_weight\""));
        assert!(text.contains("Name=\"custom\""));
        assert!(text.contains("          3\n"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn rejects_length_mismatch_and_non_finite() {
        let coords = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        let weights = [1.0];
        let star0 = [0.1, 0.2];
        let u = [0u32];
        let v = [1u32];
        let star1 = [0.9];
        let path = std::env::temp_dir().join(format!("e8sim-vtu-bad-{}.vtu", std::process::id()));
        let mesh = sample_mesh(&coords, &weights, &star0, &u, &v, &star1);
        assert!(write_mesh_vtu(&path, &mesh, &[]).is_err());
        let weights_ok = [1.0, 1.0];
        let star0_bad = [0.1, f64::NAN];
        let mesh_bad = sample_mesh(&coords, &weights_ok, &star0_bad, &u, &v, &star1);
        assert!(write_mesh_vtu(&path, &mesh_bad, &[]).is_err());
    }
}
