# E8-Simulator 實驗總目錄（Experiments Index）

> 版本：`sim-v0.9.3`（2026-12-16，診斷附加波）；v0.9.2 封板內容：`QG-4A` 對稱約化 Midi-Superspace 4D Lorentzian Mixmaster WDW 耦合和弦＋`QG-4B` 真・洛倫茲 Picard–Lefschetz 複數頂針；v0.9.3 追加 `OP-MPS-01`（`M_PS = 1.11e11 GeV` 路線 A 兩圈 RGE 母群收斂診斷）但**不新增索引項**（37 項不變），表格見 `results/w8_4_mps_o5_probe/tables.txt`。
> 唯一權威技術憲法：`docs/sim/source/architecture_v1_9_0.md`（FROZEN；`v1.8.0`／`v1.7.0`／`v1.6.0`／`v1.5.0`／`v1.4.0` 保留為歷史快照）。
> 本表只索引**已封存**的實驗線；所有「核心實測」數字均逐一對回 repo 內 `results/*` 原始檔（來源欄標示），
> 其中 v0.6 的 15 項、v0.7 的 5 項、v0.8 的 3 項、v0.9 的 2 項與 v0.9.2 的 2 項以 `results/*/tables.txt` 為唯一真值來源；抄不到的項目以 `—` 表示（v0.9.2 數值已於封板時自 `results/w10_1_lorentzian_4d_qg/tables.txt` 填入）。
> v0.9 數值已於封板時自 `results/w9_1_radion_and_acoustic/tables.txt` 填入。

## 總覽

- **v0.9.3 診斷附加（不計入索引）**：`examples/cw8_mps_o5_probe.rs` → `results/w8_4_mps_o5_probe/tables.txt`（Table 1：Row #5/#6 在 `M_PS` 的耦合、比值與 `r_flat`；Table 2：正門戶 `O(5)` 掃描之 `rel_spread_O5` 與沿 `mu` 的局部極小；Table 3：超普朗克全域搜尋的誠實排除紀錄）；新增 1 道快速鎖 `op_mps_01_r_flat_and_o5_gap_lock`（`tests/cw8_sm_bsm_scan_locks.rs`）；37 項索引、29 範本、25 集中稽核鎖、11 模組／45 錨點不變。
- **v0.9.2 里程碑**：Zone B `cw10_lorentzian_wdw_chord`、`cw10_lefschetz_thimble`（Zone A 零行改動）；**2 項** v0.9.2 實驗（`QG-4A` 對稱約化 Midi-Superspace 4D 洛倫茲 Mixmaster WDW 耦合和弦＋混合 Q3／五能標撥弦；`QG-4B` 真・洛倫茲 Picard–Lefschetz 複數頂針、對路徑 I 4D WDW 全階交叉驗證與 FLT 微擾不穩定性誠實審計）；新增 `LorentzianChord.lean`（11 模組／45 錨點）、2 道集中稽核鎖（總數 25）、2 份新範本（全倉 29 份、22 個 SuiteSpec kind）。
- **v0.9 里程碑**：Zone B `cw9_radion_spectrum`、`cw9_acoustic_universe`（Zone A 零行改動）；**2 項** v0.9 實驗（W1 高維重力影子（Radion）跡反常光譜刀對撞 2026 LHC、W2 幾何頻率與聲學宇宙譜：譜維度流動＋3D `D_6` 雙牆高斯濾波器）；新增 `RadionConformal.lean`（10 模組／41 錨點）、2 道集中稽核鎖（總數 23）、2 份新範本（全倉 27 份、20 個 SuiteSpec kind）。
- **v0.8 里程碑**：Zone B `cw8_higgs_inputs`、`cw8_singlet_beta`、`cw8_singlet_rge`、`cw8_ewpo_sobol`、`cw8_sm_bsm_scan`、`cw8_fopt_potential`、`cw8_d6_fopt`（Zone A 零行改動）；**3 項** v0.8 實驗（W1 兩圈 SM+σ+N_R RGE＋LHC IR 裁判、W2 精確 s-波么正性＋Sobol＋1-loop EWPO＋四軌走廊、W3 LHC 直接共振 hh/ZZ＋0D→1D→3D D6 雙場 FOPT）。
- **v0.7 里程碑**：Zone A `sim-geom::regge`（4 檔、6 道黃金鎖）＋ Zone B `cw5_regge_{hmc,hessian,ensemble}`、`cw6_{double_wall_regge,double_wall_cavity,chiral_quench,chiral_quench_ops}`、`cw7_{dynamic_tower_rge,regge_collins_oneloop}`；**5 項** v0.7 實驗（QG-3A＋牆 1–4）。
- **v0.6 里程碑**：Pool A **8/8** ＋ Pool B **7/7** = **15/15**（Waves 1–4，全部純 FP64 真物理、零假綠）。
- **形式化**：Lean 4.36.0 共 **11 模組 / 45 個 Rust 錨點**（v0.8 新增 `HiggsSinglet.lean` 4 定理／4 錨點；v0.9 新增 `RadionConformal.lean` 4 定理／4 錨點；v0.9.2 新增 `LorentzianChord.lean` 4 定理／4 錨點），零 `sorry`、零自訂公理。
- **集中稽核**：`crates/sim-search/tests/numerical_audit_locks.rs` **25/25 PASS**（v0.8 新增 3 鎖：W1 O(5)＋SM 兩圈 RGE、W2 么正性／EWPO／走廊、W3 D6 FOPT bounce＋直接 LHC；v0.9 新增 2 鎖：`audit_v09_radion_conformal_trace_anomaly_and_lhc_bounds`、`audit_v09_acoustic_spectral_dimension_and_d6_filter`；v0.9.2 新增 2 鎖：`audit_v092_lorentzian_wdw_chord_and_page_wootters_bounce`、`audit_v092_lefschetz_thimble_matches_wdw_and_flt_audit`）。
- **索引範圍**：6 條核心線（v0.4 前封存）＋ v0.5 4 條（H-1A／H-1B／S-1／QG-1・QG-2A）＋ v0.6 **15 項**＋ v0.7 **5 項**＋ v0.8 **3 項**＋ v0.9 **2 項**＋ v0.9.2 **2 項** = **37 項索引**。
- **向後相容**：既有 6 條核心線的 `.toml` 契約不變；v0.8、v0.9 與 v0.9.2 各以新範本接入統一 Playground 入口（全倉共 **29 份**範本、22 個 SuiteSpec kind）。

## 總表（核心 6 線，v0.4 前封存）

| 實驗線 | 程式碼模組 | example / spec | 最終輸出 | 核心實測（來源） | commit | 一行重現 |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **C-1 / C-1W** | `crates/sim-search/src/pipeline.rs`、`chiral.rs`、`chiral_caliper.rs`、`crates/sim-fields/src/photon.rs` | `examples` 無；spec `experiments/c1_wide_window_v1.toml`、`experiments/archive/c1_phase14a/c1_lambda_*.toml`、`archive/c1_phase14a/c1w_fs_*`、`archive/c1_phase14a/c1w_m0z_*` | `results/c1_wide_window_v1/`（stage1/2 summary）、`results/lambda_scan/lam_*`、`results/fs_scan/`、`results/m0_scan/` | HardStep 基線 DSI amp **6.682e-2**、div **2.57e-15**；κ=1.5 時 a1/mean **1.455e-2**（`stage2_summary.tsv`）；λ=0.60：A1 **1.8923e-2**、mean **1.3389e-2**、m_gamma **2.708944e-14**、c_EM² **1.0441**（`lambda_scan/lam_060/stage2_summary.tsv`）；寬窗否證：DSI 地板 **6.34%**、無 <0.5% 孤島（`C1W_DECISION_EXPERIMENTS_LOG.md`）；**C-1W 有限尺寸註記：正典 C-1 與 B-6 隨機視窗仍嚴格維持 `m_gamma < 1e-12`，但三個大有限尺寸 `c1w_fs_*` 掃描點 `c1w_fs_050_r900`=`2.745359e-12`、`c1w_fs_060_r900`=`3.362643e-12`、`c1w_fs_080_r820`=`1.056932e-12` 微幅超過 `1e-12` 嚴格閘門，如實保留並標註為有限尺寸 FP64 條件數地板，不列為通過 G5 閘門。** | `62665b3`（C-1W log）、`59e2238`（2V 修復）、milestone `3f2c9de` | `./target/release/sim-cli run --spec experiments/archive/c1_phase14a/c1_lambda_060.toml --out-dir results/lambda_scan/lam_060 --stage all`（長規格以 Apple Accelerate 建置的 `sim-cli` 執行；非 macOS 的慢速參考路徑需 `--allow-slow-reference`） |
| **C-2** | `crates/sim-search/src/c2_harmonic_rge.rs` | `examples/c2_harmonic_rge_scan.rs` | `results/c2_harmonic_rge/tables.txt` | Z_harm=**43.36**；QHO-gauss R_wall=**79.375**、DEC-D6=**48.485**；N_KK：linear R=83→**815**、sqrt R=83→**2,218,635**；最佳 LP-free：linear b=1 `R_max(α⁻¹=0)`=**78.50**（`tables.txt` 表 1/2/3） | `3f2c9de` | `cargo run --release -p sim-search --features accel-accelerate --example c2_harmonic_rge_scan` |
| **C-3 / C-3b** | `crates/sim-search/src/c3_dwave.rs` | `examples/c3_dwave_splitting.rs` | `results/c3_dwave/tables.txt`（表 1/2）、`results/c3_dwave/c3b_scaling.txt`（表 3/4） | HO4 d：D6 **1.288e-14**（5 重）、Z3 **1.092e-1**（2+3）；C-3b L=2：V=**3059**、D6 mean=**1.972e-2 ± 3.434e-3**（n_ph=16）< Z3 **2.222e-2**；f：D6 **4+3**（`c3b_scaling.txt`） | `59782ef`（C-3b n_ph=16 加固）、`e86a665` | `cargo run --release -p sim-search --features accel-accelerate --example c3_dwave_splitting` |
| **M-1** | `crates/sim-search/src/cm1_monopole.rs` | `examples/cm1_dirac_monopole.rs` | `results/cm1_monopole/tables.txt` | 弦隱身：n_D=1/2/5 max\|ΔE\|=**3.197e-14 / 1.421e-14 / 2.487e-14**，n_D=0.5 為 **5.949e-1**（現形）；n_D=5：D6 六重 **7.105e-15**、Z3 劈裂 **1.368e-1**（`tables.txt` 表 1/2） | `566554c`（模組）、`571b6a1`（鎖） | `cargo run --release -p sim-search --features accel-accelerate --example cm1_dirac_monopole` |
| **G-1 / G-2** | `crates/sim-geom/src/engine.rs`、`lattice.rs`＋`crates/sim-search/src/cg_metric_probe.rs` | `examples/g1_metric_summary.rs`（G-1）、`examples/cg_tidal_metric_probe.rs`（G-2） | `results/g1_metric/tables.txt`、`results/cg_metric_probe/tables.txt` | G-1：Diagonal([2,0.5,1]) V=**381**、min_star0=**0.612**、密度 **1.0082**；shear V=**379**、min_star0=**0.668**、密度 **0.9901**；G-2：D6 斜率 **0.96559–0.96562**，adaptive=fixed（V=645），Z3 假劈裂 **1.092e-1**（`cg_metric_probe/tables.txt`） | `05e41ca` | `cargo run --release -p sim-search --features accel-accelerate --example cg_tidal_metric_probe` |
| **G-3** | `crates/sim-search/src/cg3_self_gravity.rs` | `examples/cg3_self_gravity_soliton.rs` | `results/cg3_self_gravity/tables.txt` | 表 1：D6 g=20 R=9 → Etot/λ²=**−0.0953**、r_rms·λ=**3.347**、virial=**0.7316**；g=30 → r_rms·λ=**3.706**（相變未在 g≤30 出現）；表 2：D6 **7.772e-15** vs Z3 **2.850e-1**；表 3：α=0.10 → r_rms **3.699**、Etot **−0.0896**、T_adm **0.1314** | `6e1970f`（模組/修正）、`dd0a568`（example） | `cargo run --release -p sim-search --features accel-accelerate --example cg3_self_gravity_soliton` |

## 正典範本（top-level，`sim-cli run --spec` 統一入口）

| file | kind | 實驗線 | 版本 |
| :--- | :--- | :--- | :--- |
| `experiments/c1_smooth_window_v1_1.toml` | c1 | C-1 主規格（逐字保留） | v0.4／向後相容 |
| `experiments/c1_wide_window_v1.toml` | c1 | C-1W 寬窗 | v0.4／向後相容 |
| `experiments/c2_harmonic_rge.toml` | c2 | C-2 | v0.4／向後相容 |
| `experiments/c3_dwave.toml` | c3 | C-3／C-3b | v0.4／向後相容 |
| `experiments/m1_monopole.toml` | m1 | M-1 | v0.4／向後相容 |
| `experiments/g1_g2_tidal.toml` | g2 | G-1／G-2 | v0.4／向後相容 |
| `experiments/g3_self_gravity.toml` | g3 | G-3 | v0.4／向後相容 |
| `experiments/w1_zeeman.toml` | `w1_zeeman` | A-6／A-8／B-7／B-1（C-3b L=2.5/3.0） | v0.6 Wave 5B |
| `experiments/w2_gauge_higgs.toml` | `w2_gauge_higgs` | A-1／A-7 | v0.6 Wave 5B |
| `experiments/w2_su2_monopole.toml` | `w2_su2_monopole` | A-4 | v0.6 Wave 5B |
| `experiments/w2_jackiw_rebbi.toml` | `w2_jackiw_rebbi` | A-5 | v0.6 Wave 5B |
| `experiments/w3_double_wall.toml` | `w3_double_wall` | B-5 | v0.6 Wave 5B |
| `experiments/w3_self_consistent_qg.toml` | `w3_self_consistent_qg` | B-3 | v0.6 Wave 5B |
| `experiments/w3_collapse_phase.toml` | `w3_collapse_phase` | B-2 | v0.6 Wave 5B |
| `experiments/w3_c1_window_probe.toml` | `w3_c1_window_probe` | B-6 | v0.6 Wave 5B |
| `experiments/w4_spin2_graviton.toml` | `w4_spin2_graviton` | A-2 | v0.6 Wave 5B |
| `experiments/w4_quantum_bounce.toml` | `w4_quantum_bounce` | A-3 | v0.6 Wave 5B |
| `experiments/w4_adaptive_horizon.toml` | `w4_adaptive_horizon` | B-4 | v0.6 Wave 5B |
| `experiments/w7_regge_hmc.toml` | `w7_regge_hmc` | v0.7-W2 QG-3A（動態 Regge＋R² HMC 系綜） | v0.7 Wave 4 封板 |
| `experiments/w7_double_wall_regge.toml` | `w7_double_wall_regge` | v0.7-W3 牆 1（動態耦合雙牆 Regge） | v0.7 Wave 4 封板 |
| `experiments/w7_chiral_quench.toml` | `w7_chiral_quench` | v0.7-W3 牆 2（16V 手性零模淬火） | v0.7 Wave 4 封板 |
| `experiments/w7_collins_and_tower.toml` | `w7_collins_and_tower` | v0.7-W4 牆 3／牆 4（動態頻率塔 RGE／單圈 Collins） | v0.7 Wave 4 封板 |
| `experiments/w8_singlet_rge.toml` | `w8_singlet_rge` | v0.8-W1 兩圈 SM+σ+N_R RGE＋2026-12 LHC IR 裁判 | v0.8 Wave 3 封板 |
| `experiments/w8_sm_bsm_scan.toml` | `w8_sm_bsm_scan` | v0.8-W2 精確 s-波么正性＋4D Sobol＋1-loop EWPO＋四軌存活走廊 | v0.8 Wave 3 封板 |
| `experiments/w8_d6_fopt.toml` | `w8_d6_fopt` | v0.8-W3 LHC 直接共振 hh/ZZ＋0D→1D→3D D6 雙場 FOPT | v0.8 Wave 3 封板 |
| `experiments/w9_radion_spectrum.toml` | `w9_radion_spectrum` | v0.9-W1 高維重力影子（Radion）跡反常光譜刀＋2026 LHC 四通道 | v0.9 封板 |
| `experiments/w9_acoustic_universe.toml` | `w9_acoustic_universe` | v0.9-W2 全能標譜維度流動＋3D `D_6` 雙牆高斯濾波器 | v0.9 封板 |
| `experiments/w10_lorentzian_wdw_chord.toml` | `w10_lorentzian_wdw_chord` | v0.9.2-QG-4A 對稱約化 Midi-Superspace 4D 洛倫茲 Mixmaster WDW 耦合和弦＋Page–Wootters 反彈 | v0.9.2 封板 |
| `experiments/w10_lefschetz_thimble.toml` | `w10_lefschetz_thimble` | v0.9.2-QG-4B 真・洛倫茲 Picard–Lefschetz 複數頂針＋WDW 交叉驗證＋FLT 誠實審計 | v0.9.2 封板 |

> 11 份 v0.6＋4 份 v0.7＋3 份 v0.8＋2 份 v0.9＋2 份 v0.9.2 共 22 份 Playground 範本的 `kind` 與檔名 stem 同名（`V06_SUITES` 白名單已擴為 22 個 kind；名稱保留為歷史相容）；連同 7 份核心範本全倉共 **29 份**。統一以 `sim-cli run --spec experiments/<id>.toml --out-dir <dir>` 執行，
> 輸出 `tables.txt` ＋ `run_manifest.json`；支援的套件加 `--export-vtu` 可一併匯出 `.vtu`。既有 6 條線的 `.toml` 契約 100% 向後相容。
> B-1（C-3b L scaling）已納入 `w1_zeeman` 範本（`c3b_scan`），亦保留 `cw1_pool_ab_wave1` example 對照。
> 19 份歷史單點規格已歸檔至 `experiments/archive/c1_phase14a/`。

## v0.5.0 新增實驗線（2026-12-11）

| 線 | 主要結果 | 重現 |
| :--- | :--- | :--- |
| H-1A 希格斯自重力 | α=0.20 λ=0 r_rms=0.040；λ=20 → 3.967；R=15 virial=0.956 | `cargo run --release -p sim-search --features accel-accelerate --example ch1_higgs_boson_star` |
| H-1B 離散 Weyl／墨西哥帽 | 4D ξ=1/6 rel=2.6e-15；3D ξ=1/8 rel=5.8e-15；PS-3 λ_h(n=0,1,2)=0.606983/0.455237/0.509866 | `cargo run --release -p sim-search --features accel-accelerate --example ch1b_mexican_hat_weyl` |
| S-1 呼吸光譜／光錐 | ω_fft 0.265706→0.279875；Q_eff 4.82/5.11；D6 aniso 0.190 vs Z3 1.526 | `cargo run --release -p sim-search --features accel-accelerate --example cs1_resonance_and_lightcone` |
| QG-1/QG-2A | α_EE=2.504e-2（2-param 0.961×SSOT）；MOTS r_H=2.25；Ω_BMV=+0.1871；D6 0.066 vs Z3 0.125 | `cargo run --release -p sim-search --features accel-accelerate --example cqg_entanglement_and_bmv` |

VTU：`results/vtu/h1a_star.vtu`、`h1b_higgs_core.vtu`、`s1_lightcone_t32.vtu`、`qg2a_bmv_setup.vtu`。

## v0.6 Waves 1–4：15 項實驗總表

| Wave | commit | 實驗（依 Pool 編號） |
| :--- | :--- | :--- |
| **Wave 1** | `2c97e33`（＋`5034b4a`、`1664462`） | B-1・A-6・A-8・B-7 |
| **Wave 2** | `f6e6945`→`3d5d679`・`c8c75b1`・`342df43` | A-4・A-5・A-1・A-7 |
| **Wave 3** | `792dc90`・`0f59815`・`0d74446`→`923d2ca`・`1aa7ddf`→`de2cdbd` | B-5・B-3・B-2・B-6 |
| **Wave 4** | `740248a`＋`4bb2a0f`・`0d9a6eb`・`1a8a63c` | A-2・A-3・B-4 |
| **Wave 5A** | `8555d19` | Lean 第 7 模組、15 鎖、顯示微瑕清零 |

> 下表 `.toml` 只列檔名（均位於 `experiments/`）；example 只列名稱（均位於 `crates/sim-search/examples/`，完整指令為
> `cargo run --release -p sim-search --features accel-accelerate --example <name>`）。所有數值均抄自 `results/*/tables.txt`。

| 實驗（Wave） | 套件模組 | `.toml`／example | results（來源表） | 核心實測（來源檔） | commit |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **A-1**（W2） | `cw2_gauge_higgs` | `w2_gauge_higgs.toml`<br>`cw2_gauge_monopole_portal` | `results/w2_gauge_monopole_portal/tables.txt`（Table 1） | v=0.8：E_total=**8.092774e-1**（london 8.098390e-1）、B_core/B0=**0.337626**、mA=**0.956291** vs 理論 **1.131371**、gauge_abs=**0**；全表 gauge_abs ≤ **2.22e-16**（Table 1） | `342df43` |
| **A-2**（W4） | `cw4_spin2_graviton` | `w4_spin2_graviton.toml`<br>`cw4_spin2_graviton` | `results/w4a_spin2_graviton/tables.txt`（Table 1A–1D） | D6 plus：c_sq=**0.985283**（eta2=−**0.049500**）；蘋果對蘋果 c_GW²=**0.934989** vs c_EM²=**0.963872**、abs_diff=**2.888e-2**；12 方向 c_sq=**0.985276±0.000012**、ptp_eta2=**0.005066**；Verlet rel_drift ≤ **1.559e-4**、v_group=**0.905921**、reversal=**3.331e-16**（Table 1A–1D） | `740248a`＋`4bb2a0f` |
| **A-3**（W4） | `cw4_quantum_bounce` | `w4_quantum_bounce.toml`<br>`cw4_quantum_bounce` | `results/w4b_quantum_bounce/tables.txt`（Table 2A–2C） | ADM E_zp：ψ=1 **355.772691** → q=2 **238.363528**；E_IR **6.667966→20.003899**；Gaussian α_c=**0.169772**（解析 **0.169791**）→**0.798855**（**0.798941**）；R_bounce=**1.646624** @t=3.0、R_rebound=**5.203542**、norm/energy=**2.220e-16**、reversal=**5.551e-17**、t_sing=**3.435**（Table 2A–2C） | `0d9a6eb` |
| **A-4**（W2） | `cw2_su2_monopole` | `w2_su2_monopole.toml`<br>`cw2_gauge_monopole_portal` | `results/w2_gauge_monopole_portal/tables.txt`（Table 2） | D6 λ=0：E/4π=**9.230273e-1**、phi_origin_norm=**8.771e-13**、B2_shell_cv=**8.977e-1**；λ=4：E/4π=**1.118393**、phi_origin_norm=**8.848e-1**（Z3 **1.228425**）；gauge_abs ≤ **1.78e-15**（Table 2） | `f6e6945`→`3d5d679` |
| **A-5**（W2） | `cw2_jackiw_rebbi` | `w2_jackiw_rebbi.toml`<br>`cw2_gauge_monopole_portal` | `results/w2_gauge_monopole_portal/tables.txt`（Table 3/3B） | rW=.10：gap_ratio=**6.859e-2**、zero_mode_r_rms=**0.660746**、singlet=**0.998267**、chirality=−**0.997**；trivial gap_ratio=**1.000**；mid-gap 1+3+3+1；Lanczos residual ≤ **9.94e-11**（Table 3/3B） | `c8c75b1` |
| **A-6**（W1） | `cw1_zeeman_wavepacket` | `w1_zeeman.toml`<br>`cw1_pool_ab_wave1` | `results/w1_zeeman_wavepacket/tables.txt`（Table 1） | D6：span/(4B)=**0.659685**、equidist_rel=**1.725e-5**（B=1e-4）；B=0 五重簡併 total_span=**1.065814104e-14**；Z3 立方劈裂 **1.091515009e-1**（B=0）（Table 1） | `2c97e33`、`5034b4a` |
| **A-7**（W2） | `cw2_gauge_higgs` | `w2_gauge_higgs.toml`<br>`cw2_gauge_monopole_portal` | `results/w2_gauge_monopole_portal/tables.txt`（Table 4A/4B） | 604×604：γ=.60 P_L/P_R=**0.858252/0.141748**、norm_drift=**2.132e-14**、string_rotation_diff=**2.40e-14**；S_full=**1.048e-11–2.284e-11**、S_L(γ=.40)=**1.002025e-2**、min_nu=**0.5**、stiff_dim=**606**（Table 4A/4B） | `342df43` |
| **A-8**（W1） | `cw1_zeeman_wavepacket` | `w1_zeeman.toml`<br>`cw1_pool_ab_wave1` | `results/w1_zeeman_wavepacket/tables.txt`（Table 3） | n_D=5：｜mean_z｜=**1.576e-1**、norm_drift=**1.110e-15**、reversal_l2=**2.334e-15**；n_D=0 自由參考 ~5e-16（Table 3） | `2c97e33`、`1664462` |
| **B-1**（W1） | `cw1_zeeman_wavepacket` | `experiments/w1_zeeman.toml`<br>`cw1_pool_ab_wave1` | `results/w1_zeeman_wavepacket/tables.txt`（Table 2） | L=2：D6_fixed_mean=**1.972052e-2**、Z3_delta_d=**2.222118e-2**、V_D6/V_Z3=**3111/3071**；L=2.5/3.0 的 γ_D6=**3.659484/4.197450**（Table 2） | `2c97e33` |
| **B-2**（W3） | `cw3_collapse_phase` | `w3_collapse_phase.toml`<br>`cw3_collapse_phase` | `results/w3b_collapse_phase/tables.txt`（Table 3A–3C） | R=18 λ=0：virial=**0.979605**、E_tot=−**7.029706e-2**、r_rms=**5.616314**；α_c(g=16/20/24/28)=**0.271240/0.153687/0.088013/0.048706**、gα_c=**4.339844/3.073730/2.112305/1.363770**；λ_c(α_PN=.20/.24/.28/.32)=**5.466309/11.140137/17.824707/25.629883**（Table 3A–3C） | `0d74446`→`923d2ca` |
| **B-3**（W3） | `cw3_self_consistent_qg` | `w3_self_consistent_qg.toml`<br>`cw3_self_consistent_qg` | `results/w3a_self_consistent_qg/tables.txt`（Table 2A/2B） | η=.15 smooth：r_rms=**2.908459**、E_tot=−**1.294523e-1**；η=.20 collapsed：r_rms=**0.075268**、E_tot=−**2.486131**、iters=**53**；residual ≤ **9.65e-12**；高斯模第一定律 rel_err=**3.158e-8–1.283e-6**；η_c∈(.15,.20)（Table 2A/2B） | `0f59815` |
| **B-4**（W4） | `cw4_adaptive_horizon` | `w4_adaptive_horizon.toml`<br>`cw4_adaptive_horizon` | `results/w4c_adaptive_horizon/tables.txt`（Table 3A/3B） | 3A nA=**26/44/64/87/120**、S_adapt=**0.916296→2.733989**、S/A_vor=**0.015255–0.017341**、S~A_eucl slope=**0.027237**/R²=**0.990768**、fixed_ratio=**0.936718**；3B r_H=**0.359550–0.599250**、r_H,phys=**1.738099–2.896831**、S=**1.172493→2.651023**、S~A_H slope=**0.023428**/R²=**0.983982**（含截距 OLS **0.857753**）（Table 3A/3B） | `1a8a63c`（`8555d19` 僅 nA 欄） |
| **B-5**（W3） | `cw3_double_wall` | `w3_double_wall.toml`<br>`cw3_double_wall` | `results/w3a_double_wall/tables.txt`（Table 1A–1C） | Lz=4.5：E0/E1=**6.598351e-1/1.050802**、Z_cav(2)=**52.87279**；γ=1e-4 split=**5.878815e-6**（rel_err **1.932e-9**）；AB 環 γ=.20：φ=0 split=**1.641224e-2**、φ=π ΔZ=−**5.981e-6**；16 組固定點 residual ≤ **7.105e-15**（Table 1A–1C） | `792dc90` |
| **B-6**（W3） | `cw3_c1_window_probe` | `w3_c1_window_probe.toml`<br>`cw3_c1_window_probe` | `results/w3b_c1_window_probe/tables.txt`（Table 4A/4B） | 4A HardStep.8：a_tau\*=**1.254128**、c2(a\*)=**0.999755429**、m_gamma=**1.927e-13**；Cos2-B.5 負 c2 標 INVALID；Gauss.8-.25-B.1 無穿越。4B δ=.50：a1_geom_ens=**0.017708**、a1_spec_ens=**0.059142**、c_em=**0.961882±2.162e-2**、max_div=**2.820e-15**；δ=.15/.30 幾何 ens=**0.052315/0.045437**；`a1_geom_single`≈6.0 為絕對標高，不可與 ens 相除（Table 4A/4B） | `1aa7ddf`→`de2cdbd`（`8555d19` 僅表註） |
| **B-7**（W1） | `cw1_zeeman_wavepacket` | `w1_zeeman.toml`<br>`cw1_pool_ab_wave1` | `results/w1_zeeman_wavepacket/tables.txt`（Table 4） | max｜Φ+−Φ−｜=**0**、｜J++J−｜=**0**；J±=∓**1.695780372**；r0 **2.490964→2.005177**（收縮）、｜r+−r−｜=**0**（Table 4） | `2c97e33`、`5034b4a` |

## v0.7 Waves 1–4：5 項實驗總表

| Wave | commit | 實驗／內容（依實驗線） |
| :--- | :--- | :--- |
| **Wave 1** | `b8b1796` | Zone A `sim-geom::regge`（4 檔）＋6 道黃金鎖（基礎不計入實驗數） |
| **Wave 2** | `1f69c8f` | QG-3A |
| **Wave 3** | `f6f2e2c` | 牆 1・牆 2 |
| **Wave 4** | `sim-v0.7.0` 封板 commit | 牆 3・牆 4／QG-3B、`ReggeGeometry.lean`、18 鎖、22 範本 |

> 下表 `.toml` 只列檔名（均位於 `experiments/`）；example 只列名稱（均位於 `crates/sim-search/examples/`，完整指令為
> `cargo run --release -p sim-search --features accel-accelerate --example <name>`）。所有數值均抄自 `results/*/tables.txt`。

| 實驗（Wave） | 套件模組 | `.toml`／example | results（來源表） | 核心實測（來源檔） | commit |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **QG-3A**（v0.7-W2） | `cw5_regge_ensemble`（`cw5_regge_hmc`／`cw5_regge_hessian`） | `w7_regge_hmc.toml`<br>`cw5_regge_ensemble` | `results/w7_2_regge_ensemble/tables.txt`（Table 1A–4） | 5-cell 規範點 `(γ=.5, λ=.2)` 為鞍點（10 特徵值 9 負、`λ_min=-41.4`）；穩定點 `(γ=1, λ=10)`：`sd_eq=.9814/1.0038/.9397/1.0190`、`jarzynski=.9977/.9921/1.0007/.9904`（β=.5/1/2/4）、`β·Var=3.10e-3/3.08e-3/2.78e-3/3.31e-3`；Table 2 `n_zero_r2=93/81/69`、`n_zero_eh=97/87/69`（D6/Z3/Poisson）、`gamma_crit=5.3883e-2/4.7439e-2/3.9487e-2`、`eh_sym_err=1.69e-14/1.22e-15/2.41e-10`；Table 4 D6 `eps_rms` 由 γ=2 之 `7.787e-2` 單調升至 γ=.05 之 `4.329e-1`（`q_reg` 未下降，照實） | `1f69c8f` |
| **牆 1**（v0.7-W3） | `cw6_double_wall_regge`、`cw6_double_wall_cavity` | `w7_double_wall_regge.toml`<br>`cw6_dynamic_double_wall` | `results/w7_3_dynamic_double_wall/tables.txt`（Table 1/2） | 5-cell `dw_phi0`：`ΔV=+3` → `p_L=0.016217, R_w*=3.485603, η=0.120678`；`ΔV=-3` → `p_L=0.988339, R_w*=3.743529, η=0.893657`；D6 腔 `dw`：`p_L_gs` 由 `ΔV=-.8` 之 `0.998658` 塌陷至 `ΔV=+.8` 之 `0.001356`；`Z_harm(ΔV=0)` 於 `φ=0/π/2/π` = `42.27756/42.43472/42.64407`（`Z_shift_pct +0.213/+0.586/+1.082`）；joint `grad_norm ≤ 8.72e-11` | `f6f2e2c` |
| **牆 2**（v0.7-W3） | `cw6_chiral_quench`、`cw6_chiral_quench_ops` | `w7_chiral_quench.toml`<br>`cw6_dynamic_double_wall` | `results/w7_3_dynamic_double_wall/tables.txt`（Table 3A/3B/4） | `θ=0` → `χ_tot=-1.05e-15`；`θ=±π/2` → `χ_tot=∓0.470549`、`P_L=0.7458/0.2542`、`norm_drift=1.8e-14`、`bulk_leakage=0.06375`、`pred_2lvl=-0.5229`；`τ_q=0.2/0.8/2/5/12` → `χ=+0.8186/+0.5164/-0.4705/-0.6012/-0.1389`；反湯川 `χ=+0.02761`、`γ0=3` `bulk_leakage=0.7377`；Table 4 倒轉淬火 `1.626e-14`、末態核心機率 `0.968382`／外殼 `0.031618`、C-2 `ΔM_KK/M_KK` 於 `ΔV=±3` 為 `-0.654360/-0.776779` | `f6f2e2c` |
| **牆 3**（v0.7-W4） | `cw7_dynamic_tower_rge` | `w7_collins_and_tower.toml`<br>`cw7_regge_collins_and_tower` | `results/w7_4_regge_collins_and_tower/tables.txt`（Table 1/2） | 靜態基線 `(ΔV=0, φ=0)` 與 `cw3_double_wall` 逐位一致：`R_wall=200.121973/79.378490 ℓ_P`（ρ=1/6.356、b=0），最大 |Δ| `1.14e-13`、固定點殘差 `fp_res ≤ 4.07e-14`；Table 1 共 160 列（mode A/B × ρ∈{1,6.356} × ΔV∈{0,±0.8} × φ_AB∈{0,π/2,π} × b_KK∈{-7.333,0,1,4}，另含 `A_5cell`／`B_5cell` ΔV∈{-3,0,+3} 對照列）；Table 2 16 列 `ω_log=13.057005`、PSI/ILL 餘裕 `+258.087/+53.560/…/−16.467`。**Landau 誠實**：`ρ=1,b=+4` 之靜態 A/B `α⁻¹(M_lat,UV)=-15.769`；mode B `ρ=1,b=+1` 於 `ΔV=-0.8, φ=0` 為 `-16.374`、`ΔV=+0.8, φ=0` 為 `-15.991`（5-cell 對照 `ΔV=+3` 更負至 `-36.334`）；`ρ=6.356` 全部 b_KK 維持 `α⁻¹>0`（主列最小 `25.441`、含 5-cell 對照最小 `16.993`）。**PSI/ILL**：`ρ=1` 全數通過；`ρ=6.356` 僅 `b=-7.333`（`R_wall=134.460 > 80.9`）通過，`b=0/+1/+4` 之 `R_wall=79.378/75.015/64.433` 為 false。 | `sim-v0.7.0` 封板 commit |
| **牆 4／QG-3B**（v0.7-W4） | `cw7_regge_collins_oneloop` | `w7_collins_and_tower.toml`<br>`cw7_regge_collins_and_tower` | `results/w7_4_regge_collins_and_tower/tables.txt`（Table 3/4） | BFS 嵌入誤差 `2.908784e-14`；`||S^(1)d_0||∞=3.288975e-15`、`||ΔS^(1)d_0||∞=3.227196e-19`（離散 de Rham 精確鎖）；static 平直 `D6` `c_sc=0.877130`、`c_EM=0.899311`（EM aniso `0.010565`、`delta_c2_collins=+2.218072e-2`），`Z^3` `c_sc=0.940836`/`c_EM=0.933862`（EM aniso `0.067354`），`Poisson` `c_sc=1.179752`/`c_EM=1.017232`（EM aniso `0.099460`）；動態 `γ=2/.5/.15` 之 `aniso_ratio_vs_static`：D6 `15.079/12.421/22.158`、Z3 `2.621/2.918/3.136`、Poisson `1.089/0.957/0.924`（照實呈現，D6 動態各向異性顯著放大）；Table 4 `g_loop∈{0,0.2,0.4,0.6}` 之 loop shift 為 `0/1.13e-5/4.54e-5/1.02e-4`（scalar）與 `0/1.38e-5/5.53e-5/1.24e-4`（EM），`g=0.4` vs `0.2` 二次方比精確 `4.000000`。 | `sim-v0.7.0` 封板 commit |

> v0.7 的 5 項實驗由 4 份新範本覆蓋：QG-3A → `w7_regge_hmc.toml`；牆 1 → `w7_double_wall_regge.toml`；牆 2 → `w7_chiral_quench.toml`；牆 3 與牆 4 共用 `w7_collins_and_tower.toml`（example 同為 `cw7_regge_collins_and_tower` 並輸出同一份 `results/w7_4_regge_collins_and_tower/tables.txt`）。

## v0.8 Waves 1–3：3 項實驗總表

| Wave | commit | 實驗／內容 |
| :--- | :--- | :--- |
| **Wave 1** | `e4b5e50`＋`8a01075` | 兩圈 `SM + σ + N_R` RGE 引擎＋2026-12 LHC IR 裁判 |
| **Wave 2** | `9581640` | 精確 s-波么正性＋4D Sobol＋1-loop EWPO＋四軌存活走廊 |
| **Wave 3** | `sim-v0.8.0` 封板 commit | LHC 直接共振 hh/ZZ＋T=0 全局真空＋LZ、D6 雙場 FOPT 0D→1D→3D、`HiggsSinglet.lean`（9 模組／37 錨點）、21 鎖、25 範本 |

> 下表 `.toml` 只列檔名（均位於 `experiments/`）；example 只列名稱（均位於 `crates/sim-search/examples/`，完整指令為
> `cargo run --release -p sim-search --features accel-accelerate --example <name>`）。所有數值均抄自 `results/*/tables.txt`。

| 實驗（Wave） | 套件模組 | `.toml`／example | results（來源表） | 核心實測（來源檔） | commit |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **v0.8-W1 兩圈 RGE＋LHC IR 裁判**（v0.8-W1） | `cw8_higgs_inputs`、`cw8_singlet_beta`、`cw8_singlet_rge` | `w8_singlet_rge.toml`<br>`cw8_singlet_rge` | `results/w8_1_singlet_rge/tables.txt`（Table 1–4） | 純 SM 兩圈基準：`lam_mt=0.125988`、`yt_mt=0.932859`、`mu_inst=2.684523e10 GeV`、`lam_min=-0.011567`、`lam_Island1/2=-0.011542/-0.011502`、規範非統一 `alpha_1^-1/2^-1/3^-1=37.8116/45.6661/44.9883`（Table 1）；Buttazzo 參考 `(173.34, 0.1184)`：`lam_mt=0.125958`、`mu_inst=4.498203e9`、`lam_min=-0.015573`；O(5) 兩圈精確歸約殘差 ≤ `4.441e-16`（Table 2a），RK4 步長收斂 `|Δlam|≤4.219e-15`（Table 2b）；Table 3 獵區 A：250 GeV `sin_theta=+0.120` 之 `stable_all=false`、500 GeV `+0.120` 之 `lam_h_UV1=0.041021`（`uv_hit=false`）、95 GeV 全部 `stable_all=false`；Z2 暗物質 500 GeV `lam_hs=0.2` 之 `lam_h_UV1=0.110099`、`lam_s_UV1=4.486951`；Table 4 重單態 `1.000e10 GeV`、`y_nu=0`：`lam_h_UV1/UV2=0.509336/0.533494`、`uv_hit=true`，`1.000e11 GeV` 為 `stable_all=false` | `e4b5e50`＋`8a01075` |
| **v0.8-W2 精確么正性＋Sobol＋EWPO＋走廊**（v0.8-W2） | `cw8_ewpo_sobol`、`cw8_sm_bsm_scan` | `w8_sm_bsm_scan.toml`<br>`cw8_sm_bsm_scan` | `results/w8_2_sm_bsm_scan/tables.txt`（Table 1A–4B） | Table 1A 破缺支精確走廊：`m_sigma=500, lam_s=0.18, sign=+1` 雙島交集 `[0.217693, 0.224642]`、`m_sigma=1000` 為 `[0.109000, 0.112512]`；Table 1B 3D Sobol 漏斗（`N=4096`／`2N=8192`）：`ir_pass=79.9316%`／`79.9072%`、`+stable_all=39.2578%`／`39.4897%`、`+pert=36.4990%`、`+unitarity=23.6816%`、`+dual_uv_hit(all-green)=0.4883%`／`0.5249%`（20／43 點）；Table 2A 95 GeV：Z2-破缺混合 `0` 個 stable／legal／all-green（EXCLUDED），Z2-守恆未混合 `2048` 掃描中 `stable_all=1762`、`legal=493`、`all_green=3`、最大合法 `lam_h_UV1/UV2=0.52710/0.65116`、走廊 `lam_hs∈[0.295315,0.296540]`（SURVIVES）；Table 2B Z2 暗物質走廊：`lam_s=0.05` 時 `lam_hs=0.295928`、`lam_h_UV1/UV2=+0.46595/+0.57290`；Table 3 重單態走廊：`M_sigma=1e8`、`y_nu=0` 之 `lam_hs∈[0.179088,0.186610]`、`lam_h_UV1/UV2=+0.51045/+0.53525`；Table 4 W3 FOPT Top-10 全綠基準點（例 #1：500 GeV、`sin_theta=+0.220`、`v_sigma=814.2099`、`kappa_lam=0.925066`、`chi2_tot=7.991212`） | `9581640` |
| **v0.8-W3 直接 LHC hh/ZZ＋D6 雙場 FOPT**（v0.8-W3） | `cw8_fopt_potential`、`cw8_d6_fopt`（＋Step 0 於 `cw8_ewpo_sobol`、`cw8_sm_bsm_scan`） | `w8_d6_fopt.toml`<br>`cw8_d6_fopt` | `results/w8_3_d6_fopt/tables.txt`（Table 1–4） | Table 1 直接 LHC：500 GeV `sin_theta=0.22` → `sigma_hh=55.95 fb > 25 fb`（`direct_lhc_pass=false`）、1000 GeV → `sigma_hh=0.4035/0.3999 fb < 7 fb`（pass）；T=0 全局真空：95/65/114 GeV Z2 `false`、115/116–130 `true`；LZ：全部 `lz_pass=false`（120 GeV `sigma_SI=2.12e-43 cm^2` vs LZ `1.34e-47`；經 2026-12-15 勘誤）；Table 2 0D：破缺 750/1000 GeV `NO_STRONG_FOPT`；黃金窗 118 GeV `T_c=88.683, v_c=201.273, v_c/T_c=2.2696`（1L-Daisy `3.7288`）、120 GeV `1.6112/2.3398`、122 GeV `1.1247/1.8398`、125 GeV `0.3580/1.4740`（weak）、116/130 無兩步退化；Table 3 1D：125 GeV 成核根 `T_n=136.8893 GeV, v_n/T_n=0.5414, S3(Tn)/Tn=140.0000, Derrick=1.00022, alpha_b=-0.35, alpha_GW=0.002460, beta/H_n=9935.45`（強點 116–122 `min S3/T>140`，如 122 GeV `S3/T=722.8` at T=80）；Table 4 3D DEC（122 GeV, T_ref=40 GeV）：`D6 V=1727, S3_DEC/T=405.94, rel_to_1d=-0.6272, grad_res=9.88e-8, wall_aniso_cv=2.5e-16` vs `Z3 V=1791, 599.64, -0.4493, 9.60e-8, 8.167e-3`（D6 二十面體對稱性使 12 方向各向異性歸零） | `sim-v0.8.0` 封板 commit |

> v0.8 的 3 項實驗由 3 份新範本一對一覆蓋：W1 → `w8_singlet_rge.toml`；W2 → `w8_sm_bsm_scan.toml`；W3 → `w8_d6_fopt.toml`（`w8_sm_bsm_scan.toml` 的 Playground 表亦鏡射 W2 Table 4 之 W3 FOPT 基準點）。

## v0.9 單一波次：2 項實驗總表

| Wave | commit | 實驗／內容 |
| :--- | :--- | :--- |
| **W1＋W2** | `sim-v0.9.0` 封板 commit | 高維重力影子（Radion）跡反常光譜刀對撞 2026 LHC；幾何頻率與聲學宇宙譜（譜維度流動＋3D `D_6` 雙牆高斯濾波器）；`RadionConformal.lean`（10 模組／41 錨點）、23 鎖、27 範本 |

> 下表 `.toml` 只列檔名（均位於 `experiments/`）；example 只列名稱（均位於 `crates/sim-search/examples/`，完整指令為
> `cargo run --release -p sim-search --features accel-accelerate --example <name>`）。所有數值均抄自 `results/*/tables.txt`。

| 實驗（Wave） | 套件模組 | `.toml`／example | results（來源表） | 核心實測（來源檔） | commit |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **v0.9-W1 高維重力影子（Radion）跡反常光譜刀**（v0.9-W1） | `cw9_radion_spectrum` | `w9_radion_spectrum.toml`<br>`cw9_radion_and_acoustic` | `results/w9_1_radion_and_acoustic/tables.txt`（Tables 1a/1b、2a/2b） | `Table 1（1000 GeV, 5 TeV）：Conformal Radion (xi=1/6) `kappa_g^h=1.000392`、`chi2_H125=0.1510`；重態 `kappa_g^phi=0.601855`、`sigma(gg->phi)=57.96 fb`、`BR(jj)=0.969290`、`BR(ZZ)=7.979e-3`、`BR(hh)=6.315e-3`、`all_green=true`；Minimal Radion (xi=0) `BR(jj)=0.008178`、`BR(ZZ)=0.259526`、`BR(hh)=0.205376`、`all_green=false`；Table 2a `Lambda_phi^min[TeV]`：xi=1/6 於 250/500/750/1000/1500/2000/3000 GeV → `6.407/5.551/2.179/1.146/1.515/2.100/2.672`（主導 ZZ→hh→γγγ）；xi=0 → `8.249/11.432/7.923/6.603/10.020/12.018/17.615`；低能極限 `c_gg/gamma=23/3`、`c_gammagamma/gamma=80/9`；SM 125 GeV 寬度自檢 `Gamma_LO(h->gg)~0.195 MeV`、`Gamma(h->gammagamma)~9.2 keV`（v0.9.1）` | `sim-v0.9.0` 封板 commit |
| **v0.9-W2 幾何頻率與聲學宇宙譜**（v0.9-W2） | `cw9_acoustic_universe` | `w9_acoustic_universe.toml`<br>`cw9_radion_and_acoustic` | `results/w9_1_radion_and_acoustic/tables.txt`（Tables 3/3b、4A/4A(ii)/4B） | `Table 3：`d_s(1e15)=4.000000`、`d_s(1e18)=6.321107`（島1）/`6.050837`（島2）、峰值 `6.355/6.051`、`d_s(1e20)=0.0139`；Table 4 Part A：`Delta y_f/sigma_w` 由 t `0.000000` 至 e `5.029990`（9 費米子）＋ν 有效列 `7.590757`（0.05 eV 狄拉克湯川 `2.87e-13`）；Part B：`same_wall` r0=0→3.5 壓制 `1.843e3`、`cross_wall` γ=0.5/1e-2/1e-4 overlap `8.868e-4/3.303e-7/3.303e-11`、`R_wall_pure` overlap `0`` | `sim-v0.9.0` 封板 commit |

> v0.9 的 2 項實驗由 2 份新範本一對一覆蓋：W1 → `w9_radion_spectrum.toml`；W2 → `w9_acoustic_universe.toml`（兩份範本的 Playground 表分由 `cw9_radion_spectrum::radion_playground_rows()` 與 `cw9_acoustic_universe::acoustic_playground_rows()` 薄接線提供）。
> **Tier A／B／C 科學邊界**：Tier A＝已實測與 Lean 4 錨點鎖定之離散幾何／代數恆等式；Tier B＝2026 LHC 與 2027 Roman／JUNO 可檢驗或否證之模型預言（非既成觀測）；Tier C＝翹曲能標鴻溝（離散調節器能標與電弱／蒲朗克能標之層級落差）未解，不得宣稱終極統一理論。

## v0.9.2 單一波次：2 項實驗總表

| Wave | commit | 實驗／內容 |
| :--- | :--- | :--- |
| **v0.9.2** | `sim-v0.9.2` 封板 commit | 對稱約化 Midi-Superspace 4D 洛倫茲量子重力雙線：`QG-4A` Mixmaster WDW 耦合和弦＋`QG-4B` Picard–Lefschetz 複數頂針；`LorentzianChord.lean`（11 模組／45 錨點）、25 鎖、29 範本 |

> 下表 `.toml` 只列檔名（均位於 `experiments/`）；example 只列名稱（均位於 `crates/sim-search/examples/`，完整指令為
> `cargo run --release -p sim-search --features accel-accelerate --example <name>`）。所有數值均抄自 `results/*/tables.txt`；v0.9.2 數值已於封板時填入。

| 實驗（Wave） | 套件模組 | `.toml`／example | results（來源表） | 核心實測（來源檔） | commit |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **v0.9.2-QG-4A 對稱約化 Midi-Superspace 4D 洛倫茲 Mixmaster WDW 耦合和弦**（v0.9.2） | `cw10_lorentzian_wdw_chord` | `w10_lorentzian_wdw_chord.toml`<br>`cw10_lorentzian_4d_qg` | `results/w10_1_lorentzian_4d_qg/tables.txt`（Table 1/2） | `Table 1：2D (beta_+, beta_x) Mixmaster 剪力和弦基底 M=1,2,4,8 譜收斂＋辛 DeWitt 守恆流鎖；Table 2：Page–Wootters D2 物質時鐘 χ 4D 量子反彈（a_bounce）、混合 Q3 短距真空反作用與五能標「撥弦」對照表（EW/TeV/PS-3/Infl/M_KK）；核心實測：Table 1 `E0=13.655673`、`E1=27.006838`、`E2=27.348457`、`E2−E1=0.341620`（1.265%，D3 雙重簡併之方格格點偽影，O(h²) 朝 0 收斂，照實報告）、M=8 `lambda_min(Hβ)=8.829927`、`probe_rel=4.631e-2`、`spectrum_res≤5.208e-12`；辛 DeWitt `Q_DW mean=1.000000`、`max_drift=1.155e-14`；Table 2：`a_bounce=0.24003058`、`min_alpha=-1.426989`、`Hβ_post_max=73.690349`、`norm_drift=2.220e-15`、`time_rev=2.137e-15`、`phi_chord=217.564712`、`dln a/dlnΛ=0.195986`；Q3 on：`a_bounce=0.23949701`（Δ−5.336e-4）、`ΔPhi=+0.0790179`；五能標：僅 M_KK 可辨（`(E/M_Pl)^4=3.836e-5`、`a_bounce=0.24006669`、`ΔPhi=-8.674e-3`），EW/TeV/PS-3/R² 之 `(E/M_Pl)^4` 低於 f64 解析度（`1.045e-64/2.843e-62/4.316e-30/2.303e-20`，線性響應誠實報告）` | `sim-v0.9.2` 封板 commit |
| **v0.9.2-QG-4B 真・洛倫茲 Picard–Lefschetz 複數頂針路徑積分**（v0.9.2） | `cw10_lefschetz_thimble` | `w10_lefschetz_thimble.toml`<br>`cw10_lorentzian_4d_qg` | `results/w10_1_lorentzian_4d_qg/tables.txt`（Table 3/4） | `Table 3：Halliwell 精確 4D 洛倫茲作用量之 Picard–Lefschetz 複數頂針積分（零 Wick 旋轉）、頂針相位無震盪殘差與對路徑 I 4D WDW 微分方程全階交叉驗證 res_WDW < 1e-7；Table 4：FLT 微擾穩定性 w_damp(q0, l) 隨 D6 核心面積 q0 跨喉部 q_neck=3.0 之相變診斷表（深穿隧區 w_damp < 0 照實報告，q0 > 3.0 後歸零）；核心實測：Table 3：8 列皆 `region=tunneling`、單鞍點、`monotone_decay=true`；`max res_WDW=1.716e-9 < 1e-7`、相位殘差 `4.44e-15..8.88e-15 < 1e-11`；例 q0=0,q1=6：`G_L=2.399e-3+7.280e-4 i`（`|G_L|=2.507e-3`）；Table 4：`q0<3` 全 `w_damp<0`（如 q0=0.05, ℓ=6 → `-19.30`；q0=2.95, ℓ=0 → `-0.3746`），`q0=3.50` 三 ℓ 皆 `0.0`，`tunneling` 欄照實` | `sim-v0.9.2` 封板 commit |

> v0.9.2 的 2 項實驗由 2 份新範本一對一覆蓋：QG-4A → `w10_lorentzian_wdw_chord.toml`；QG-4B → `w10_lefschetz_thimble.toml`（兩份範本的 Playground 表分由 `cw10_lorentzian_wdw_chord::playground_rows()` 與 `cw10_lefschetz_thimble::playground_rows()` 薄接線提供）。
> **v0.9.2 誠實科學邊界**：`QG-4A`／`QG-4B` 屬**對稱約化 Midi-Superspace（4D Bianchi IX／I_h 約化）** 層級之 4D 洛倫茲量子重力雙線實測與交叉驗證，**不宣稱**解決無限制 4D 洛倫茲路徑積分符號問題、4D Pachner 拓撲翻轉或非均勻 Dirac 約束代數反常（保留為 `v1.0+` 開放題目）；FLT 穿隧區微擾不穩定性（`w_damp < 0`）照實報告，絕不偽作假綠。

## 3D 輸出（`results/vtu/` 實存）

以下為 repo 內 `results/vtu/` 實際存在的 `.vtu`／`.pvd`（2026-12-15 以 `ls` 對帳；共 17 個 `.vtu`＋1 個 `.pvd`）：

| 群組 | 檔案 | 來源 |
| :--- | :--- | :--- |
| 核心 6 線 | `results/vtu/c2.vtu`、`results/vtu/c3.vtu`、`results/vtu/g2.vtu`、`results/vtu/g3.vtu`、`results/vtu/m1.vtu` | C-2／C-3／G-2／G-3／M-1 |
| v0.5 | `results/vtu/h1a_star.vtu`、`results/vtu/h1b_higgs_core.vtu`、`results/vtu/s1_lightcone_t32.vtu`、`results/vtu/qg2a_bmv_setup.vtu` | H-1A／H-1B／S-1／QG-1・QG-2A |
| v0.6 A-2 | `results/vtu/qg2b_gw_wavepacket.vtu` | `cw4_spin2_graviton`（Verlet GW 波包） |
| v0.6 A-4 | `results/vtu/m2_hedgehog.vtu` | `cw2_su2_monopole` |
| v0.6 A-8 | `results/vtu/m1_scatter.pvd`（時間序列索引）＋ `results/vtu/m1_scatter_f00.vtu`、`results/vtu/m1_scatter_f01.vtu`、`results/vtu/m1_scatter_f02.vtu`、`results/vtu/m1_scatter_f03.vtu`、`results/vtu/m1_scatter_f04.vtu` | `cw1_zeeman_wavepacket`（A-8 散射波包） |
| v0.8 W3 | `results/vtu/w8_fopt_bubble_d6.vtu`（`h_field`, `s_field`, `wall_energy_density`） | `cw8_d6_fopt`（$D_6$ 3D 電弱氣泡壁） |

## 判讀與 caveat（照實登記）

1. **C-1/C-1W**：完整 pipeline 全規格時間記錄在 `docs/sim/evidence/SPRINT3_HANDOFF_2026-12-09.md`（2V 引擎約 180 s 級）；本表不重抄時間，只鎖 summary 檔數字。寬窗（Cos2/Cos4/Gaussian）皆未通過 DSI <0.5% 門檻。
2. **C-2**：`b0=-10` 對照列已修正為與 RGE 一致的 **2,218,635**（原顯示層筆誤 `1.108e6`）。LP-free 窗口結論為「R≥80.9 無存活窗口；最佳線性 b=1 R_max=78.50」。
3. **C-3/C-3b**：`min_P2` 0.38–0.65、`min_P3` 0.18–0.41，投影純度中等；Z3 f 態有邊界/混合污染。log 表 3 已同步 `59782ef` 的滿編 `n_ph=16` 數據（V=3059、mean±std=1.972e-2±3.434e-3）。
4. **G-3**：平滑體制受有限箱限制（g=18–20 的連續體 r_rms≈4.8，箱子 7.5–9.0 僅 1.6–1.9 倍），virial 0.54–0.73；R 7.5→9.0 時 Etot/λ² −0.060→−0.095、r_rms·λ 2.84→3.35，方向收斂但未達 −0.1085/3.83。D6 塌縮在 g=40 才出現（g=22–30 仍平滑），量到的臨界在 30–40，與解析估計 23.2 不同。單元鎖 1 的 virial 界因此放寬至 0.45 並在程式碼註明。
5. **G-2**：`d_split` 只比較 d 多重態能量寬度；Z3 的 O_h 假劈裂在所有 ε 下 >0.05，是立方格點永久效應，非潮汐響應。
6. **A-2**：同網格樹階 1-form Maxwell 與 5V 自旋-2 為蘋果對蘋果對照；`c_EM²` 與 C-1 的單圈歐氏卡尺屬不同迴圈層級，本表不作跨層級等式宣稱。
7. **A-3**：固定座標 ADM 裸零點能按 ψ_c⁻² 反號助推塌縮；反彈模型是 1D 集體座標（Minisuperspace）WDW，非 full superspace 非微擾解。
8. **B-4**：Table 3B MOTS 面積律採過原點比例回歸（`S = k·A`，零面積零熵），`R²=0.983982 / 0.988941`；含截距 OLS 的 `R²=0.857753 / 0.931844` 僅列為診斷，不作為面積律主結論。
9. **B-6**：Table 4B 的 `a1_geom_single`（5.92–6.07）與 δ=0 的 `a1_geom_ens`（6.072142）是 s=1 絕對幾何標高 `Q_geom≈6.0`；δ=.15/.30/.50 的 `a1_geom_ens`（0.052315/0.045437/0.017708）才是 16 seeds × 8 Pisot 尺度的無量綱 `ptp/mean`。與 C-1 正典 HardStep 幾何 `ptp/mean=6.110505e-2`（`results/fs_scan/c1w_fs_050_r750/stage1_summary.txt`）相比為 6.11%→5.23%→4.54%→1.77%（約 3.4×）；譜 DSI 由 `a1_spec_ens` 0.143571→0.112764/0.106346/0.059142（14.36%→11.28%/10.63%/5.91%，約 2.4×）。**不可**把 6.07 與 0.0177 相除。
10. **A-7**：單點門戶（B³ ∨ B³）只給出內部磁荷選擇定則與么正/偏跡熵增實證，不宣稱解開黑洞 Page 曲線或暗能量問題。
11. **QG-3A**：表 1A 的規格點 `(γ=0.5, λ_V=0.2)` 之 5-cell 駐點為**鞍點**（FD Hessian 10 特徵值 9 負、`λ_min=-41.4`），HMC 生產期接受率僅 0.010、撞牆拒斥 587；可良定義取樣的穩定點為 `(γ=1, λ_V=10)`，Table 1A 以實測穩定點為主並保留鞍點列為證據。Table 2 的 `n_zero_eh >= n_zero_r2`（D6 97 vs 93、Z3 87 vs 81、Poisson 69=69）源於邊界網格之 `H^(EH)` 另含僅 deep 列不約束的零模，規格所述相等不成立；Poisson sliver `q_reg=0.021` 放大捨入使 `eh_sym_err=2.41e-10`（其餘 1.7e-14／1.2e-15）。
12. **牆 1／牆 2**：3D D6 雙牆腔採核准偏離 `r_int=2.9`（原規格 3.5 實測 `V_w=193`，改後 `V_w=133, 2n=266`）；16V 手性淬火用 `relaxed_d6_monopole(1.0)`（`R_INT=4.5` → `V=303, 8V=2424, 16V=4848`；原規格 `R_int=3.5 / V≈135` 不可得）；`post_quench_drift` 實測 `7.10e-2` 非 `<1e-3`（真實 16V 動力學有 6.4% 體連續譜洩漏），規格改為 `<1e-1` 並另立零模投影手性 `<5e-4` 鎖；`τ_q` 排序與規格預期相反（`|χ(0.2)|=0.8186 > |χ(2.0)|=0.4705`），鎖改為「5 個 τ_q 全與有符號二能階預言同號且 `max|χ-pred|<0.16`」。
13. **牆 3／牆 4（v0.7-W4）**：照實輸出動態與靜態比值、不預設抑制門檻；所有未達規格預期之量與偏離記錄於 `CHANGELOG.md` 與 `results/w7_4_regge_collins_and_tower/tables.txt`。
14. **v0.9-W1／W2**：Tier A＝已實測與 Lean 4 錨點鎖定之離散幾何／代數恆等式；Tier B＝2026 LHC 與 2027 Roman／JUNO 可檢驗或否證之模型預言（非既成觀測）；Tier C＝翹曲能標鴻溝（離散調節器能標與電弱／蒲朗克能標之層級落差）未解，不得宣稱終極統一理論；v0.9 數值已於封板時自 `results/w9_1_radion_and_acoustic/tables.txt` 填入，任何未達規格預期之量照實登記。
15. **v0.8-W1／W2／W3**：W1 純 SM 兩圈 RGE 照實呈現 `lam_h` 於電弱以上轉負（`mu_inst≈2.7e10 GeV`），非數值假象；W2 的 95 GeV Z2-守恆未混合解在 Sobol 與精確走廊中存活（`all_green=3`、`lam_hs∈[0.295315,0.296540]`），W3 再以 T=0 全局電弱真空與直接 LHC `hh/ZZ` 裁判複核（結果以 `results/w8_3_d6_fopt/tables.txt` 為準）；W3 只交付強一級電弱相變存在性、`v_c/T_c`、1D `O(3)` 成核 `S_3(T_n)/T_n=140`、LISA 診斷與 3D `D_6` vs `Z^3` 氣泡壁球對稱度，**不承諾完整重子數 `eta_B`**（壁速與量子傳輸方程留待 `v0.9+`）。
16. **v0.9.2-QG-4A／QG-4B**：`QG-4A`（正則 WDW 耦合和弦）與 `QG-4B`（Picard–Lefschetz 複數頂針）皆於**對稱約化 Midi-Superspace（4D Bianchi IX／I_h 約化）** 層級實作與交叉驗證，屬 Tier A 對稱約化結果，不宣稱已解決無限制全自由度 4D 洛倫茲路徑積分符號問題、4D Pachner 拓撲翻轉或非均勻 Dirac 約束代數反常；FLT（2017）微擾不穩定性於深穿隧創生區（`q0 < 3k/Lambda`）即使有有限 D6 核心 `q0 > 0` 仍照實呈現 `w_damp < 0`，唯有跨過古典喉部 `q0 >= 3.0` 進入純實數洛倫茲反彈區才歸零（`w_damp = 0`），絕不偽造穩定綠燈；另：FLT 微擾 ODE 之背景軌跡採用線性代理 `q_c(t)=q0+(q1−q0)t`（`Λ→0`／Milne 精確），完整 de Sitter 鞍點背景為二次式 `q_cl(t)=(ΛN_s²/3)t²+(Δq−ΛN_s²/3)t+q0`；對判決零影響，已於 module doc 與 CHANGELOG 註明（升級列為 v1.0 可選項）。

## 統一 CLI

```bash
sim-cli list [--dir experiments] [--all]
sim-cli doctor
sim-cli run --spec experiments/w1_zeeman.toml --out-dir /tmp/w1
sim-cli run --spec experiments/w4_spin2_graviton.toml --out-dir /tmp/w4 --export-vtu
sim-cli run --spec experiments/w7_collins_and_tower.toml --out-dir /tmp/w7
sim-cli run --spec experiments/w8_d6_fopt.toml --out-dir /tmp/w8
sim-cli run --spec experiments/w9_radion_spectrum.toml --out-dir /tmp/w9a
sim-cli run --spec experiments/w9_acoustic_universe.toml --out-dir /tmp/w9b
sim-cli run --spec experiments/w10_lorentzian_wdw_chord.toml --out-dir /tmp/w10a
sim-cli run --spec experiments/w10_lefschetz_thimble.toml --out-dir /tmp/w10b
python3 scripts/viz_vtu.py results/vtu/w8_fopt_bubble_d6.vtu --field wall_energy_density --out /tmp/w8.png
sim-cli inspect results/c1_wide_window_v1/stage1_geom.e8bin
sim-cli export --input results/c1_wide_window_v1/stage1_geom.e8bin --format csv --out /tmp/records.csv
```

## 重現與門禁

```bash
export CARGO_HOME=/tmp/e8sim-cargo-home VECLIB_MAXIMUM_THREADS=1
cargo test --release -p sim-search --features accel-accelerate cg3_self_gravity c2_harmonic_rge c3_dwave cm1_monopole cg_metric_probe
cargo test --release -p sim-search --features accel-accelerate --test numerical_audit_locks   # 25/25
cargo clippy --workspace --all-targets --features sim-search/accel-accelerate -- -D warnings
bash scripts/check_lean_anchors.sh                         # 11 modules / 45 anchors
cargo run --release -p sim-cli -- list                     # 29 templates
python3 scripts/viz_vtu.py results/vtu/m2_hedgehog.vtu   # stats-only quick check
bash scripts/check_zone_a_zero_dep.sh --full               # 6/6 PASS
```

> 版本：`sim-v0.9.2`（Cargo 工作區 `0.9.2`，6 個 `sim-*` crate 同步）；Playground 共 **29 份**範本（7 核心＋11 v0.6＋4 v0.7＋3 v0.8＋2 v0.9＋2 v0.9.2）、**22 個** SuiteSpec kind（`V06_SUITES` 白名單）；v0.8 三項、v0.9 兩項與 v0.9.2 兩項各由新範本一對一覆蓋（W1/W2/W3 → `w8_singlet_rge`／`w8_sm_bsm_scan`／`w8_d6_fopt`；v0.9-W1/W2 → `w9_radion_spectrum`／`w9_acoustic_universe`；v0.9.2-QG-4A/QG-4B → `w10_lorentzian_wdw_chord`／`w10_lefschetz_thimble`）。
> 註（範本→實驗列對應）：每份 Playground 範本（檔名 stem＝`kind`）由封板總表之一列對應，v0.9.2 的 `w10_lorentzian_wdw_chord` 對應 `QG-4A` 列、`w10_lefschetz_thimble` 對應 `QG-4B` 列；v0.6／v0.7／v0.8／v0.9／v0.9.2 的 `results/*/tables.txt` 是唯一真值來源；`results/fs_scan/.../stage1_summary.txt` 僅用於 B-6 caveat 的 C-1 基線對照。本目錄只鏡射，不重算。
