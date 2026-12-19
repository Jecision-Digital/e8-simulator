//! C-2：諧振塔 Z_harm 反解＋KK 塔 RGE 掃描（三張表）。

use sim_search::c2_harmonic_rge::*;
use sim_search::c3_dwave::d6_geometry;

fn b0_row(ladder: Ladder, b_kk: f64) -> String {
    let (m_kk, _) = (M_PL_GEV / 83.0, 0usize);
    let v = alpha_inv_at(ladder, m_kk, m_lat_uv(), -10.0, b_kk);
    match landau_pole_scale(ladder, 83.0, -10.0, b_kk) {
        Some(mu) => format!("LP @ {mu:.3e}"),
        None => format!("{v:.4}"),
    }
}

fn main() {
    let backend = sim_search::ComputeBackend::select();
    let solver = backend.symmetric();

    println!("=== baseline (sim_oracle::rge, blind-eval disabled) ===");
    if let Some((mg, ag, mm)) = ps3_baseline_check() {
        println!("m_gut = {mg:.6e} GeV, alpha_gut^-1 = {ag:.4}, mismatch = {mm:.3e}");
    } else {
        println!("baseline unavailable (rge feature path returned None)");
    }

    println!();
    println!("=== TABLE 1: Z_harm = 43.36 calibration ===");
    println!("| tower | x* = omega/M_lat | M_KK* (GeV) | R_perp* (ell_P) | R_wall* = pi R* | R*-80.9 | R*-83.0 |");
    println!("| :--- | ---: | ---: | ---: | ---: | ---: | ---: |");
    for c in analytic_towers().expect("analytic towers") {
        println!(
            "| {} | {:.6e} | {:.6e} | {:.4} | {:.3} | {:+.3} | {:+.3} |",
            c.name,
            c.x_star,
            c.m_kk_gev,
            c.r_perp,
            c.r_perp * std::f64::consts::PI,
            c.r_perp - psi_ill_lower(),
            c.r_perp - r_perp_target()
        );
    }
    // (d) 離散 D6 DEC 諧振譜。
    let dec = d6_geometry(8.2, [0.0; 3]);
    let disc = |x: f64| {
        discrete_partition(&dec, x, solver.as_ref())
            .expect("discrete partition")
            .0
    };
    if let Some(x4) = solve_decreasing(disc, z_harm_target()) {
        let m_kk = x4 * m_lat_uv();
        let r_perp = M_PL_GEV / m_kk;
        let z_disc = disc(x4);
        let dev1 = (z_disc - z1(x4)).abs() / z1(x4);
        let dev2 = (z_disc - z2(x4)).abs() / z2(x4);
        println!(
            "| DEC-D6 (R_int=5.2) | {:.6e} | {:.6e} | {:.4} | {:.3} | {:+.3} | {:+.3} |",
            x4,
            m_kk,
            r_perp,
            r_perp * std::f64::consts::PI,
            r_perp - psi_ill_lower(),
            r_perp - r_perp_target()
        );
        println!(
            "| ↳ discretization deviation | vs Z1: {:.3}% | vs Z2: {:.3}% | | | |",
            dev1 * 100.0,
            dev2 * 100.0
        );
    }

    println!();
    println!(
        "=== TABLE 2: KK tower RGE (b0 = 0), M_UV = M_lat,UV = {:.3e} GeV ===",
        m_lat_uv()
    );
    println!("| ladder | R_perp (l_P) | M_KK (GeV) | n_max | N_KK | a_uv^-1 (b=-7.33) | (b=+1) | (b=+4) | (b=+10) |");
    println!("| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    let rs = [
        20.0_f64,
        40.0,
        60.0,
        psi_ill_lower(),
        r_perp_target(),
        100.0,
        150.0,
        200.0,
    ];
    for ladder in [Ladder::Linear, Ladder::Sqrt] {
        for row in rge_rows(ladder, &rs) {
            let fmt = |i: usize| -> String {
                match row.lp[i] {
                    Some(mu) => format!("LP @ {mu:.3e}"),
                    None => format!("{:.4}", row.alpha_inv[i]),
                }
            };
            println!(
                "| {} | {:.1} | {:.4e} | {} | {} | {} | {} | {} | {} |",
                if row.ladder == Ladder::Linear {
                    "linear"
                } else {
                    "sqrt"
                },
                row.r_perp,
                row.m_kk_gev,
                row.n_max,
                row.n_kk,
                fmt(0),
                fmt(1),
                fmt(2),
                fmt(3)
            );
        }
    }
    println!(
        "| linear (b0=-10) | 83.0 | {:.4e} | 15 | 815 | {} | {} | {} | {} |",
        M_PL_GEV / 83.0,
        b0_row(Ladder::Linear, -7.333),
        b0_row(Ladder::Linear, 1.0),
        b0_row(Ladder::Linear, 4.0),
        b0_row(Ladder::Linear, 10.0)
    );
    println!(
        "| sqrt (b0=-10) | 83.0 | {:.4e} | 235 | {:.0} | {} | {} | {} | {} |",
        M_PL_GEV / 83.0,
        n_kk_total(Ladder::Sqrt, M_PL_GEV / 83.0, 235),
        b0_row(Ladder::Sqrt, -7.333),
        b0_row(Ladder::Sqrt, 1.0),
        b0_row(Ladder::Sqrt, 4.0),
        b0_row(Ladder::Sqrt, 10.0)
    );

    println!();
    println!("=== TABLE 3: Landau-pole window (b_kk > 0) ===");
    println!("| ladder | b_kk | R_max (a^-1=1) | R_max (a^-1=0) | M_KK(R_max0) | >15 M_GUT? | vs 80.9 | vs 83.0 |");
    println!("| :--- | ---: | ---: | ---: | ---: | :---: | ---: | ---: |");
    for ladder in [Ladder::Linear, Ladder::Sqrt] {
        for b in [1.0_f64, 4.0, 10.0] {
            let r1 = max_r_for_level(ladder, b, 1.0);
            let r0 = max_r_for_level(ladder, b, 0.0);
            if let (Some(r1), Some(r0)) = (r1, r0) {
                let m_kk = M_PL_GEV / r0;
                println!(
                    "| {} | {:.3} | {:.2} | {:.2} | {:.4e} | {} | {:+.2} | {:+.2} |",
                    if ladder == Ladder::Linear {
                        "linear"
                    } else {
                        "sqrt"
                    },
                    b,
                    r1,
                    r0,
                    m_kk,
                    if m_kk > 15.0 * m_gut() { "yes" } else { "NO" },
                    r0 - psi_ill_lower(),
                    r0 - r_perp_target()
                );
            }
        }
    }
}
