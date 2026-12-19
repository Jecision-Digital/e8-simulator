#![forbid(unsafe_code)]
//! sim-geom：Zone A 幾何與 DEC 網格層。
//!
//! E8SIM-3：由舊母倉無損搬遷 11 支 D6 -> H3 幾何／Voronoi／DEC 權威函式，
//! 建立 DOD SoA 快照（DecMeshSnapshot）、D6LatticeEngine 與純 Rust 對稱特徵值
//! 黃金參考核，並以六道黃金回歸測試鎖死 Paper 5 G1 與 Paper 6 G0-1。

pub mod eigensolver;
pub mod engine;
pub mod lattice;
pub mod regge;
pub mod snapshot;

pub use eigensolver::PureRustSymmetricEigensolver;
pub use engine::{snapshot_from_full_dec, D6LatticeEngine};
pub use lattice::{build_dec_for_mesh, generate_poisson_points, MeshKind};
pub use snapshot::DecMeshSnapshot;

/// 本 crate 在 workspace 中的名稱。
pub const CRATE_NAME: &str = "sim-geom";

/// 上游 core crate 名稱（證明內部依賴已接線）。
pub use sim_core::CRATE_NAME as CORE_CRATE_NAME;

#[cfg(test)]
mod tests {
    use super::{CORE_CRATE_NAME, CRATE_NAME};

    #[test]
    fn internal_core_dependency_is_wired() {
        assert_eq!(CRATE_NAME, "sim-geom");
        assert_eq!(CORE_CRATE_NAME, "sim-core");
    }
}
