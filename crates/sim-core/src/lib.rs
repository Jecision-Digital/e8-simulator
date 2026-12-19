#![forbid(unsafe_code)]
//! sim-core：Zone A 知識領域層（量綱、分區常數、核心 trait）。
//!
//! ARCHITECTURE v1.2.1 第四節 1–7 之零外部依賴核心合約。

pub mod constants;
pub mod io;
pub mod params;
pub mod records;
pub mod traits;
pub mod units;

pub use traits::{
    ComplexGemmEngine, ComplexSvd, ComplexSvdEngine, GemmDescriptor, GemmTranspose, SvdDescriptor,
};

/// 本 crate 在 workspace 中的名稱。
pub const CRATE_NAME: &str = "sim-core";

#[cfg(test)]
mod tests {
    use super::CRATE_NAME;

    #[test]
    fn crate_name_is_stable() {
        assert_eq!(CRATE_NAME, "sim-core");
    }
}
