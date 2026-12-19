### Visual audit summary

| artifact | N points | fields shown | checks | notes |
| :--- | ---: | :--- | :---: | :--- |
| c2.vtu | 645 | star0 | PASS | star0: 0–p99.5 = 0–1.77 (nonzero 100.0%) |
| c3.vtu | 303 | d_wave_density, d_wave_mode0 | PASS | d_wave_density: gamma=0.42, vmax(p99.5)=0.0694 (nonzero 100.0%); d_wave_mode0: symmetric p98 = ±0.152 (nonzero 100.0%) |
| g2.vtu | 645 | d_wave_density, d_wave_mode0 | PASS | d_wave_density: gamma=0.42, vmax(p99.5)=0.0696 (nonzero 100.0%); d_wave_mode0: symmetric p98 = ±0.151 (nonzero 100.0%) |
| g3.vtu | 2,477 | prob_density, grav_potential, adm_psi_c | PASS | prob_density: gamma=0.42, vmax(p99.5)=0.00546 (nonzero 100.0%); grav_potential: p1–p99.5 = [-0.571, -0.206] (nonzero 100.0%); adm_psi_c: p1–p99.5 = [1.01, 1.029] (nonzero 100.0%) |
| h1a_star.vtu | 3,167 | prob_density, grav_potential, adm_psi_c | PASS | prob_density: gamma=0.42, vmax(p99.5)=0.00474 (nonzero 100.0%); grav_potential: p1–p99.5 = [-0.485, -0.186] (nonzero 100.0%); adm_psi_c: p1–p99.5 = [1.037, 1.109] (nonzero 100.0%) |
| h1b_higgs_core.vtu | 1,727 | higgs_vev, ricci_r3, adm_psi_c | PASS | higgs_vev: p1–p99.5 = [0.5257, 0.91] (nonzero 100.0%); ricci_r3: gamma=0.42, vmax(p99.5)=0.872 (nonzero 100.0%); adm_psi_c: p1–p99.5 = [1.045, 1.209] (nonzero 100.0%) |
| m1.vtu | 303 | monopole_gs_density | PASS | monopole_gs_density: gamma=0.42, vmax(p99.5)=0.123 (nonzero 99.7%) |
| m2_hedgehog.vtu | 1,727 | higgs_norm, mag_energy_density | PASS | higgs_norm: 0–p99.5 = 0–1 (nonzero 17.5%); mag_energy_density: gamma=0.42, vmax(p99.5)=0.0968 (nonzero 17.5%) |
| qg2a_bmv_setup.vtu | 3,167 | rho_superpos, grav_potential_diff | PASS | rho_superpos: log 1.2e-07–0.012 (nonzero 100.0%); grav_potential_diff: symmetric p98 = ±0.438 (nonzero 99.7%) |
| qg2b_gw_wavepacket.vtu | 3,167 | gw_energy_density, h_plus, h_cross, div_h_norm | PASS | gw_energy_density: gamma=0.42, vmax(p99.5)=0.0288 (nonzero 100.0%); h_plus: symmetric p98 = ±0.118 (nonzero 100.0%); h_cross: symmetric p98 = ±0.0079 (nonzero 100.0%); div_h_norm: gamma=0.42, vmax(p99.5)=0.0617 (nonzero 100.0%) |
| s1_lightcone_t32.vtu | 7,039 | prob_density, psi_real | PASS | prob_density: gamma=0.42, vmax(p99.5)=0.00268 (nonzero 100.0%); psi_real: SymLog ±0.616 (thr=0.00064) (nonzero 100.0%) |
| w8_fopt_bubble_d6.vtu | 1,727 | h_field, s_field, wall_energy_density | PASS | h_field: gamma=0.42, vmax(p99.5)=5.54 (nonzero 100.0%); s_field: 0–p99.5 = 0–6 (nonzero 100.0%); wall_energy_density: gamma=0.42, vmax(p99.5)=17.1 (nonzero 100.0%) |
| m1_scatter.pvd | 945 | prob_density, psi_real | PASS | 5 frames; common scales; centroid shift=1.27; peak drop=14.9x |

**All visual checks passed.**

Checks performed per artifact: fields finite, fields non-constant, rendered PNG/GIF non-blank (pixel variance + unique colors), animation frames share identical coordinates, wavepacket actually moves/decays.

Artifacts are written to notebooks/renders/ (also embedded above). To inspect a new VTU, add it to PREFERRED_FIELDS (or let the notebook auto-select all non-geometry fields).

Rendering notes:
- signed fields use a symmetric RdBu_r scale; heavy-tailed signed fields switch to SymLog;
- non-negative fields use a 0-p99.5 scale, with a gamma=0.42 power stretch when the distribution is strongly skewed; rho_superpos uses a log scale with sub-threshold points ghosted;
- zero-heavy fields draw zero/near-zero points as faint gray background so the active region is readable;
- animation uses fixed color limits across all frames, so intensity decay is visible rather than rescaled away.
