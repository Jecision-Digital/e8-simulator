#![cfg(all(feature = "accel-accelerate", target_os = "macos"))]
//! E8SIM-10B（v1.3）：FP32 cheevd_ 粗篩 vs FP64 zheevd_ 的精度鎖。
//!
//! Stage 2A 允許 FP32 粗篩；本測試要求同一矩陣上 max|Δλ| < 1e-4（n = 2/8/32/64，
//! 隨機厄米與簡併 A ⊗ I₂ 兩類）。

use sim_search::accel::AccelerateHermitianEigensolver;

fn random_hermitian(n: usize, seed: u64) -> Vec<[f64; 2]> {
    let mut state = seed;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 11) as f64) / ((1u64 << 53) as f64) - 0.5
    };
    let mut matrix = vec![[0.0_f64; 2]; n * n];
    for i in 0..n {
        for j in i..n {
            let re = next();
            let im = next();
            if i == j {
                matrix[i * n + j] = [re, 0.0];
            } else {
                matrix[i * n + j] = [re, im];
                matrix[j * n + i] = [re, -im];
            }
        }
    }
    matrix
}

/// 簡併矩陣：A ⊗ I₂（每特徵值二重簡併），A 為對稱三對角。
fn degenerate_hermitian(n: usize) -> Vec<[f64; 2]> {
    assert_eq!(n % 2, 0);
    let m = n / 2;
    let mut a = vec![0.0_f64; m * m];
    for i in 0..m {
        a[i * m + i] = (i as f64 - m as f64 / 2.0) * 0.5;
        if i + 1 < m {
            a[i * m + i + 1] = 0.25;
            a[(i + 1) * m + i] = 0.25;
        }
    }
    let mut matrix = vec![[0.0_f64; 2]; n * n];
    for i in 0..m {
        for j in 0..m {
            let value = [a[i * m + j], 0.0];
            for block in 0..2 {
                matrix[(2 * i + block) * n + (2 * j + block)] = value;
            }
        }
    }
    matrix
}

fn assert_fp32_close(label: &str, matrix: &[[f64; 2]], n: usize) {
    let solver = AccelerateHermitianEigensolver::new();
    let reference = solver
        .solve_complex_hermitian_eigenvalues(n, matrix)
        .expect("FP64 zheevd JOBZ=N");
    let screened = solver
        .solve_complex_hermitian_eigenvalues_f32(n, matrix)
        .expect("FP32 cheevd JOBZ=N");
    assert_eq!(reference.len(), n);
    assert_eq!(screened.len(), n);
    let mut max_delta = 0.0_f64;
    for (left, right) in reference.iter().zip(screened.iter()) {
        assert!(right.is_finite(), "{label}: non-finite FP32 eigenvalue");
        max_delta = max_delta.max((left - right).abs());
    }
    assert!(
        max_delta < 1e-4,
        "{label}: FP32 vs FP64 max|dlambda| = {max_delta:.3e} (n = {n})"
    );
    println!("{label} n={n}: max|dlambda| = {max_delta:.3e}");
}

#[test]
fn fp32_cheevd_matches_fp64_zheevd() {
    for n in [2usize, 8, 32, 64] {
        assert_fp32_close("random", &random_hermitian(n, 0x5EED_1234 + n as u64), n);
        assert_fp32_close("degenerate", &degenerate_hermitian(n), n);
    }
}

#[test]
fn fp32_is_default_stage2a_precision_on_accelerate() {
    use sim_search::pipeline::{C1EigenBackend, Stage2APrecision};
    let backend = C1EigenBackend::select();
    assert!(backend.is_accelerated(), "test requires accel feature");
    assert_eq!(
        backend.default_stage2a_precision(),
        Stage2APrecision::Fp32Screen
    );
    assert_eq!(Stage2APrecision::Fp32Screen.as_str(), "fp32_coarse");
    assert_eq!(Stage2APrecision::Fp64.as_str(), "fp64_strict");
}
