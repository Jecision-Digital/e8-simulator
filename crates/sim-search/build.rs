//! E8SIM-7B build script：只在 macOS 目標且開啟 accel-accelerate feature 時
//! 連結系統 Accelerate framework。未開 feature 或非 macOS 時不輸出任何連結指令，
//! 因此預設建置與其他平台完全不受影響（也不需要任何 SDK）。

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=OPENBLAS_LIB_DIR");
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let accelerate_enabled = std::env::var_os("CARGO_FEATURE_ACCEL_ACCELERATE").is_some();
    if target_os == "macos" && accelerate_enabled {
        // LAPACK（zheevd_/dsyevd_）由系統 Accelerate framework 提供，不需第三方 crate。
        println!("cargo:rustc-link-lib=framework=Accelerate");
    }
    if std::env::var_os("CARGO_FEATURE_ACCEL_OPENBLAS").is_some() {
        if let Some(dir) = std::env::var_os("OPENBLAS_LIB_DIR") {
            // 僅在使用者顯式指定時加入搜尋路徑；其餘使用系統 linker 預設路徑。
            println!("cargo:rustc-link-search=native={}", dir.to_string_lossy());
        }
        println!("cargo:rustc-link-lib=openblas");
    }
}
