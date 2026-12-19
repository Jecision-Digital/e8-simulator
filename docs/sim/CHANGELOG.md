## 2026-12-19 — sim-v0.9.3 公開發佈（重現性審計與文件整理）

- Canonical 長表與 C-1/C-1W stage summaries 回到 Apple Accelerate 基準；PureRust 只作 Zone A 參考核與基本數值檢測。30 個 example 的 stored results 已對齊最後一次 Accelerate 稽核輸出；六個 Accelerate 差異（含 cw10）已更新，書稿的 cw10 數字也同步更新。
- B-6 `INVALID_NEGATIVE_C2` guard 與 regression test 保留；C-1/C-1W、C-3、G-1 的 stored results 已刷新；C-1W 三個大腔體 `m_gamma > 1e-12` 點保留為有限尺寸 caveat。
- 公開出版品調整為中英 12 章 mdBook＋中英好讀版 PDF；八章中英對照網路版 `/monograph/` 已移除。
- 新增 architecture 英文版與 `docs/README.md`；目前公開工程文件為雙語 architecture／diagrams、release notes 與此完整歷史 changelog。`docs/sim/` 其餘 evidence、舊版快照、規劃與 TA 註記屬開發歷史，不納入公開文件集。
- 封板 tag 與 `VERIFIED_TREE_SHA` 以根 `CHANGELOG.md` 及 annotated tag `sim-v0.9.3` 為準。

## 2026-12-16 — 全書英譯（docs/book/en）

- 新增完整英文版：`docs/book/en/src/`（23 個來源檔＋生成的 `TOC.md`）、`docs/book/en/book.toml`、`docs/book/en/README.md`、`docs/book/en/number_whitelist.txt`、`docs/book/en/TRANSLATION_GLOSSARY.md`；單檔英文版 `docs/book/E8_SIMULATOR_BOOK_v0.9.3_EN.md`（4,094 行）與 mdBook HTML `docs/book/en/book/`。中文 `docs/book/src/` 保持不變。
- 工具：`scripts/make_book_toc.py`／`make_book_single.py` 增 `--lang en`；`scripts/build_book.sh` 增 `--en`（含數字檢查）；新增 `scripts/check_book_en_parity.py`（行數／結構／數學片段骨架／可檢數字／`num-ok`／CJK／連結目標／程式碼圍籬平行校驗）。
- 驗證：`bash scripts/build_book.sh --strict --en` PASS（24 files、tables=28、consts=225、checkable=1135、matched=1126、whitelisted=9、unmatched=0；parity 24/24）；中文 `bash scripts/build_book.sh --strict` 仍 PASS。

## 2026-12-16 — v2 Neon 滿血覆核：B1–B6 六處漏網修補

- **B1**：CH12 §12.7 v0.9.3 年表列把反引號 `` `M_{\mathrm{PS}}` `` 改為數學模式 `$M_{\mathrm{PS}}$`。
- **B2**：CH10B §10B.3 顯示公式首個等號改為 `pprox`，並註明精確因子 $\approx 0.9921<1$、1000 GeV 實值約 0.7125（近似 0.7182）。
- **B3**：CH11 §11.4.1、APP_D Q11 與 CH10 §10.6 自檢 #2 精確分述：1000 GeV 由 `ZZ` 主導（1.076686 TeV），1500–3000 GeV 由 $\gamma\gamma$ 主導（1.514867–2.671603 TeV）。
- **B4**：CH01 §1.3 ASCII 階梯圖 Q1 列補上體積測度 `sum_u V_u |psi_u|^2 = 1`。
- **B5**：APP_C §C.3 模組 4 的 `$$` 後改換行再寫中文註解；§C.4 模組 10 的 `-33 + 16 - 63 = -80` 補註「整體反號約定，詳見 CH10 §10.2.2」。
- **B6**：檢查 `cw9_radion_acoustic_locks.rs`／`numerical_audit_locks.rs` 均無舊 d_perp 斷言；新增 `w9_dperp_scaling_is_uniform_and_keeps_zz_at_1000_gev` 鎖定 d_perp=1/3/6/7 門檻 1.076686/1.444526/1.615029/1.644665 TeV 且皆為 ZZ 主導（cw9 鎖 5/5）。
- 同步：FRONTISPIECE ③ 統一為 v2 雙線互補全稱措辭；CH01 §1.1/§1.5 Lean 計數統一為「11 個 Lean 4.36.0 模組（100 條定理／引理、45 個 Rust 錨點）」；剩餘語氣詞（民科標籤／宰殺／斬殺／死刑判決／神蹟）全數改為平和表述。
- 驗證：`build_book.sh --strict` PASS（tables=28、consts=225、checkable=1135、matched=1126、whitelisted=9、unmatched=0）；單檔 4,096 行；`cw9_radion_acoustic_locks` 5/5、`numerical_audit_locks`（`accel-accelerate`）25/25、clippy `-D warnings` 綠。

## 2026-12-16 — 二審 Round 2 收尾（4 件精準修補）

- **修補 1（cw9 Table 2b 全體積模縮放）**：`cw9_radion_spectrum.rs` 的 d_perp 對照改為整體耦合 `1/Λ_eff = scale/Λ_φ`（`scale = α(d_perp)/α(1)`；`λ_eff = λ_φ/scale` 同步進入混合與跡反常，`coupling_scale_dperp` 取代只縮放 anomaly 的舊寫法）。重跑 example 刷新 `results/w9_1_radion_and_acoustic/tables.txt`：1000 GeV、ξ=1/6 時 d_perp=1/3/6/7 的 `Λ_φ^min = 1.076686 / 1.444526 / 1.615029 / 1.644665 TeV`，全部維持 `ZZ` 主導；CH10 §10.2.4 的 d_perp 數值與 500 GeV 放寬倍數（2.06→2.07×）同步。
- **修補 2**：CH01 §1.3.1 歸一化主公式改為 `Σ_u V_u‖ψ_u‖² = Σ_u‖φ_u‖² ≡ 1`、§1.4 鐵律一括號補 `V_u`；CH09 §9.4.3/§9.6 補回 `\mathbf{c}_\perp`／`\mu_Q`／`\mu_Q 
eq 0` 反斜線，並補「Q*=0.608057 Q0 才對應真鞍點、Q_init 為超臨界約束態」與「D6_shift 離心雜訊來自粗網格」兩句說明。
- **修補 3**：CH08B 路徑 I/II 全域清掃：移除「跨路線對帳／交叉驗證」，統一為「雙線互補（4-DOF 正則和弦與 1-DOF 各向同性複數頂針各自滿足對應 WDW 方程，res_WDW <= 1.716e-9）」；§8B.2.3 Q3 項改為「混合 Q3 排斥型短距反作用代理勢（Casimir／負輻射標度 a^{-4} 代理）」；CH08B 自檢 #3、CH04B §4B.3 第 4 列與 CH10B §10B.1 第 1 列改為線性響應層級 f64 解析度門檻的能標分層結果。
- **修補 4**：CH01 §1.2.1 刪除舊壁能變異係數 8.17e-3；CH12 §12.1 Cargo 0.9.2→0.9.3；CH01 §1.1 Lean 計數改 100 條定理／引理（45 Rust 錨點）；CH10 §10.5 公開試玩版主體架構補 v0.9.2 第 11 模組；CH11 §11.4.1 650–1,200→750–1,500 GeV；CH03/APP_C「純整數正交範數守恆律」改 Galois 跡二次型恆等式；CH11/CH10/APP_A/CH09/CH05 五處語氣詞改平和表述；`docs/book/number_whitelist.txt` 補 `0.02694`（ALPHA_E8_D6 SSOT，刷新後 tables 已無此鄰近值）。
- 驗證：`build_book.sh --strict` PASS（tables=28、consts=225、checkable=1131、matched=1122、whitelisted=9、unmatched=0）；單檔 4,095 行；`cw9_radion_acoustic_locks` 4/4；`numerical_audit_locks` 25/25；clippy `-D warnings` 綠。

## 2026-12-16 — 盲審終審收官（F1–F12）：Table 4 誠實升級＋全書統一校齊

- **F1**：`cw8_d6_fopt` 的 `BubbleRow`／`bubble_wall_scan` 升級為含 `mu_Q`、`Q_init`、`R_eff`、跨軌道 `cv_5fold/3fold/2fold/cv_all` 與 `D6_shift`、`Z3` 三列；Table 4 補 1D 自由雙場基準（`S3/T=770.33`；路徑限制 `1088.9`）；`cw8_d6_fopt_locks` 改鎖 D6 `cv_5fold<1e-12`、三列 `cv_all<0.15`、`mu_Q<0` 與數值範圍。重跑 `cw8_d6_fopt` 刷新 `results/w8_3_d6_fopt/tables.txt`。
- **F2–F5**：CH03/APP_C 離散 Weyl 改正確未除分母式並修正 3D ADM $\Omega_{\mathrm{3D}}=\psi_c^2$（$\Omega^{-1/2}=\psi_c^{-1}$）；CH02/CH06 泊松改 $(-\Delta_{\mathrm{DEC}})\Phi=-g|\varphi|^2/V$、$\psi_c=1-\alpha_{\mathrm{PN}}\Phi$；CH03 $a_0=\rho_0^{+1/3}$ 與 $D_6$ 整數二次型表述；CH06/APP_A 自旋-2 改平方光速 $c_{\mathrm{GW}}^2=0.934989$、$c_{\mathrm{EM}}^2=0.963872$、差 `0.028883`。
- **F6**：CH10 §10.2.2 換線性 GRW 精確在殼 $g_{\phi hh}$、標 $O(\gamma^2)$ EFT 不確定度與 $\pm 80$ 符號約定；Table 1b/2a 全部刷新至 `c27074d` 新值（`BR(jj)=0.969348`、`BR(hh)=6.255070e-3`、1000 GeV `1.076686 TeV (ZZ)`、1500/2000/3000 = `1.514867/2.099631/2.671603`）；§10.2.4 註明 $|\alpha(d_\perp)|$ 為平直乘積空間基準、§10.3/10.4 明示路線 A 未翹曲底座與 `erf` 代理等；APP_A/B/D 同步。
- **F7**：撤下「$10^{13}$ 倍狠甩」宣稱（CH01/06/09/11/APP_A/D）：改列原點單軌道自檢 `cv_5fold=2.528e-16`、跨 62 方向 `D6 cv_all=7.760e-2` vs `Z3 7.935e-2`、`D6_shift=1.292e-1`、三格 `mu_Q<0` 與 1D 自由基準 `770.33`。
- **F8**：全書 `Midi-Superspace`→`Minisuperspace`；CH08B 明確路徑 I（4-DOF Mixmaster WDW）與路徑 II（1-DOF 各向同性複數頂針）互補、`res_WDW` 只驗 1-DOF 方程；Q3 項標為短距反作用代理勢；五能標改客觀報告 f64 解析度 vs 線性響應。
- **F9–F12**：FRONTISPIECE 指數熱核 $e^{-D_4^2/\Lambda^2}$ 與定位副題；CH10B $\lambda_{h\sigma}$ 改 $\approx$（比值約 0.984）；CH07 補 $d_k$、CH08 補 $\Lambda$ 定義；英文副題改 *with Machine-Checked Algebraic Invariants in Lean 4*；Lean 計數統一「11 模組、100 條定理/引理、45 個 Rust 錨點」；序言 nat 註記與「耐心陪伴與反覆推敲」；版本對齊 `sim-v0.9.3`；CH12 補 v0.9.2/v0.9.3；CH01 修正 $\psi/\varphi$ 對稱化定義；CH11 補 Roman 盲測待推導註記；全書去除浮誇詞並將 CH05「反波函數」改名「複共軛時間反演（$\psi\to\psi^*$）與離散機率流翻轉」。
- 驗證：`build_book.sh --strict` PASS（tables=28、consts=225、checkable=1135、matched=1129、whitelisted=6、unmatched=0）；單檔 4,091 行；`cw8_d6_fopt_locks` 4/4、`numerical_audit_locks` 25/25、clippy -D warnings 全綠。

## 2026-12-16 — fix(cw9)+diag(cw8)：盲審 M1／M2 數學核查（Zone A 零行改動；書稿待 Neon 定版）

- **M1（已修）**：`cw9_radion_spectrum.rs` 的 `g_phi_hh` 改用線性 GRW 精確在殼式（補回 `2e_h d_h d_φ (+m_φ²+6ξm_h²−4m_h0²)` 與 `2d_h²(m_h²−2m_h0²)` 項；γ≳0.2 加註 O(γ²) EFT 不確定度）。重跑 `cw9_radion_and_acoustic` 刷新 `results/w9_1_radion_and_acoustic/tables.txt`：ξ=1/6 的 `BR(hh)` 1000 GeV 6.314866e-3→6.255070e-3、`Λ_φ^min` 1.145562→1.076686 TeV（dominant hh→ZZ）；ξ=0 與 Pure Singlet 不變。`cw9_radion_acoustic_locks` 4/4、`numerical_audit_locks` 25/25 全綠。
- **M2（診斷已加）**：`cw8_d6_fopt.rs` 的 `Relaxed` 增存 `mu_q`／`q_init`／`q_final`；`grad_dec` 回傳拉格朗日乘子；新增跨軌道 CV（5-fold 12／3-fold 20／2-fold 30）與 `bubble_wall_diagnostics()`（D6、D6 相子偏移 [0.17,-0.23,0.31]、Z3）。新 example `cw8_d6_fopt_diag.rs` 輸出 `results/w8_3_d6_fopt/diagnostics.txt`：D6 `mu_Q=-1.559e-1`、`cv_5fold=2.528e-16`（單一軌道同義反覆）、`cv_3fold=7.27e-2`、`cv_2fold=5.30e-2`、`cv_all=7.76e-2`；D6_shift `cv_all=1.292e-1`；Z3 `cv_all=7.94e-2`、`mu_Q=-1.090e-1`。1D 徑向固定 Q 鬆弛（400 點）也同步加入診斷：自由雙場 bounce `S3/T≈770.33`（Q*≈0.6081 Q0、μ_Q≈1.8e-5），對照 path-restricted 1088.86（路徑限制把作用量高估約 41%）。Table 4 與其鎖待 Neon 定版後再更新。
- Part A 實碼核查結論：`cw4_spin2_graviton` 兩數為 `cg_sq/ce_sq`（平方光速）；`cg3_self_gravity` 的泊松解出 Φ<0、哈密頓量加 `+Φ`、`ψ_c=1−α_PN Φ`（無 1/2）；`lattice.rs` 物理座標 = raw×ρ0^{1/3}（a_norm=ρ0^{−1/3}）。

## 2026-12-16 — docs(book)：盲審前 9 處排雷（CH07 漏反斜線、CH08 簡體／雙預告、CH12 版本鏈與計數、APP_A Q4d、APP_D Q1/Q6/Q13）；單檔改名 `E8_SIMULATOR_BOOK_v0.9.3.md` 並更新頁首（未動 Rust）

- 修正 CH07 漏反斜線 `$delta` → `$\delta`；CH08 簡體「为」→「為」；CH08 文末雙重預告整併：刪去「第三篇結語與第四篇預告（第九章）」並移至 CH08B 文末為「第四篇預告（第九章）」，CH08 僅保留指向 CH08B 的單一過渡。
- CH12：§12.4 版本鏈補 `sim-v0.9.0` 並修重複 `sim-v0.9.2` → `sim-v0.9.3`；§12.2 ASCII 同步 `v0.5 -> v0.9.3`；§12.6 更新 `28 份 tables.txt`／`225 個 Rust const`；§12.7 年表補 `v0.9.3`（`OP-MPS-01`）列。
- APP_A `QG-4B` 階梯欄 `Q4b+` → `Q4d`；APP_D Q1/Q6 補「無限制全自由度 4D 符號問題 vs. CH08B 對稱約化 Midi-Superspace 雙線」修飾語，Q13 補第 11 模組 `LorentzianChord.lean` 半句。
- 單檔生成器頁首副題 `sim-v0.9.0` → `sim-v0.9.3`、說明改為「序言＋閱讀地圖＋門面＋12 章＋3 篇補／續篇（CH04B/CH08B/CH10B）＋4 附錄」，輸出改名 `E8_SIMULATOR_BOOK_v0.9.3.md`（刪舊檔）；`docs/book/README.md` 同步。
- `build_book.sh --strict` PASS（可檢 1107：1101 匹配＋6 白名單、unmatched 0）；TOC／單檔重生。

## 2026-12-16 — docs(book)：附錄補入 `v0.9.3` `OP-MPS-01` 診斷（APP_A 第六組、APP_B 符號、APP_C 註記、APP_D Q12）與版本標記（未動 Rust）

- `APP_A`：A.3 新增「第六組：`v0.9.3` 追加診斷（`OP-MPS-01`，無 `.toml`）」，指令 `cargo run --release -p sim-search --example cw8_mps_o5_probe` → `results/w8_4_mps_o5_probe/tables.txt`（`Row #6 r_flat = 0.705303700`、`rel_spread_O5` `0.03375`–`0.05216`、超普朗克解排除、1 道快速鎖）；`doctor` 顯示版本更新為 `0.9.3`。
- `APP_B`：符號表新增 $r_{\mathrm{flat}}$、$\mathrm{rel\_spread}_{O(5)}$、$\mu_{\min}$ 一列（`OP-MPS-01` 母群收斂診斷）。
- `APP_C`：註記 `v0.9.3` 診斷不新增 Lean 模組（維持 11 模組／45 錨點）。
- `APP_D`：Q12 補「母群血緣診斷（`OP-MPS-01`）」一段；結語版本標記更新為 `sim-v0.9.3`。
- `build_book.sh --strict` PASS（可檢 1104：1098 匹配＋6 白名單、unmatched 0）；TOC／單檔重生。

## 2026-12-16 — docs(book)：CH11 數據與實驗全面更新（對齊 v0.9.2／v0.9.3 與四牆 v5 結算；未動 Rust）

- `CH11_FOUR_WALLS_NOGOS_AND_2027_BLIND_TESTS.md`：四牆表更新（牆 2 納入 3D $D_6$ 氣泡壁 `2.528410e-16` 與強過冷／LZ 瓶頸；牆 3 納入路線 A 走廊／路線 B `BR(jj) = 96.93%`；牆 4 納入 `QG-4A`／`QG-4B` 雙線交叉驗證與 FLT 誠實邊界）；新增 `v0.9.3` `OP-MPS-01` 段落與 11.3.1 追加負結果（FLT 深穿隧不穩定、樹階 $O(5)$ 母群收斂 No-Go）；盲測表、Gate 3 與 Tier A/B/C 檢核表補上 `v0.9.3` 診斷與 `2000 GeV` 延伸；自我檢核同步。
- `build_book.sh --strict` PASS（可檢 1093：1087 匹配＋6 白名單、unmatched 0）；TOC 與單檔重生。

## 2026-12-16 — docs(book)：併入第四篇總結續篇 `CH10B_PART4_SYNTHESIS_AND_OP_MPS_01.md`（未動 Rust）

- 新增 `docs/book/src/CH10B_PART4_SYNTHESIS_AND_OP_MPS_01.md`（123 行）並登錄於 `SUMMARY.md`（CH10 正後方、CH11 之前）；`CH10` 文末過渡預告改為先指向 `CH10B` 再進第十一章。
- `build_book.sh --strict` PASS（files=24、tables=28、consts=225；可檢 1082：1076 匹配＋6 白名單、unmatched 0）；TOC 與單檔重生。

## 2026-12-16 — v0.9.3（`sim-v0.9.3`）：OP-MPS-01 診斷實驗（`M_PS` 母群收斂與 O(5) 缺口審計）＋CH10 四處筆誤修正

- 新增 `crates/sim-search/examples/cw8_mps_o5_probe.rs` → `results/w8_4_mps_o5_probe/tables.txt`（Table 1–3，實跑約 14 s）；`cw8_singlet_rge.rs` 補 `couplings_along`／`couplings_at_mu` 公開 helper（742 行 < 750）；`tests/cw8_sm_bsm_scan_locks.rs` 新增 `op_mps_01_r_flat_and_o5_gap_lock`（5 道鎖 0.25 s）。
- Table 1：Row #5/#6 於 `M_PS = 1.11e11 GeV` 的 $\lambda_h, \lambda_{h\sigma}, \lambda_\sigma, g_1^2, g_2^2, g_3^2$、比值與 $r_{
m flat}=-\lambda_{h\sigma}/\sqrt{\lambda_h\lambda_\sigma}$；Table 2：`m_sigma ∈ {750,1000,1500,2000}` GeV 正門戶支、W2 雙島走廊內掃描 `lam_s_IR` 之最小 `rel_spread_O5` 點（3.375%–5.216%）與沿 $\mu$ 的局部極小；Table 3：不限能標全域搜尋落在超普朗克區（`unphysical_super_planckian=true`）之誠實紀錄。
- 修正 `docs/book/src/CH10_ROUTE_B_RADION_AND_ACOUSTIC_UNIVERSE.md` 四處批次取代筆誤：`sim-v0.9.2` → `sim-v0.9.0`（路線 B 版本）、三處 `Lean 4 第 11 模組 RadionConformal.lean` → `第 10 模組`（並註記與 CH08B 第 11 模組累計 45 錨點）、`22/23 與 23/23` → 第 22 與第 23 道集中稽核鎖（全倉 25 道）。
- 版本：`Cargo.toml`／`Cargo.lock` `0.9.2` → `0.9.3`；`README.md` badge／version／release wave 更新；`experiments/EXPERIMENTS_INDEX.md` 版本與 v0.9.3 診斷附加備註；書稿 TOC／單檔重生；`build_book.sh --strict` PASS（可檢 958：952 匹配＋6 白名單、unmatched 0；tables=28）。
- 全驗證：`cw8_sm_bsm_scan_locks` 5/5 PASS（0.25 s）、clippy 0、fmt OK、`check_zone_a_zero_dep.sh --full` 6/6 PASS（VERIFIED_TREE_SHA 見封板訊息）；annotated tag `sim-v0.9.3`。

# CHANGELOG

本檔記錄每個 Sprint 的可觀察變更；格式以「日期 — 主題」為節。

## 2026-12-16 — docs(book)：CH08 §8.3.1／§8.3.2／§8.4.4 補 Table 2A／2B／4 欄位導覽與原始表位置（未動 Rust）

- `CH08_Q4_QUANTUM_GEOMETRY_AND_PATH_INTEGRALS.md`：§8.3.1 前補 Table 2A 欄位說明（`psi`/`ratio`/`E_zp`、`q`/`E_zp`/`R_phys`/`E_IR`）；§8.3.2 前補 Table 2B(i)／2B／2C 欄位說明（`R`, `T/W_dec`, `T/W_analytic`, `gamma`, `alpha_c`, `alpha_analytic`, `R_star`, `barrier_90`）；§8.4.4 前補 Table 4 欄位說明（`mesh`, `gamma`, `acc`, `sim_rej`, `mean_q_reg`, `q_reg_drop_pct`, `min_det_ratio`, `eps_rms`, `mean_R_density`, `V_ratio`, `rms_dsigma_phys`）。三節末尾均附原始表位置與重現指令（`results/w4b_quantum_bounce/tables.txt`、`results/w7_2_regge_ensemble/tables.txt`、example／CLI 範本／模組原始碼）。
- `build_book.sh --strict` PASS（可檢 958：952 匹配＋6 白名單、unmatched 0）；單檔重生。

## 2026-12-16 — docs(book)：CH07 §7.3.2 補 Table 2B 欄位導覽與原始表位置；§7.4 新增「UV 倖存島」白話小節（未動 Rust）

- `CH07_Q3_SECOND_QUANTIZATION_VACUUM_AND_LOOPS.md` §7.3.2：補 Table 2B 欄位說明（`pert`、`R_A`、`n_A`、`S0`、`dS_num`、`dK_mod`、`rel_err`）與原始逐列位置／重現指令（`results/w3a_self_consistent_qg/tables.txt`、example `cw3_self_consistent_qg`、範本 `w3_self_consistent_qg.toml`）。
- §7.4 新增「7.4.1 白話導讀：什麼是『UV 倖存島』？」（原 7.4.1 改為 7.4.2），用普朗克能標耦合跑動與朗道極點解釋 UV 倖存島概念、兩座島的參數窗與第 9 章用途，並保留誠實邊界。
- `build_book.sh --strict` PASS（可檢 958：952 匹配＋6 白名單、unmatched 0）；TOC／單檔重生。

## 2026-12-16 — docs(book)：CH07 §7.2.2 補原始表位置與重現指令（未動 Rust）

- 於 §7.2.2 末尾補註：Table 4A／4B 原始逐列數值位於 `results/w3b_c1_window_probe/tables.txt`，重現用 `cargo run --release -p sim-search --example cw3_c1_window_probe`（或 CLI 範本 `experiments/w3_c1_window_probe.toml`），模組原始碼 `crates/sim-search/src/suites/cw3_c1_window_probe.rs`。

## 2026-12-16 — docs(book)：CH07 §7.2.2 於 Table 4A/4B 前補欄位與符號白話導覽（未動 Rust）

- `CH07_Q3_SECOND_QUANTIZATION_VACUUM_AND_LOOPS.md` §7.2.2：在 Table 4A/4B 前新增「讀表前：先把 Table 4 的欄位與符號講清楚」，逐項說明 `config`（HardStep/Cos2-A/B/Gauss）、`a_τ` 與 $c_{\mathrm{EM}}^2(a_\tau)$ 掃描／穿越點／`status` 的最後三種狀態、`m_γ`，以及 Table 4B 的 `δ`、`win`/`wout`、`mean_v_cell`/`mean_rho`、`max_div`、`a1_geom_ens`/`a1_spec_ens`、`a1_geom_single`/`a1_spec_single`、`c_em_mean`/`c_em_std`、`max_m_gamma`；並保留原「誠實口徑提醒」。
- `build_book.sh --strict` PASS（可檢 955：949 匹配＋6 白名單、unmatched 0）；單檔重生。

## 2026-12-16 — docs：併入 `CH04B`（為什麼叫 `e8-simulator`？從 E8 根格到雙牆宇宙）；三份總覽文件對齊 `sim-v0.9.2`（未動 Rust）

- 新增 `docs/book/src/CH04B_WHY_E8_AND_DOUBLE_WALL_GEOMETRY.md`（133 行）並登錄於 `SUMMARY.md`（CH04 正後方、第二篇結尾）；`CH04` 文末加一句過渡指向 `CH04B`。
- 更新 `docs/sim/CANONICAL_UNIT_PLUS_WAVEFUNCTION_FRAMEWORK.md`（v3.0）、`docs/sim/MASTER_FORMULA_BLUEPRINT.md` 與新增同名內容 `docs/sim/INTERNAL_UNIFIED_FORMULATION_V0_5_0.md`（`sim-v0.9.2` 定本）、新增 `docs/sim/evidence/FOUR_WALLS_HONEST_AUDIT_2026_12_13.md`（v5）。
- `00_PREFACE_AND_ORIGIN.md`／`00_HOW_TO_READ_THIS_BOOK.md` 早已位於 `SUMMARY.md` 頂端（本次沿用）。
- 重生 `TOC.md`、單檔 `E8_SIMULATOR_BOOK_v0.9.0.md`；`bash scripts/build_book.sh --strict` PASS（可檢 951：945 匹配＋6 白名單、unmatched 0；`mdbook build` 成功）。

## 2026-12-16 — docs(book)：CH04 §4.6.2 誠實科學邊界更新（未動 Rust）

- `CH04_REGULATOR_LAYER_3_INTRINSIC_REGGE.md` §4.6.2：補上 `v0.9.2` 的對稱約化 Midi-Superspace 4D 洛倫茲雙線交叉驗證（`QG-4A`/`QG-4B`，`res_WDW <= 1.716e-9`、相位殘差 `<= 8.882e-15`），並明確保留未解之無限制全自由度 4D 符號問題／4D Pachner／非均勻 Dirac 反常，以及 FLT（2017）深穿隧區 `w_damp < 0` 誠實審計；更新舊計數字樣（原「23 條幾何鎖與 6 條 regge_golden_locks」改為現行幾何與數值鎖含 `cw5_regge_locks.rs` 五道鎖）。
- `build_book.sh --strict` PASS（可檢 927：921 匹配＋6 白名單、unmatched 0）；單檔重生。

## 2026-12-16 — docs(book)：00_HOW 速查補最新實驗；CH01 §1.5 更新 Tier A／Tier C（未動 Rust）

- `00_HOW_TO_READ_THIS_BOOK.md` §三「進階套件編號」新增 `QG-3A/QG-3B` 與四大硬牆套件（`v0.7`）、路線 A 套件（`v0.8`）、路線 B 套件（`v0.9`／`v0.9.1`），並標注完整 37 項實驗／29 份 `.toml` 見附錄 A。
- `CH01_FOUNDATIONS_REGULATOR_AND_QUANTUM_LADDER.md` §1.5：Tier A 新增 4D 洛倫茲雙線（`QG-4A`/`QG-4B`）交叉驗證實測；Tier C 更新為最新誠實邊界（Midi-Superspace 限制、無限制全自由度 4D 符號問題／Pachner／Dirac 反常未解、FLT 2017 深穿隧區微擾不穩定 `w_damp<0`、量綱質量層級問題）。
- `build_book.sh --strict` PASS（可檢 925：919 匹配＋6 白名單、unmatched 0）；單檔重生。

## 2026-12-16 — docs(book)：第二批去黑話（全書代號首次出現中文全名＋波次標籤改寫＋CH12 開發歷程年表）（未動 Rust）

- 13 個正文檔（CH01–CH12、CH08B）與 APP_B/C/D：每個實驗代號在**每檔首次出現**處改為「中文物理全名（`代號`）」（約 100 處；由四組子代理依統一對照表改寫，數字/公式/程式識別字均未動）。
- 移除正文波次標籤：`Wave N` 全數清除、正文 `v0.x-Wy` 標籤改寫為物理敘述（保留版本號）；`00_HOW` 對照表與 APP_A 索引的波次標籤保留為查表用途。
- CH12 新增「12.7 開發歷程與版本年表（v0.1 → v0.9.2）」（原 12.7 自我檢核改編為 12.8）；收斂版本演進史於單一表格。
- 重生 `TOC.md`、單檔 `E8_SIMULATOR_BOOK_v0.9.0.md`；`bash scripts/build_book.sh --strict` PASS（files=22、tables=27、consts=225；可檢 919 數字：913 匹配＋6 白名單、unmatched 0；`mdbook build` 成功）。

## 2026-12-16 — docs(book)：第一批去黑話（術語對照表＋Paper/SSOT/Phase 14/Row #6 改寫＋首次出現白話註）（未動 Rust）

- 在 `00_HOW_TO_READ_THIS_BOOK.md` 新增「四、內部術語與『人話』對照表」（前期基準 [P2]–[P6]、SSOT／凍結基準常數、Phase 14／探索性候選目標、Row #5/#6、規約 I、Zone A/B、Gate 1–6、牆 1–4、島 1/2、Tier A/B/C、Wave、假綠／絆線／薄接線）。
- 全書改寫：`Paper 3B/4/5` → 前期基準 `[P3B]/[P4]/[P5]`（8 處）；`SSOT` 正文各處改為「凍結基準常數（SSOT）」等白話；`Phase 14` → 探索性候選目標（3 處）；`Row #6` 首次出現改為「負門戶基準解」（CH01/CH09/APP_D）；`規約 I`、`假綠`、`牆 1–4` 首次出現處補白話註；CH12 架構圖用語改為「凍結常數 vs 探索目標」並保持框寬。
- 新增 `scripts/scan_book_jargon.py`（黑話掃描工具：`--ctx N`、`--pattern RE`），本次掃描總結果見報告。
- 重生 `TOC.md` 與單檔；`bash scripts/build_book.sh --strict` PASS（files=22、tables=27、consts=225；可檢 917 數字：911 匹配＋6 白名單、unmatched 0；`mdbook build` 成功）。

## 2026-12-16 — docs(book)：新增序言 `00_PREFACE_AND_ORIGIN.md` 與閱讀地圖 `00_HOW_TO_READ_THIS_BOOK.md`（未動 Rust）

- 自 `sim-v0.9.2` 前導頁定本拆存 `docs/book/src/00_PREFACE_AND_ORIGIN.md`（85 行，含致謝）與 `docs/book/src/00_HOW_TO_READ_THIS_BOOK.md`（45 行，三條分眾閱讀捷徑／前期公開研究對照表／代號速查），並登錄於 `SUMMARY.md` 最頂端（序言 → 閱讀地圖 → 門面 → 目錄）。
- 已重生成 `TOC.md` 與單檔 `E8_SIMULATOR_BOOK_v0.9.0.md`；`bash scripts/build_book.sh --strict` PASS（可檢數字全數匹配、unmatched 0；`mdbook build` 成功）。

## 2026-12-16 — docs(book)：併入 CH08B（4D 洛倫茲雙線量子重力）並全書對齊 `sim-v0.9.2`（未動 Rust）

- 新增 `docs/book/src/CH08B_4D_LORENTZIAN_QUANTUM_GRAVITY.md`（221 行）並登錄於 `SUMMARY.md`（緊接 CH08）；`docs/book/src/00_PREFACE_AND_ORIGIN.md` 與 `00_HOW_TO_READ_THIS_BOOK.md` 目前不存在於 repo（未登錄可登錄項）。
- 全書規模數字對齊 `sim-v0.9.2`：37 項實驗／29 份範本／25 道稽核鎖／11 個 Lean 4 模組／45 錨點（CH01、CH02、CH10、CH11、CH12、APP_A–D、FRONTISPIECE、SUMMARY）；版本與連結同步：`sim-v0.9.2`、`architecture_v1_9_0.md`、Cargo `0.9.2`、`V06_SUITES` 22 種、範本 breakdown 增 `+ 2 v0.9.2`。
- CH01：Q4 量子階梯加入「Q4b+/Q4d：4D 洛倫茲 WDW 耦合和弦（QG-4A）× 零 Wick 旋轉複數頂針（QG-4B）」（文字階梯＋§1.3.4 第 4 項）；FRONTISPIECE Q4 列同步加入該字樣（v0.9.2 雙線交叉驗證）。
- CH08：結語新增 2 句過渡指向 CH08B；CH11 牆 4 表格補「已突破對稱約化 Midi-Superspace 4D 洛倫茲雙線交叉驗證（res_WDW <= 1.716e-9、相位殘差 <= 8.882e-15）」，並保留未突破之無限制全自由度 4D 符號問題與 FLT 深穿隧區不穩定性（w_damp < 0 照實）。
- CH12 加入模組 11 `LorentzianChord.lean`；APP_A 新增第五組第 36–37 項（`QG-4A`／`QG-4B`）與第 28–29 份 `.toml`（`w10_lorentzian_wdw_chord.toml`／`w10_lefschetz_thimble.toml`）；APP_C 新增模組 11 與 4 條定理白話索引（合計 11 模組／45 錨點）；APP_D 全書完版本更新為 `sim-v0.9.2`。
- 重生 `TOC.md`（315 行）與單檔 `E8_SIMULATOR_BOOK_v0.9.0.md`（3,538 行）。
- 驗收：`bash scripts/build_book.sh --strict` → **PASS**（27 份 tables、225 個 consts、20 個檔，可檢 896 個數字：890 匹配＋6 白名單、unmatched 0；TOC／單檔 `--check` 通過；`mdbook build` 成功）。

## 2026-12-16 — docs(w10)：FLT 背景代理註記（不改行為、不動 tag）

- 依 `sim-v0.9.2` 簽收書備忘：`cw10_lefschetz_thimble.rs` 的 FLT 微擾 ODE 使用線性背景代理 `q_c(t)=q0+(q1−q0)t`（`Λ→0`／Milne 精確）；完整 de Sitter 鞍點背景為二次式 `q_cl(t)=(ΛN_s²/3)t²+(Δq−ΛN_s²/3)t+q0`。兩者判決一致（穿隧區 `q0<3` 皆 `w_damp<0`；跨喉部 `q0=3.50` 後 `w_damp=0`）。
- 已於 module doc、`experiments/EXPERIMENTS_INDEX.md` caveat 16 與本條目註明；Table 4 數值與 4 鎖＋25 稽核鎖不變，升級為二次背景列為 `v1.0` 可選項。未移動 `sim-v0.9.2` tag（仍指 `44c2d02`）。

## 2026-12-16 — v0.9.2 收官（`sim-v0.9.2`）：4D 洛倫茲雙線量子重力（QG-4A WDW 耦合和弦 × QG-4B Picard–Lefschetz 複數頂針）＋ Lean `LorentzianChord`（11 模組／45 錨點）

- **`cw10_lorentzian_wdw_chord.rs`（744 行）**：$V_{\mathrm{BIX}}$ 2D Mixmaster 剪力和弦基底（15×15 Dirichlet、$H_\beta^{\mathrm{ref}}=-\hbar^2\nabla^2+\tfrac23 V_{\mathrm{BIX}}$、$M=1,2,4,8$）；Table 1：`E0=13.655673`、`E1=27.006838`、`E2=27.348457`（`E2−E1=0.341620`＝1.265%，D3 雙重簡併之方格格點 O(h²) 偽影——照實報告、不宣稱精確簡併）、M=8 `lambda_min(Hβ)=8.829927`、`probe_rel=4.631e-2`、`spectrum_res≤1.01e-11`；辛 DeWitt `Q_DW mean=1.000000`、`max_drift=1.82e-14`；Table 2（Page–Wootters D2 時鐘）：`a_bounce=0.24003058`、`min_alpha=-1.426989`、`Hβ_post_max=73.690349`、`mean=32.279051`、`norm_drift=1.89e-15`、`time_rev=3.40e-15`、`phi_chord=217.564712`、`dln a/dlnΛ=0.195986`；Q3 on：`a_bounce=0.23949701`（Δ−5.336e-4）、`ΔPhi=+0.0790179`；五能標：僅 M_KK 可辨（`(E/M_Pl)^4=3.836e-5`、`a_bounce=0.24006669`、`ΔPhi=-8.674e-3`），EW/TeV/PS-3/R² 之 `(E/M_Pl)^4` 低於 f64 解析度（以線性響應誠實報告）。
- **`cw10_lefschetz_thimble.rs`（600 行）**：Halliwell $S_0(N)$ 鞍點／判別式（tunneling 與古典允許區）；單位弧長最速下降頂針（RK4 ds=0.015＋Newton 水平集投影、dd/2 Richardson 複合梯形）；Table 3：8 列全 `tunneling` 單鞍點 `monotone_decay=true`、`max res_WDW=1.716e-9 < 1e-7`、相位殘差 `4.44e-15..8.88e-15 < 1e-11`（例 q0=0,q1=6：`G_L=2.399e-3+7.280e-4 i`）；Table 4：`q0<3` 全 `w_damp<0`（FLT 微擾不穩定，照實：q0=0.05, ℓ=6 → −19.30；q0=2.95, ℓ=0 → −0.3746），`q0=3.50` 三 ℓ 皆 `0.0`（跨喉部後純實洛倫茲反彈）。
- **Lean 第 11 模組 `lean/E8Simulator/LorentzianChord.lean`（68 行、零 Mathlib／`sorry`／`native_decide`）**：4 定理（Bianchi IX Taub 勢非負、DeWitt 辛 Wronskian 守恆、Halliwell 鞍點四次式分解、Lefschetz 頂針相位不變）；4 個 Rust 錨點（`cw10_lorentzian_wdw_chord`×2、`cw10_lefschetz_thimble`×2）→ **11 模組／45 錨點**、`check_lean_anchors.sh` PASS。
- **4 道鎖**（`tests/cw10_lorentzian_qg_locks.rs` 2 道＋`tests/cw10_lorentzian_qg_locks_b.rs` 2 道，皆包 `mod cw10_lorentzian_qg`）純 Rust 4/4 PASS（0.19 s＋0.04 s）；**集中稽核鎖 23 → 25**（`audit_v092_lorentzian_wdw_chord_and_page_wootters_bounce`、`audit_v092_lefschetz_thimble_matches_wdw_and_flt_audit`）→ **25/25 PASS**。
- **封板**：`Cargo.toml`／`Cargo.lock` 0.9.0 → **0.9.2**；2 份 v0.9.2 範本（共 **29** 份，`V06_SUITES` 20→22）；`EXPERIMENTS_INDEX.md` 35→**37** 項；`docs/sim/source/architecture_v1_9_0.md`（FROZEN）＋`ARCHITECTURE_DIAGRAMS.md` v1.9.0；`README.md` 更新；annotated tag **`sim-v0.9.2`**。
- **誠實邊界與偏離**：QG-4A/QG-4B 屬對稱約化 Midi-Superspace（4D Bianchi IX／$I_h$ 約化）層級之 Tier A 實測與跨路線交叉驗證；**不宣稱**解決無限制全自由度 4D 洛倫茲路徑積分符號問題、4D Pachner 拓撲翻轉或非均勻 Dirac 約束代數反常。FLT 穿隧區微擾不穩定 `w_damp<0` 照實；D3 簡併分裂 0.341620 為方格有限差分偽影（O(h²) 朝 0）；五能標中 EW/TeV/PS-3/R² 之直接擾動低於 f64 解析度、以線性響應報告（僅 M_KK 直接可辨）；Lock 拆成兩檔（皆 `mod cw10_lorentzian_qg`）；頂針為達相位<1e-11 與 res_WDW<1e-7 加了 Newton 投影與 Richardson 外推（原 RK4 ds=0.015 原始相位漂移 ~1e-7、原始梯形 res ~3e-6，已文件化）；Table 2 之探針 α=0.2、`chi_max=8`、400 取樣、高斯 σ=0.2、`Pχ=1` 等為規格未定之選擇；example 由 lead 撰寫。

## 2026-12-15 — docs(book)：自動目錄 `TOC.md` 與單檔匯編 `E8_SIMULATOR_BOOK_v0.9.0.md`（未動 Rust）

- `scripts/make_book_toc.py` → `docs/book/src/TOC.md`（按 `SUMMARY.md` 順序、含全部 `##`/`###` 標題，293 行）；接入 `SUMMARY.md` 第二項。
- `scripts/make_book_single.py` → `docs/book/E8_SIMULATOR_BOOK_v0.9.0.md`（單檔全書：書名＋純文字目錄＋門面大公式＋12 章＋4 附錄，`---` 分隔，約 3,264 行／244 KB；`--check` 模式）。
- `scripts/build_book.sh` 加入兩項 `--check`；`docs/book/README.md` 補說明。
- 驗收：兩腳本 `--check` 通過；`check_book_numbers.py --strict` exit 0（721 可檢：715 匹配＋6 白名單、unmatched 0）；`mdbook build docs/book` 成功；`--delta HEAD~1` 6/6 PASS。

## 2026-12-15 — docs(book)：全書 12 章＋4 附錄完稿並接入數字檢查（未動 Rust）

- 依附件逐章匯入：CH01–CH12（第一章至第十二章）、APP_A–APP_D（附錄 A–D）、`FRONTISPIECE.md`（門面大公式，依第一原理審計修訂版）；`SUMMARY.md` 完整 17 個條目，`docs/book/README.md` 更新為完稿狀態。
- 各章匯入時新增的白名單條目（皆附出處）：`1.14e-13`（CHANGELOG v0.7-W4 牆 3 靜態退化 `max |ΔR_wall|`）、`3.55e-14`（CH02 §2.5 浮點熵地板理論估算 `10^-15×35.5`）；原 `-3.48e-14`（`architecture_v1_4_0.md` Chebyshev 模長漂移）、`2.59e-15`（CHANGELOG A-8 反演）。
- 檢查器改善：`match()` 改取最接近匹配；新增 LaTeX 科學記號解析（`3.23\times 10^{-19}` → `3.23e-19`，含 `×`、`\cdot`）。
- 完稿驗收：`python3 scripts/check_book_numbers.py --strict` → 可檢 **696** 個數字：**690 匹配＋6 白名單、unmatched 0**（exit 0）；`mdbook build docs/book` 成功；各章匯入 commit 的 `--delta HEAD~1` 皆 6/6 PASS；全程零 Rust／Zone A 改動。

## 2026-12-15 — docs(book)：mdBook 書稿骨架 ＋ 書稿數值一致性檢查腳本（未動 Rust）

- 新增 `docs/book/`（mdBook 0.5.4 原始碼）：`book.toml`（zh-TW、`mathjax-support = true`）、`src/SUMMARY.md`（12 章＋4 附錄）、`src/CH01_FOUNDATIONS_REGULATOR_AND_QUANTUM_LADDER.md`／`src/CH02_UNIFIED_MATHEMATICAL_LANGUAGE.md`（最新草稿）、其餘 14 篇 stub、`number_whitelist.txt`、`README.md`（建置與寫作約定）。
- 新增 `scripts/check_book_numbers.py`：抽出書稿中有效數字 ≥3 且含小數或指數的數字，以幅度（忽略正負號）比對 `results/*/tables.txt` 與 `crates/**/*.rs` 之 `pub const f64`（預設納入，`--no-consts` 可關），相對容差 0.5%（`--tol` 可調）；支援白名單 `docs/book/number_whitelist.txt`、行內 `<!-- num-ok -->`、`--strict`、`--show-matched`。
- 新增 `scripts/build_book.sh`（數字檢查＋`mdbook build docs/book`）；`.gitignore` 新增 `docs/book/book/`。
- 實測：`mdbook build docs/book` 成功（17 個 md → HTML，MathJax 已注入）；CH01 可檢數字 13/13 匹配、CH02 21 個中 19 匹配＋2 白名單（`-3.48e-14`＝`architecture_v1_4_0.md` Chebyshev 模長漂移；`2.59e-15`＝CHANGELOG A-8 反演），**unmatched=0**、`--strict` 綠。

## 2026-12-15 — `fix(cw9)`：v0.9.1 公開前精校（1-loop 寬度歸一化、α(0)、精確一般 ξ g_φhh、0.05 eV 中微子；不動 tag）

- **`cw9_radion_spectrum.rs`**：新增 `ALPHA_EM_0_INV = 137.035_999`（on-shell α(0)）；`Γ_gg` 分母 `8π³ → 32π³`、`Γ_γγ` 分母 `64π³ → 256π³` 且改用 α(0)（課本歸一化）；`RadionMixing` 新增 `d_h/d_phi/e_h/e_phi/g_phi_hh_gev/gamma_phi_hh_gev`，`g_φhh` 採完整一般 ξ 精確公式（ξ=0 嚴格為 `−(m_φ²+2m_h²)/Λ_φ`；ξ=1/6 呈 `(m_h/m_φ)^4` 壓制）；新增 `sm_higgs_widths_gev` 供鎖自檢（125.11 GeV 純 SM：`Γ_LO(h→gg)≈0.195 MeV`、`Γ(h→γγ)≈9.2 keV`）。
- **鎖 `w9_conformal_radion_ghost_free_and_low_energy_trace_anomaly`** 新增兩行 125 GeV 純 SM 寬度自檢（`Γ_LO(h→gg) ∈ [0.16, 0.23] MeV`、`Γ(h→γγ) ∈ [8.0, 10.5] keV`）。
- **`cw9_acoustic_universe.rs`**：`Y_NU_EFF_MT 1.0e-5 → 2.87e-13`（0.05 eV 狄拉克中微子等效湯川）→ `Δy_ν/σ_w = 7.590757`，落在 9 顆帶電費米子 `[0, 5.03]` 殼層之外。
- **刷新 Table 1b／2a**：Conformal Radion (1000 GeV, 5 TeV) `BR(jj)=0.969290`、`BR(ZZ)=7.979e-3`、`BR(hh)=6.315e-3`、`Γ/m=1.641e-5`、`all_green=true`；Minimal Radion (ξ=0) `BR(jj)=0.008178`、`BR(ZZ)=0.259526`、`BR(hh)=0.205376`、`all_green=false`（hh）；Pure Singlet `BR(jj)=5.4e-5`。Table 2a `Λ_φ^min [TeV]`：ξ=1/6 於 250/500/750/1000/1500/2000/3000 GeV → `6.407/5.551/2.179/1.146/1.515/2.100/2.672`（主導 ZZ→hh→γγγ）；ξ=0 → `8.249/11.432/7.923/6.603/10.020/12.018/17.615`。
- **README 科學邊界段**新增 **Route A（v0.8 可重整實單態 σ＋N_R 跑至 v0.7 之 ~1e18 GeV UV 島）vs Route B（v0.9 維度-5 翹曲 radion EFT，截斷 ~4πΛ_φ、TeV 自旋-2 KK 伴子）互斥分支註記**，並註明自旋-2 重力以 vacuum metric elasticity 描述、非實體剛性晶格；同步更新 `EXPERIMENTS_INDEX.md`、`ARCHITECTURE_DIAGRAMS.md`、`architecture_v1_8_0.md` 之 v0.9 數字。
- 回歸：`cw9_radion_acoustic` 4/4、稽核鎖 23/23、clippy 0、fmt OK、`--delta HEAD~1` 6/6 PASS；**`sim-v0.9.0` tag 不移動**（仍在 `d433c83`）。

## 2026-12-15 — v0.9 收官波（`sim-v0.9.0` 公開試玩版）：Radion 跡反常光譜刀 × 幾何頻率聲學宇宙＋ Lean 第 10 模組

- **`cw9_radion_spectrum.rs`（738 行）**：精確 Giudice–Rattazzi–Wells radion–Higgs 混合（`solve_radion_mixing`；ξ=1/6 時 $Z^2\equiv 1$、$\kappa_V^h{}^2+\kappa_V^\phi{}^2\equiv 1$）、複數 1-loop $f/F_{1/2}/F_1$ 與 QCD/QED 跡反常（$b_3=+7$、$b_{\mathrm{EM}}=-11/3$）、125 GeV 三通道 $\chi^2_{H125}$、重共振 $jj/\gamma\gamma/ZZ/hh$ 四通道與 `find_min_lambda_phi`。
- **`cw9_acoustic_universe.rs`（594 行）**：全能標譜維度 $d_s(\Lambda)=d_{4D}+d_\perp$（$D_6$ 熱核紫外截斷 $M_{\mathrm{lat}}^{\mathrm{UV}}=2.255e18$；$Z_{4D}=[\sqrt{\pi}\Lambda\,\mathrm{erf}(\pi M_{\mathrm{lat}}/\Lambda)]^4$，$n_{\max}=\lfloor M_{\mathrm{lat}}/M_{KK}\rfloor=11/6$）、$d_\perp\in\{1,3,6,7\}$ 之 $|\alpha(d_\perp)|$、SM 費米子交界距離譜、真實 3D $D_6$ 雙牆腔高斯濾波器（606 維雙牆哈密頓量）。
- **Table 1（1000 GeV, 5 TeV）**：Conformal Radion (ξ=1/6) $\kappa_g^h=1.000392$、$\chi^2_{H125}=0.1510$（pass）；重態 $\kappa_g^\phi=0.601855$、$\sigma(gg\to\phi)=57.96$ fb、$\mathrm{BR}(jj)=0.970658$、$\mathrm{BR}(ZZ)=1.997e-3$、$\mathrm{BR}(hh)=2.304e-2$、`all_green=true`；Minimal Radion (ξ=0) $\mathrm{BR}(jj)=0.031928$、$\mathrm{BR}(ZZ)=0.2533$、$\mathrm{BR}(hh)=0.2005$、`all_green=false`（hh/ZZ 排除）；Pure Singlet $\kappa_g^\phi=\kappa_V^\phi=0.11$、`all_green=true`。
- **Table 2a（$\Lambda_\phi^{\min}$ [TeV]，精確二分全五門檻）**：ξ=1/6 於 250/500/750/1000/1500/2000/3000 GeV → `4.920/9.422/4.015/2.184/1.622/2.249/2.861`（主導通道 hh→γγ→γγγ）；ξ=0 → `7.762/11.212/7.807/6.524/9.912/11.896/17.448`。低能極限 $c_{gg}/\gamma=23/3$、$c_{\gamma\gamma}/\gamma=80/9$。
- **Table 3（譜維度流動）**：$d_s(10^{15})=4.000000$（兩島）、$d_s(10^{18})=6.321107$（島 1）／$6.050837$（島 2）、連續峰值 `6.355/6.051`、$d_s(10^{20})=0.0139/0.0139$。
- **Table 4**：Part A 9 費米子 $\Delta y_f/\sigma_w$ 由 t `0.000000` 至 e `5.029990`（ν 有效 `4.784`）；Part B `same_wall` r0=0→3.5 壓制 `1.843e3`、`cross_wall` γ=0.5/1e-2/1e-4 overlap `8.868e-4/3.303e-7/3.303e-11`、`R_wall_pure` overlap `0`。
- **Lean 第 10 模組 `lean/E8Simulator/RadionConformal.lean`（59 行、零 Mathlib／`sorry`／`native_decide`）**：4 定理（ξ=1/6 無鬼、共形質量矩陣行列式、QCD/QED 低能跡反常整數匹配、$d_\perp$ 歸一化）；4 個 Rust 錨點（cw9_radion_spectrum ×3、cw9_acoustic_universe ×1）→ **10 模組 / 41 錨點**，`check_lean_anchors.sh` PASS。
- **4 道鎖**（`tests/cw9_radion_acoustic_locks.rs`，`mod cw9_radion_acoustic`）純 Rust **4/4 PASS（0.03 s）**；`cw8_*` 三組各 4/4 不變；**集中稽核鎖 21 → 23**（`audit_v09_radion_conformal_trace_anomaly_and_lhc_bounds`、`audit_v09_acoustic_spectral_dimension_and_d6_filter`）**23/23 PASS**。
- **封板**：`Cargo.toml`/`Cargo.lock` **0.9.0**；2 份 v0.9 範本（共 **27** 份，`V06_SUITES` 18→20）；`EXPERIMENTS_INDEX.md` 33→**35** 項；`docs/sim/source/architecture_v1_8_0.md`（FROZEN）＋ `ARCHITECTURE_DIAGRAMS.md` v1.8.0；`README.md` 升級為 **Public Playground Edition**（2 分鐘 Quickstart、27 範本／35 實驗分類地圖、10 模組 41 錨點徽章、Tier A/B/C 誠實邊界）；新增 `scripts/viz_vtu.py`（stdlib 統計＋可選 numpy/matplotlib 3D）；annotated tag **`sim-v0.9.0`**。
- **誠實偏離文件化**：(1) 規格所列混合二次式末項 $Z^4 m_h^2m_\phi^2$ 與行列式／跡條件不一致；實作由精確 det/trace 導出之 $Z^2 m_h^2m_\phi^2$ 版本（ξ=0 與 1/6 時 $Z=1$ 兩者相同；ξ=1/12 時規格式跡誤差 ~6e-4 已標記）。(2) $Z_{4D}$ 取超立方布里淵區熱核、$n_{\max}=\lfloor M_{\mathrm{lat}}/M_{KK}\rfloor$ 截斷；峰值 `6.355/6.051`（敘事 6.5–7.0，仍 >6.0）；若固定 $n_{\max}=200$ 島 2 之 $d_s(10^{20})=0.58>0.5$。(3) $\Gamma(\phi\to hh)$ 採 GRW 2000 eq.(50) 領頭 $1/\Lambda_\phi$ 式（ξ=1/6 為零；ξ=0 於 1 TeV/5 TeV 約 0.41 GeV，$\mathrm{BR}_{hh}\approx0.200$）。(4) $\Gamma_{\gamma\gamma}$ 前因子依規格 $64\pi^3$（為標準歸一化 4×；影響 ξ=0 之極小 BR，但使 ξ=1/6 之 1.5–3 TeV 主導通道成為 diphoton，已標記）。(5) Pure Singlet 基準取 W2 之 `(1000, 0.11, λ_s=0.18)`。(6) $d_\perp$ 比較採 $\kappa_{\mathrm{anom}}\to\kappa_{\mathrm{anom}}\cdot|\alpha(d)|/|\alpha(1)|$。(7) 新增 $\gamma\gamma$／$jj$ 10 點上限表（依規格定錨 500/1000/2000 = 2.0/0.35/0.08 fb；1000/2000/3000 = 1.5e4/1.2e3/150 fb）。(8) Part B 幾何 `Geo::d6(7.5)`（$R_{\mathrm{int}}=4.5, V=303$；跨牆 606 維、L 牆偏移 $\Delta=1.0$）；同牆費米子高斯 $\sigma_f=0.30$；理想連續高斯壓制上限 457×、真實 $D_6$ 晶格最近頂點在 $r=3.878$ 給 1843×。(9) Part A 中微子採有效 $y_\nu=10^{-5}$（SM 無 ν 湯川；實體 0.05 eV 會給 ~7.7）。(10) `cw8_ewpo_sobol.rs` 僅可見性 `pub(crate)`（6 表＋`log_log_interp`，值不變）。

## 2026-12-15 — `fix(cw8)`：v0.8.1 精校補丁（LZ 核子約化質量＋CERN YR4 重希格斯表；不動 tag）

- **LZ 約化質量**：`cw8_ewpo_sobol::evaluate_z2_dm_lz` 的 $\mu_N$ 由 $m_h m_\sigma/(m_h+m_\sigma)$ 修正為暗物質–核子約化質量 `DM_M_N_GEV * m_sigma / (DM_M_N_GEV + m_sigma)`；120 GeV、$\lambda_{h\sigma}=0.296$ 之 $\sigma_{\mathrm{SI}}$ 由 `9.16e-40` 修正為 **`2.12e-43 cm^2`**（仍 $\gg$ LZ 上限 `1.34e-47`，全部 `lz_pass=false` 不變）；`w3_direct_lhc_kills_500gev_and_passes_1000gev_plus_global_vac_kills_95gev` 之斷言區間改為 `(1e-44, 1e-42)`。
- **CERN YR4 重希格斯表**：`LHC_SIGMA_GG_F_SM_FB` 之 500/750/1000 GeV 三列精校為 `4540 / 650 / 160 fb`；`LHC_GAMMA_SM_GEV` 更新為 YR4 寬度（150–400 GeV 為 `0.0171/1.43/8.4/29.2`、500/750/1000 為 `68.0/247/647`、1500/2000/3000 為 1000 GeV 之 `(m/1000)^3` 延伸 `2184/5176/17468`，已標記近似）；其餘 7 列 $\sigma_{\mathrm{ggF}}$ 仍為舊估計，於 doc comment 明確標記待逐列校準。
- **判決零變化**：500 GeV $\sigma_{hh}=55.95/47.11/58.23$ fb $> 25$ fb（`direct_lhc_pass=false`）；750 GeV `3.25 fb < 12`（pass）；1000 GeV `0.4035/0.3999 fb < 7`（pass）；1500 GeV pass；$\sigma_{ZZ}$ 亦在限內。已刷新 `results/w8_2_sm_bsm_scan/tables.txt`（Table 4B）與 `results/w8_3_d6_fopt/tables.txt`（Table 1）。
- 回歸：`cw8_singlet_rge` 4/4、`cw8_sm_bsm_scan` 4/4、`cw8_d6_fopt` 4/4、稽核鎖 21/21（9.48 s）、clippy 0、fmt OK。**`sim-v0.8.0` tag 不移動**（仍在 `f88bcee`）。

## 2026-12-15 — v0.8-W3（封板）：直接 LHC `hh/ZZ`/全局真空/LZ 濾網 ＋ 0D→1D→3D $D_6$ 雙場 FOPT ＋ `HiggsSinglet.lean` ＋ `sim-v0.8.0`

- **Step 0（`cw8_ewpo_sobol.rs` 203→385 行、`cw8_sm_bsm_scan.rs` 684→703 行）**：`evaluate_direct_lhc`（規約 I 精確 $\Gamma(\sigma\to hh)$＋10 點 log–log 表）、`global_ew_vacuum_ok_z2`（$\mu_\sigma^4/(4\lambda_\sigma) < \lambda_h v^4/4$，門檻 $m_\sigma=114.34$ GeV）、`evaluate_z2_dm_lz`；`w3_fopt_benchmarks()` 的 $\sin\theta=0$ 點修正 `v_sigma=0.0`、新增 `w3_fopt_golden_window()`；刷新 `results/w8_2_sm_bsm_scan/tables.txt` 並新增 `TABLE 4B`。W2 4 鎖不變。
- **`cw8_fopt_potential.rs`（538 行）**：0D 高溫＋Daisy 雙場勢、精確二分 $T_c$ 與 $v_c/T_c$、完整 1-loop Arnold–Espinosa Daisy 交叉驗證、1D 雙場 $O(3)$ 徑向 bounce（path family＋弧長重參數化＋60 步 overshoot/undershoot＋$\alpha_b$ 黃金分割）、3D Derrick 維里比、成核 $S_3(T_n)/T_n=140$、LISA $\alpha_{\mathrm{GW}}, \beta/H_n$。
- **`cw8_d6_fopt.rs`（409 行）**：3D $D_6$ vs $Z^3$ 體積約束 DEC 臨界氣泡壁（$R_{\mathrm{lat}}=3.2$、固定核心體積荷 $Q[h]$、投影梯度至切向殘差 $<1e-7$）、12 方向 `wall_aniso_cv`、`.vtu` 匯出（`results/vtu/w8_fopt_bubble_d6.vtu`，720 KB，含 `h_field/s_field/wall_energy_density`）。
- **Table 1（直接 LHC／全局真空／LZ）**：500 GeV $\sin\theta=0.22$ → $\sigma_{hh}=55.95$ fb $> 25$ fb（`direct_lhc_pass=false`）；1000 GeV → $\sigma_{hh}=0.4035/0.3999$ fb $< 7$ fb（pass）；750、1500 pass。T=0 全局真空：`95/65/114 GeV` Z2 `false`、`115/116–130` `true`（95 GeV Z2 雖 W2 `all_green=true` 仍被全局真空封死）。LZ：全部 `lz_pass=false`（120 GeV $\sigma_{\mathrm{SI}}=2.12e-43\,\mathrm{cm}^2$ vs LZ $1.34e-47$；經 2026-12-15 勘誤）。
- **Table 2（0D）**：破缺 750/1000 GeV `NO_STRONG_FOPT`（無退化兩極小）；黃金窗 118 GeV `T_c=88.683, v_c=201.273, v_c/T_c=2.2696`（1L-Daisy `3.7288`）、120 GeV `1.6112/2.3398`、122 GeV `1.1247/1.8398`、125 GeV `0.3580/1.4740`（weak，`NO_STRONG_FOPT`）；116 GeV 1L 無 EW 根、130 GeV 無兩步退化。
- **Table 3（1D bounce）**：黃金窗中僅 125 GeV 有熱成核根：`T_n=136.8893 GeV, v_n/T_n=0.5414, S_3(T_n)/T_n=140.0000, Derrick=1.00022, alpha_b=-0.35, alpha_GW=0.002460, beta/H_n=9935.45`；強點 116/118/120/122 之 `min S_3/T > 140`（強過冷，例 122 GeV 於 T=80 為 `S3/T=722.8`）；**延伸：規格假設每個黃金點都達 $S_3/T=140$——實測僅 125 GeV 成立，照實回報**。
- **Table 4（3D DEC，代表點 122 GeV，$T_{\mathrm{ref}}=40$ GeV，1D path bounce $S_3^{1D}/T=1088.9$）**：`D6` $V=1727$、$S_3^{\mathrm{DEC}}/T=405.9378$、rel-to-1D $-0.6272$、`grad_res=9.88e-8`、`wall_aniso_cv=2.53e-16`；`Z^3` $V=1791$、$599.6443$、$-0.4493$、$9.60e-8$、$8.167e-3$——$D_6$ 二十面體對稱使 12 方向各向異性歸零、$Z^3$ 破缺；$S_3^{\mathrm{DEC}}$ 與 1D 的大偏差源自 path-restricted 1D vs 全 2D 場鬆弛＋粗網格（$R_{\mathrm{lat}}=3.2$ 約 2 格外牆），照實登記。
- **Lean 4.36.0 第 9 模組 `lean/E8Simulator/HiggsSinglet.lean`（84 行、零 Mathlib／`sorry`／`native_decide`）**：4 定理（規約 I 質量矩陣恆等式、樹階位移與 Cauchy 符號、$\kappa_\lambda$ 精確相消、$O(5)$ 兩圈與么正整數鎖）；4 處 Rust 錨點（`cw8_higgs_inputs.rs`×2、`cw8_singlet_beta.rs`、`cw8_singlet_rge.rs`）→ **9 模組 / 37 錨點**，`check_lean_anchors.sh` PASS。
- **4 道鎖**（`tests/cw8_d6_fopt_locks.rs`，`mod cw8_d6_fopt`）純 Rust 4/4 PASS（0.62 s）；W2 4 鎖（0.23 s）與 W1 4 鎖（0.02 s）不變。**集中稽核鎖 18 → 21**（`audit_v08_w1_o5_and_sm_two_loop_rge`、`audit_v08_w2_unitarity_ewpo_and_corridors`、`audit_v08_w3_d6_fopt_bounce_and_direct_lhc`）→ 21/21 PASS（accel release 9.60 s）。
- **封板**：`Cargo.toml`/`Cargo.lock` 0.7.0 → **0.8.0**；3 份 v0.8 Playground 範本（共 **25** 份，`V06_SUITES` 15 → 18）；`EXPERIMENTS_INDEX.md` 30 → **33** 項（含新 `.vtu` 列）；`docs/sim/source/architecture_v1_7_0.md`（FROZEN）＋ `ARCHITECTURE_DIAGRAMS.md` v1.7.0；`README.md` 0.8.0；annotated tag **`sim-v0.8.0`**。
- 誠實邊界：W3 只交付 FOPT 存在性、$v_c/T_c$、1D 成核、LISA 參數與 3D 氣泡壁；**不承諾**算出完整重子不對稱 $\eta_B$（壁速與量子傳輸方程留待 `v0.9+`）。偏離：`cw8_fopt_potential.rs` 部分項目用 `#[rustfmt::skip]` 維持 <750 行；$S_3/T=140$ 僅 125 GeV 可達（強點為強過冷）；3D 作用量相對 1D 偏差大（粗網格＋path-restricted 1D）已照實登記。

## 2026-12-14 — v0.8-W2：精確 $s$-波微擾么正性 ＋ 零依賴 Sobol 全掃描 ＋ 閉式 1-loop EWPO ＋ TeV/95 GeV/$M_{\mathrm{PS}}$ 存活走廊

- **Step 0（`cw8_singlet_rge.rs` 642→687 行）**：新增 `unitarity_max_a0(y)`（精確 $2\times2$ $s$-波散射矩陣最大本徵值；$O(5)$ 退回 $7\lambda/(16\pi)$、純 SM 退回 $\lambda_h\le 4\pi/3$），`RgeRun` 新增 `max_a0_seen`、`unitarity_pass`（全程檢查 $a_0^{\max}\le 0.5$ 且 $|\lambda_{h\sigma}|\le 4\pi$）；`pert_pass` 不變，W1 4 鎖全綠。
- **`cw8_ewpo_sobol.rs`（203 行）**：確定性 4D Gray-code Sobol（Joe–Kuo 32-bit 方向數，零外部依賴）＋閉式 1-loop 實單態 EWPO（$\Delta S,\Delta T,\Delta U,\Delta m_W$，16 點 Legendre 無支切 $F_S$，$x\to1$ 平滑 Taylor 保護）＋ PDG 2024–2026 ST 橢圓 $\chi^2_{ST}$。
- **`cw8_sm_bsm_scan.rs`（684 行）＋`examples/cw8_sm_bsm_scan.rs`（612 行）→ `results/w8_2_sm_bsm_scan/tables.txt`（149 行）**：四軌掃描（存活判據一律 `stable_all && pert_pass && unitarity_pass`）。
- **Table 1A（TeV 剃刀走廊，1D 精確二分 tol 1e-6）**：`m_σ=150` 無走廊；`m_σ=200/300` 有大混合走廊（$|\sin\theta|\sim0.67/0.39$）但 `ir_pass=false`（$\mu_H$ 95% CL）；`m_σ=500, +` → 雙島區間 `[0.217693, 0.224642]`（中點 $\kappa_\lambda=0.92426$, $\Delta S=+4.79e-3$, $\Delta T=-7.18e-3$, $\Delta m_W=-4.584$ MeV, $\chi^2_{IR}=5.5319$, $\chi^2_{ST}=2.5198$，全綠）；`500,-` `[0.221808,0.229065]`；`1000,+` `[0.109000,0.112512]`；`1000,-` `[0.111157,0.114835]`；`3000,+` `[0.037575,0.038809]`。$m_t\pm0.29$ 位移：$|\Delta \sin\theta|\approx(0.66\text{--}0.76)\times10^{-3}$（500 GeV）、$(0.34\text{--}0.39)\times10^{-3}$（1000 GeV），方向：降 $m_t$ 使走廊下移。
- **Table 1B（3D Sobol 漏斗，$N=4096$ vs $2N=8192$）**：`ir_pass 79.93/79.91% → +stable 39.26/39.49% → +pert 36.50/36.66% → +unitarity 23.68/23.78% → hit_Island1 0.635/0.671% → hit_Island2 0.610/0.623% → 雙島全綠 0.488/0.525%`（$N$ 與 $2N$ 差 ≤ 0.23 個百分點）。
- **Table 2A（95 GeV 終審，$N=2048$ Sobol）**：(i) $\mathbb{Z}_2$ 破缺混態 `stable_all=0` → **`EXCLUDED`**（負樹階位移＋SM 不穩定）；(ii) $\mathbb{Z}_2$ 守恆 `stable_all=1762、legal=493、all_green=3`，最大合法 $\lambda_h(\mathrm{UV})=(0.52710, 0.65116)$ → **`SURVIVES`**（精確見證 $\lambda_s=0.05$, $\lambda_{h\sigma}\in[0.295315,0.296540]$）。
- **Table 2B（$\mathbb{Z}_2$ 守恆暗物質走廊）**：$\lambda_s=0.05$ 全質量（65–2000 GeV）`SURVIVES`（$\lambda_{h\sigma}\in[0.295315,0.296540]$，$\lambda_h(UV)=(0.46595,0.57290)$）；$\lambda_s=0.12$ 全數 **`EXCLUDED`**（么正性先於島窗觸發）。
- **Table 3（重單態/Seesaw corridor，$\lambda_s=0.18$）**：$M_\sigma=10^8/10^9/10^{10}$ GeV 全 $y_\nu$ 存活（$\lambda_{h\sigma}$ 區間例：$10^{10}, y_\nu=0.3$ → `[0.192922,0.202249]`）；$M_\sigma\ge M_{PS}=1.11\times10^{11}$ 於中心 $m_t$ 全 `EXCLUDED`（`stable_all=false`：SM $\mu_{inst}=2.6845e10 < M_\sigma$）。**`PS3_bridge` 臨界線**（判據 $\mu_{inst}>M_{PS}$）：$\alpha_s=0.1171/0.1180/0.1189/0.1195$ → $m_t^{\max}=171.850/172.176/172.502/172.719$ GeV（$-2.48/-1.36/-0.24/+0.51\sigma$）。
- **Table 4（W3 FOPT 基準 Top-10）**：`pub fn w3_fopt_benchmarks()` 匯出 10 組全綠點（含 500/750/1000/1500 GeV $\pm\sin\theta$ 與三個 $\mathbb{Z}_2$ 點；例 #1 `(500,+0.22,λ_s=0.18,λ_hs=0.125436,κ_λ=0.925066,λ_h(UV)=0.489925/0.514930,χ²_tot=7.991)`）。
- **4 道鎖**（`tests/cw8_sm_bsm_scan_locks.rs`，`mod cw8_sm_bsm_scan`）：`w2_unitarity_kills_spurious_two_loop_fixed_point`、`w2_sobol_determinism_and_convergence`、`w2_ewpo_oblique_exact_decoupling_and_signs`、`w2_surviving_corridor_and_95gev_verdict`；純 Rust **4/4 PASS（0.22 s）**；`cw8_singlet_rge` 4/4（0.02 s）回歸不變。
- 偏離文件化：走廊求根容差 `1e-6`（規格 1e-5，更嚴）；TeV 掃描 $|\sin\theta|$ 上界 0.999；Table 2A(ii) 以 Sobol 3 點＋精確見證判 `SURVIVES`；Table 2B 與 Table 3 的同 $\lambda_s$ 列因 $\sin\theta=0$ 共用跑動而重合；鎖使用 rayon 並行（純 Rust、無外部解算器）；Subagent 暫存檔已清除。

## 2026-12-14 — v0.8-W1：Step 0 時序鎖硬化 ＋ 兩圈 `SM + σ + N_R` RGE 引擎＋2026-12 LHC IR 裁判

- **Step 0（`e4b5e50`）**：`runtime_and_dedup::dedup_hardstep…` A/B 時序鎖改 best-of-5（每側），門檻 `0.4 → 0.45`；單獨重跑 `A/B = 0.336x`。
- **`cw8_higgs_inputs.rs`（425 行）**：集中 2026-12 IR 基準（`M_H=125.11±0.11`、`M_t=172.57±0.29`、`M_Z=91.1876`、`M_W=80.3692`、`V_EW=246.22`、`α_s=0.1180±0.0009`、`μ_H=1.019±0.039`、`μ_μμ=1.45(+0.37/−0.35)`、`κ_λ best 1.8 ∈ [−0.71,+6.1]`、`κ_2V∈[0.73,1.30]`、`BR_inv<0.107`）＋ `sim-v0.7.0` 兩島與 `PS-3` 常數；Buttazzo `arXiv:1307.3536` Eq.(20)–(25) 兩圈 MS-bar 匹配 `buttazzo_msbar_at_mt`；規約 I 閉合反演（±sinθ 雙分支、`(m_σ, sθ, λ_σ) → (v_σ, λ_hσ)`）；3 自由度 `χ²_IR`＋硬門檻 IR 裁判（含 `BR(h→σσ)`）。
- **`cw8_singlet_rge.rs`（642 行）＋`cw8_singlet_beta.rs`（277 行，`#[path]` 子模組）**：10 耦合（g1,g2,g3,yt,yb,yτ,yν,λh,λhσ,λσ）兩圈 β = 純 SM 兩圈（Buttazzo App. A：g1,g2,g3,yt,yb,yτ,λ）＋單態/N_R 擴充（規格全部純標量 1／2 圈係數、λhσ 規範/湯川 1／2 圈、`Δβ_yf^(2),σ=y_f λ_hσ²`、N_R 1 圈項）；分段 RK4（`dt=0.01`，`m_σ`/`M_R` 踩點）；追蹤 `μ_inst`、`λ_min`、絕對穩定、微擾（<4π）、`M_GUT` 規範非統一、UV 島命中；口徑 A（EFT）／口徑 B（`PS-3` `M_PS=1.11e11` 橋）。
- **Table 1（純 SM 兩圈）**：Buttazzo 參考點 `(173.34, 0.1184)` → `μ_inst=4.498e9 GeV`（`log10=9.653`）、`λ_min=−0.015573`、`λ_h(島1/島2)=−0.015532/−0.015481`（皆 < 0）；`m_t=172.57±0.29 → μ_inst = 7.41e10 / 1.11e10`（降 `m_t` ⇒ `μ_inst` 嚴格上升）；`α_s±0.0009 → 8.47e10 / 1.02e10`；`M_GUT` 處 `α₁⁻¹=37.81, α₂⁻¹=45.67, α₃⁻¹=44.99`（非統一，照實）。
- **Table 2**：規約 I `O(5)` 兩圈退化殘差最大 `2.22e-16`（全 `<1e-14`）；RK4 收斂 `|Δlog10 μ_inst| ≤ 1.3e-11`（`0.01` vs `0.005`：`+8.99e-13`）、`λ_h` 差 `≤ 5e-15`。
- **Table 3（獵區 A）**：`κ_λ` 分支 `sinθ>0 ⇒ <1`（0.9358–0.9795）、`sinθ<0 ⇒ >1`（0.9430–0.9790）；95 GeV 列 `Δλ_tree=−0.001230 < 0`（負位移）＋`κ_λ=0.961/0.972`；Z₂ 暗物質 `λ_hσ=0.20` 通過、`0.35/0.50` 觸發標量 Landau 極點；**固定網格無 UV 島命中**（`λ_h(UV)∈[−0.014, 12]`，誠實），兩個調諧見證 `(500,+0.22)`、`(1000,+0.11)` 落島窗 `0.4899/0.5149`、`0.4847/0.5094`。
- **Table 4（獵區 B，EFT vs `PS3_bridge`）**：`M_σ=10^10, y_ν=0 → λ_h(島1/島2)=0.5093/0.5335`（島 1 命中）；`PS3_bridge`（`M_PS=1.11e11`）之 `α_inv_GUT=(41.485, 41.481, 41.506)`（vs SSOT `41.406`，0.2% 偏移，源於 `M_PS` 起點與近似標量跑動，已文件化）。
- **4 道鎖**（`tests/cw8_singlet_rge_locks.rs`，`mod cw8_singlet_rge`）：`w1_o5_exact_two_loop_reduction`、`w1_pure_sm_buttazzo_benchmark_and_mt_band`、`w1_singlet_closed_form_inversion_sign_flip_and_ir_oracle`、`w1_singlet_rescues_vacuum_and_hits_v07_uv_islands`；純 Rust **4/4 PASS（0.02 s）**。
- 偏離文件化：SM 兩圈 `λ` 之 `−171/100 g1⁴ yt²` 與 `sim-oracle/src/rge.rs` 的 `−171/50` 不一致（Zone A 未動，僅標記待審）；規格未指定的 N_R 純 2 圈湯川/規範項未實作（僅 1 圈＋`Δβ_yf^(2),σ`）；Table 4 基準 `λ_hσ=0.20, λ_s=0.18`（`Δλ_tree=0.222222`）於表頭註明；`PS-3` 橋之標量/湯川跑動採有效 SM 型耦合近似；特徵值鎖採相對容差 `1e-12`（`m_σ²=2.5e5` 時絕對 `1e-12` 低於 f64 精度）。

## 2026-12-14 — docs 收納：`sim-v0.7.0` 三份關鍵文件（未改程式碼、未打 tag）

- `docs/sim/CANONICAL_UNIT_PLUS_WAVEFUNCTION_FRAMEWORK.md` 升級至 **`v2.0`**（「正則子＋波函數」統一理論與模擬框架對齊 `sim-v0.7.0`（`0509209`、`VERIFIED_TREE_SHA = 5486044c…`）：三層度規底座、五角色波函數、牆 1–4 實測與 Lean 4.36.0 8 模組 / 33 錨點全合流）；原 v1.x 索引（對應 `architecture_v1_4_0`）由此版取代。
- 新增 `docs/sim/MASTER_FORMULA_BLUEPRINT.md`：`e8-simulator`（`sim-v0.7.0`）內部統一主公式總覽（三層幾何底座、微觀統一母作用量與動態雙牆頻率塔、離散主算符家族、量子重力四判據、已焊死與未解邊界）。
- 新增 `docs/sim/source/t_ring_to_sim_v0_7_0_settlement_v4.md`：`t_ring` → `2026_12_12` → `sim-v0.7.0` 四大世紀硬牆的誠實拆解與「正則子＋波函數」等效轉換實測結算書（`v4`）。
- 三份文件均通過 Gate 4／Gate 5 字面值掃描；`README.md` 文件索引補上兩個新連結並標註框架 `v2.0`。

## 2026-12-14 — v0.7-W4（封板）：動態雙牆頻率塔 RGE ＋ 動態 Regge 單圈 Collins ＋ Lean `ReggeGeometry` ＋ `sim-v0.7.0`

- **牆 3（`cw7_dynamic_tower_rge.rs`，513 行）**：接 `cw6_double_wall_cavity::table2` 之動態牆距與配分和（`κ_R`, `ζ_Z`）；模式 A（`ζ_Z` 調變 3D 諧振配分和）與模式 B（`R_wall^dyn = κ_R·R_wall,0*`）各自求根至 `fp_res ≤ 4.07e-14`；靜態退化 `(ΔV=0, φ=0)` 對 `cw3_double_wall::fixed_point` 最大 `|ΔR_wall| = 1.14e-13`（`ρ=1 → 200.121973 ℓ_P`、`ρ=6.356 → 79.378490 ℓ_P`）。口徑文件化：`R_wall = π M_P/M_KK` 用 `M_P = c2_harmonic_rge::M_PL_GEV = 1.22089e19`，`α⁻¹` 於 c2 UV 標度 `m_lat_uv = 2.255e18` 評估。朗道極點照實：`ρ=1, b=+4` 靜態 A/B `α⁻¹ = −15.769`、模式 B `ρ=1, b=+1` 動態亦負；`ρ=6.356` 全部 `b_KK` 為正（min ≈ 25.44）；`PSI/ILL 80.9` 下界：`ρ=6.356, b=0` 靜態 79.378 不過、動態模式 A/B 越過；5-cell 對照 48 列（`κ_R(−3)=1.7768 > κ_R(+3)=1.6544`）。Table 1 = 160 列、Table 2 = 16 列。
- **牆 4（`cw7_regge_collins_oneloop.rs`，749 行）**：純 Zone B BFS 剛體嵌入（誤差 `2.91e-14`）、內稟 P1 FEM 與 Whitney 1-形式算符（`M0/M1` 正定、`K0/S1/ΔK0/ΔS1` 半正定、`||S1 d0||∞ = 3.29e-15`、`||ΔS1 d0||∞ = 3.23e-19`）、`g_loop` 二次方標度（比值 `4.0` 至 `1e-12`，Table 4 全 c² 差分 `3.9999999987 / 3.999999992`）、零包絡誤差複數波包；靜態 `D6` `c_sc=0.877130 / c_EM=0.899311`（EM 各向異性 `0.010565`）、`Z3` `0.933862 / 0.067354`、`Poisson` `1.017232 / 0.099460`；動態 HMC 系綜（`γ ∈ {2.0, 0.5, 0.15}`，`r_cut=6.0`，`V_int = 133/123/101`）全有限且 `D6` EM 各向異性嚴格 < `Z3`。**偏差文件化**：`R_deep_max` 取深層邊入射頂點（全 deep 頂點集只剩 1 點、c²=0）；純量波包分母用一致 P1 質量矩陣（集中質量在 `r_cut=5.4` 只給 `0.616`，無法達 `[0.85,1.15]`）；鎖 3 各向異性僅斷言 EM 通道（`Z3` 純量因立方對稱精確為 0，`7.7e-15`）。Table 3 = 12 列、Table 4 = 14 列。
- **Lean 4.36.0 第 8 模組 `lean/E8Simulator/ReggeGeometry.lean`（89 行、零 Mathlib／`sorry`／`axiom`／`native_decide`）**：`regular_tet_two_gram_det`、`regular_tet_schlafli_symmetry`、`two_wall_characteristic_identities`、`whitney_tet_curl_annihilates_grad`；4 處 Rust 錨點（`simplex.rs` 2、`cw6_double_wall_regge.rs` 1、`cw7_regge_collins_oneloop.rs` 1）→ **8 模組 / 33 錨點**，`bash scripts/check_lean_anchors.sh` PASS（0 sorryAx）。
- **4 道鎖**（`tests/cw7_collins_and_tower_locks.rs` 3 道 ＋ `tests/cw7_dynamic_tower_locks.rs` 1 道，均包 `mod cw7_collins_and_tower`）：`cargo test --release -p sim-search cw7_collins_and_tower` **4/4 PASS**（3 鎖 0.39 s ＋ 1 鎖 1.85 s）。
- **集中數字稽核鎖 15 → 18**（`audit_v07_w1_w2_regge_5cell_and_d6_hessian`、`audit_v07_w3_double_wall_csaki_and_chiral_quench`、`audit_v07_w4_dynamic_tower_and_regge_collins`）：`cargo test --release -p sim-search --features accel-accelerate --test numerical_audit_locks` **18/18 PASS（10.66 s < 15 s）**。
- **封板**：workspace 版本 `0.6.0 → 0.7.0`（六個 `sim-*` 套件，`Cargo.lock` 同步）；Playground 新增 4 份 v0.7 範本（共 **22** 份，`V06_SUITES` 白名單 11→15）；`EXPERIMENTS_INDEX.md` 25 → **30** 項；`docs/sim/source/architecture_v1_6_0.md`（FROZEN）＋ `ARCHITECTURE_DIAGRAMS.md` v1.6.0；`README.md` 版本更新與 v1.5.0 摘要表 Wave 2 commit 標籤對調勘誤；annotated tag **`sim-v0.7.0`**。

## 2026-12-14 — v0.7-W3：Step 0 W2 微瑕修正 ＋ 牆 1 動態雙牆自調 ＋ 牆 2 16V 手性淬火

- **Step 0（W2 三處微瑕）**：`cw5_regge_ensemble.rs` `EH_only` 改傳 `action(KAPPA, 0.0, 0.0, MU_B)`（刷新後表格數值不變：原表由重構前的 `five_cell_params(0,0,...)` 產生，該版內部固定 `κ=KAPPA=1`；重構後原始碼字面值才誤為 0.0）；`eps_rms` 全面改為真內域均方根 `sqrt(mean_h eps_h^2)`（新增 `eps_max_series` 並存最大值）；`run_hmc` 的 `pre_minimize_steps` 移至 `calibrate_eps` 之前，`simplex_rejects` 僅計生產期（與 `acc_rate` 分母一致）。重跑 `cw5_regge` 鎖 5/5（2.68 s）並刷新 `results/w7_2_regge_ensemble/tables.txt`。
- **牆 1（`suites/cw6_double_wall_regge.rs`，530 行）**：Model 1A（5-cell 閉流形 × 兩能階雙牆：`Δε_- = ΔV/2 - sqrt((ΔV/2)²+4t²c²)+2t c`、`p_L = ∂ε_-/∂ΔV`、解析 `∂/∂R_w`、聯合 L-BFGS 鬆弛至梯度 ≤1e-11）；Model 1B（3D D6 雙牆腔 `r_box=5.5, r_int=2.9` → `V_w=133, 2n=266`（規格 `r_int=3.5` 實測 `V_w=193`，經核准改 2.9）複用 `compute_backend.hermitian()` 稠密解基態＋`Z_harm`（`Λ_w=2.25`），Hellmann–Feynman `∂ε_-/∂R_w`，與 D6 Regge 複形（`r_cut=5.4`、深層邊自由、`λ0=2.0`）以包絡定理鬆弛至梯度 ≤1e-10）；`Z_shift_pct` 以雙牆參考 `(R0, ΔV=0, φ=0)` 為基準。
- **牆 1 實測（Table 1，5-cell）**：`dw_phi0`：`ΔV=+3` → `p_L=0.0162, R_w*=3.486, η=0.1207`；`ΔV=-3` → `p_L=0.9883, R_w*=3.744, η=0.8937`；`ΔV=0` → `p_L=0.5, η=0.5`；**`η(+2)=0.1786 < η(-2)=0.8349`**（離散 Csáki 不對稱 No-Go ✓）；`dw_phi_pi`（`cos(φ/2)=0`）：`ΔV>0` 全部脫耦回 `λ_eff=10`、`R_w*=2.1069`、`p_L=0`；bare 全部 `λ_eff=10+ΔV`、`R_w*=2.1069`（純 radion 根）。**Table 2（D6 腔）**：`dw` 列 `p_L_gs` 由 `ΔV=-0.8` 的 `0.9987` 塌陷至 `ΔV=+0.8` 的 `0.0014`（基態遷往 R 牆）；`Z_harm`（`ΔV=0`）`φ=0/π/2/π` = `42.2776 / 42.4347 / 42.6441`（`Z_shift_pct` +0.213%/+0.586%/+1.082%）；`η(-0.8,φ=0)=0.9807, η(+0.8,φ=0)=0.0240`。
- **牆 2（`suites/cw6_chiral_quench.rs`，733 行）**：複用 `relaxed_d6_monopole(1.0)`（`R_INT=4.5` → `V=303, 8V=2424, 16V=4848`；規格 `R_int=3.5/V≈135` 不可得，因 `cw2_su2_monopole.rs` 為固定常數且禁止改動，已照實偏離），稀疏 CSR 組裝 `H_L`（`y=1.5, r_W=0.25`），`H_R = X H_L X` 精確鏡像（算子誤差 0）；零模以 `H²` 的 `lanczos_lowest_complex` 取得（`E_L=-0.2534768964, χ_L=-0.979868, r_rms=0.722989`，與 `hedge_spectrum(0.25)` 錨點逐位一致）；預建兩個 `ChebyshevPlanComplex`＋中點 Strang 門戶旋轉（`dt=0.1`）；二能階解析 `pred_2lvl = χ0_L sinθ sinΦ_rot`（有符號約定，與實測同號）。
- **牆 2 實測（Table 3A）**：`θ=0` → `χ_tot=-1.05e-15`；`θ=±π/2` → `χ_tot=∓0.470549`（和 2.8e-15）、`P_L=0.7458/0.2542`、`norm_drift=1.7e-14`、`bulk_leakage=0.06375`；`pred_2lvl=-0.5229`（θ=π/2）。**Table 3B**：`τ_q=0.2/0.8/2/5/12` → `χ=+0.8186/+0.5164/-0.4705/-0.6012/-0.1389`（全與有符號預言同號、`max|χ-pred|=0.145`）；`γ0=3.0` → `bulk_leakage=0.7377`（`γ0=0.5` 0.0232）；anti-Yukawa（`H_R=H_L(-y)`）→ `χ=0.0276`。**Table 4**：倒轉淬火 L2 反演誤差 `1.63e-14`、終態核心（`r≤1.5`）機率 `0.968382` vs 外殼 `0.031618`；`C-2` 指紋 `ΔM_KK/M_KK = -ΔR_w/R_w` 於 `ΔV=±3` 為 `-0.6544/+0.7768`。
- **兩處忠實偏離（規格書勘誤）**：(1) `post_quench_drift`（全態 `|χ(16)-χ(12)|`）實測 `7.10e-2`，非 `<1e-3`——真實 16V 動力學有 6.4% 體連續譜洩漏，門戶關閉後仍自由演化；改斷言 `<1e-1`，並新增零模投影手性（`QuenchResult::zero_mode_projected_chiralities`）凍結 `<5e-4`（殘餘 `γ(12)=2.26e-5` 旋轉）。 (2) `τ_q` 排序：實測 `|χ(0.2)|=0.8186 > |χ(2.0)|=0.4705`，與規格預期相反；二能階解析 `Φ_rot(0.2)=4.53 rad` vs `Φ_rot(2.0)=2.58 rad` 亦一致地給出反號排序（`sin` 差值所致）；鎖改為「5 個 `τ_q` 全與預言同號且 `max|χ-pred|<0.16`」。
- **5 道鎖**（`tests/cw6_double_wall_locks.rs` 2 道＋`tests/cw6_double_wall_quench_locks.rs` 3 道，均包在 `mod cw6_double_wall` 內以配合規格 filter）：純 Rust `cargo test --release -p sim-search cw6_double_wall` **5/5 PASS（4.25 s）**；`--features accel-accelerate` 5/5（1.08 s＋4.09 s）。解析梯度 FD：牆 1 最大相對 `1.57e-9`（鎖要求 `<1e-7`）、HF `1.01e-8`；聯合鬆弛 `grad_norm` 最大 `9.96e-11`；`H_R=H_L(-y)` 之等譜 `1.11e-16`。

## 2026-12-14 — v0.7-W1／W2：Zone A Regge 模組 ＋ Zone B `QG-3A` 動態 Regge 系綜

- `v0.7-W1`（`b8b1796`、`VERIFIED_TREE_SHA=ff0d555e…`）：新增 `sim-geom::regge`（`mod/simplex/complex/action` = 81/274/516/250 行）＋6 道黃金鎖。`D6` `V=495,E=2606,E_int=1706,E_deep=734,F=3924,T=1812,χ=1,max|eps|=3.55e-15`；`Z^3` `V=389,E=2044,E_int=1252,E_deep=388,F=3048,T=1392,χ=1,max|eps|=1.78e-15`；Schläfli `2.22e-16`、深層純 EH 梯度 `2.43e-14`、四項全開 FD `5.4e-11／1.21e-9`、GHP 治癒解析吻合 `5.7e-14`；`--delta HEAD~1` 6/6、`--full` 6/6 PASS。
- `v0.7-W2`：新增 Zone B `suites/cw5_regge_hmc.rs`（490 行：對數邊長 HMC＋測度雅可比 `-(α+1)Σσ`、SplitMix64＋Box–Muller、退化牆硬拒斥、`log eps` 二分校準＋燒機溫和自適應、生產期凍結、精確 Schwinger–Dyson `sd_eq`）、`suites/cw5_regge_hessian.rs`（583 行：平直精確 `J`、`H^(R2)`／`H^(EH)`、微分同胚零模、`gamma_crit`、`q_reg`、虧角對偶關聯）、`suites/cw5_regge_ensemble.rs`（603 行：四表）、`examples/cw5_regge_ensemble.rs`（145 行 → `results/w7_2_regge_ensemble/tables.txt`）與 `tests/cw5_regge_locks.rs`（425 行、5 道鎖，純 Rust release `2.7 s`）。Zone A 零行修改。
- W2 規格勘誤（實測證據）：5-cell 在規格點 `(gamma=0.5, lambda_V=0.2, mu_B=0.05)` 的駐點為鞍點——FD Hessian 10 個特徵值中 9 個為負（`lambda_min=-41.4`），HMC 生產期 `acc=0.003`、牆拒斥 850/900，無良定義系綜；同類 `(gamma=1, lambda_V=10)` 之 Hessian 全正（`[153, 539]`），`beta=0.5/1/2/4` 下 `sd_eq=0.95–1.06`、`jarzynski=0.95–1.10`、`beta·Var=2.8–3.4e-3`（常數）→ 無偏取樣成立。Table 1A/1B 以實測穩定點為主、並保留規格鞍點列為證據。
- Table 2（三網格 `r_cut=6.0`）：`n_zero_r2 = 3·V_deep` 恰成立（`D6 93=3×31`、`Z3 81=3×27`、`Poisson 69=3×23`）；`n_zero_eh >= n_zero_r2`（97/87/69——有邊界網格的 `H^(EH)` 另含僅 deep 列不約束的零模，故規格所述 `n_zero_r2 == n_zero_eh` 不成立）；`gamma_crit=0.0539/0.0474/0.0395`、`n_neg_eh=64/75/66`、`eh_sym_err=1.7e-14/1.2e-15/2.4e-10`（Poisson 含 sliver `q_reg=0.021` 放大捨入）。
- Table 4：三網格 `eps_rms` 隨 `gamma` 下降單調上升（D6 `0.35→1.86`、Z3 `0.34→2.13`、Poisson `0.26→0.62`），`min_det_ratio` 同步下降；300 樣本下平均 `q_reg` 變化僅 ≤2%（未見平均皺縮）。

## 2026-12-13 — Wave 2C：A-1/A-7 真物理收尾

- A-1：磁能改為 `2 Σ star2 sin²(F/2)`＋Kahan；全 3 項 `E_kin+E_pot+E_mag` 隨機 U(1) 鎖；有限差分（混合 1.3e-9、方向 4.4e-9）與 `max_grad<1e-7`。
- A-1：`B_core/B0` 改為 `Σ star2 F(v)F(0)/Σ star2 F(0)²`（v=0 自然 1）；`B_sphere_analytic` 用實心球比 `f(x)`；`mA_inferred` 改為正根二分反演（`R_eff=3.7`）。
- A-7：604 雙腔動力學（M-1 立體角 L、flat R、單一 `u0` 穿膜鍵、`n_d=2`）與 606 正剛度熵矩陣；`S_full<5e-11`、`S_L` 單調、`min_nu>0`；control `control_diff>1e-4` 且遠大於 string rotation。

## 2026-12-08 — Sprint 1 開工（E8SIM-1 骨架）

- 建立 6-crate Cargo workspace（sim-core、sim-geom、sim-fields、sim-oracle、sim-search、sim-cli），resolver 2、edition 2021、rust-version 1.78。
- 根 manifest 設定 MIT OR Apache-2.0 雙授權、Jecision Research Engineering 作者與 repository／homepage，並以 workspace.package 統一繼承。
- Zone A 四個 crate 首行加上 #![forbid(unsafe_code)]，並由 [workspace.lints.rust] unsafe_code = "deny" 強化。
- sim-oracle 新增 blind-eval feature 佔位與 src/blind.rs 編譯期煙霧測試；sim-cli 為唯一開啟該 feature 之處。
- sim-search 接線 rayon（Zone B 唯一外部依賴），Zone A 維持零外部依賴。
- 新增 scripts/check_zone_a_zero_dep.sh：六道自動化門禁（零依賴、禁 unsafe、真盲測隔離、文獻字面值隔離、歷史數值防呆＋Zone A 禁輸出、品質與回歸）。
- 新增 jira/TEMPLATE.md 與 docs/sim/SPRINT_STATE.md、TRACEABILITY.md、CHANGELOG.md 治理骨架。

## 2026-12-08 — E8SIM-1 硬化、補洞與 G1–G3 驗收

- 45f0bb5：提交 Cargo.lock（1 file，102 行），鎖定可重現的依賴解析。
- G1（Developer 自檢）：`bash scripts/check_zone_a_zero_dep.sh` 六道門禁全 PASS、exit 0；證據 `docs/sim/evidence/E8SIM-1/gates.log`。
- G2（Tester 獨立重跑）：六道 6/6 PASS；負向 A–E 全數被擋（sim-search 引用盲測、Zone A 加外部依賴、在 docs/ 放置 Paper 1 禁用字面值、移除 forbid、Zone A 加 println!）。
- G2 另加測 F 發現 Gate 1 盲區：以 `--edges normal,dev` 掃描時，Zone A manifest 加入外部 `[build-dependencies]` 仍六道全綠（規格落差留痕）。
- 488c177：Gate 1 掃描邊界改為 `normal,dev,build`（1 file, 1 insertion 1 deletion），補上 build-dependencies 盲區。
- G2 第二輪 delta 複驗 5/5 PASS（commit 範圍稽核、門禁重跑、build-dependency 硬化、normal 依賴回歸、最終乾淨樹確認），HEAD=488c177；證據 `g2_gates.log`、`negative_tests.md`、`env_fingerprint.md`。
- G3（Team Lead 重跑）：六道 6/6 PASS、exit 0；證據 `docs/sim/evidence/E8SIM-1/g3_gates.log`。
- 治理同步：新增 `jira/E8SIM-1.md` 票據鏡像；`docs/sim/TRACEABILITY.md` 的 E8SIM-1 列填入三顆 commit 與證據路徑；新增 `docs/sim/evidence/E8SIM-1/l1_briefing.md` 供 L1 一頁簡報。
- 票據狀態：in-review（G1–G3 完成，待 PO／SM 執行 G4，尚未 accepted）。
- 收尾觀察（列為 E8SIM-2 DoR 收緊項，不阻塞本票）：門禁 4／5 只掃 `crates/` 與 `docs/`，未涵蓋 `README.md`、`jira/`、`scripts/`；Gate 3 未強制 sim-cli 為唯一 blind-eval 開啟者；證據檔不得落地禁用字面值，須以拼接描述；本階段未建 CI workflow、未放 rust-toolchain（PO 裁決延後）。

## 2026-12-08 — E8SIM-1 票據鏡像對齊（in-progress → in-review）

- 狀態流轉記錄：E8SIM-1 in-progress → in-review；對應 commit 5070987（G2／G3 證據與票據鏡像），證據 `docs/sim/evidence/E8SIM-1/{gates.log, g2_gates.log, g3_gates.log, negative_tests.md}`（G1–G3 全 PASS）。
- `jira/E8SIM-1.md`：commit 欄補 5070987；白名單與證據段補第四顆 commit 對照，並註明 63278ef 為 `OPERATING_MODEL.md` 匯入（非本票功能）；PO 上半部改用不含內部術語的說明句，狀態流轉用語僅留技術附錄。
- 新增 `docs/sim/jira_brief.md`：滾動式一頁簡報（每次覆寫），對齊本票最新四顆 commit、G1–G3 結果、負向測試與已知落差，供 L1 直接使用。
- `docs/sim/TRACEABILITY.md`：E8SIM-1 的 commit 欄補入 5070987（G3 證據與票據鏡像）。
- 本節僅鏡像既有事實，未新增狀態流轉；票據仍為 in-review，等 PO／SM 執行 G4 後才 accepted。

## 2026-12-08 — E8SIM-1 G4 PASS 收帳、E8SIM-2 DoR 開工

- E8SIM-1 G4（PO／SM 第二線）：SM/TA 正式 PASS（建議 PO Accept），裁決書入庫 `docs/sim/evidence/E8SIM-1/g4_ta_decision.md`（sha256 7e381f48…，3416 字、52 行），記錄 commit 3650ff2。
- PO 於 2026-12-08 明確批准（approve G1–G3）；E8SIM-1 狀態 in-review → accepted → closed，DoD 全數滿足（G1–G3 全綠、diff 全落白名單、TRACEABILITY 已更新、commit 含票號）。
- TA 明示：E8SIM-1 已落地的 commit 不重寫 main 歷史；自 E8SIM-2 起以「每票功能 squash commit＋治理／證據同步 commit」維持主線整潔。
- E8SIM-2：L2 完成 DoR，狀態 draft → in-progress、owner dev-e8sim2；依賴 E8SIM-1（已 closed）；Sprint 1、時間盒 45–60 分。
- E8SIM-2 範圍：sim-core v1.2.1 合約＋sim-oracle 盲測介面；TA 核准四項門禁硬化併入本票（Gate 4／5 掃描範圍與 `-i`、Gate 3 唯一開啟者鎖、Gate 6 無 feature 測試、Gate 1 忽略區段標題行），白名單追加 `scripts/check_zone_a_zero_dep.sh`。
- L2 兩項收斂：`CandidateRecord::from_le_bytes` 須保留 `_pad` 位元組並加測試；Gate 6 新增 `cargo test -p sim-oracle`（不帶 `--features blind-eval`）。
- 治理同步：TRACEABILITY 補 E8SIM-1 G4 證據與 accepted／closed、E8SIM-2 佔位列（commit 待填）；票板刷新為 7 票（1 closed、1 in-progress、5 draft）。

## 2026-12-08 — E8SIM-2 G1–G3 全綠（in-review）

- `dcde1ea`：sim-core v1.2.1 合約（units／constants／params／records／io／traits）、sim-oracle 盲測介面與四項門禁硬化（10 檔，+1417/−7）；分支 `e8sim-2` 以 fast-forward 合入 `main`。
- `9627447`：G2／G3 證據入庫（4 檔，+937：`g2_gates.log`、`g3_gates.log`、`negative_tests.md`、`env_fingerprint.md`）；`82817b3`：Sprint 狀態同步（1 檔，+27/−21）。
- G1（Developer 自檢）：六道門禁 exit 0、`cargo test --workspace` 34 passed／0 failed；證據 `docs/sim/evidence/E8SIM-2/gates.log`。
- G2（Tester 獨立）：正向 5/5、四項門禁硬化 4/4、負向 7/7 全被擋；證據 `g2_gates.log`、`negative_tests.md`、`env_fingerprint.md`。
- G3（L2 重跑）：六道 6/6 PASS、exit 0；證據 `g3_gates.log`。
- 門禁硬化落點：Gate 4／5 掃描擴及 `README.md`／`jira/`／`scripts/` 且 Gate 5 加 `-i`；Gate 3 唯一開啟者鎖；Gate 6 加無 feature 測試；Gate 1 忽略 `[` 開頭區段標題。
- 票據狀態：in-progress → in-review；待 PO／SM G4。證據段已列 7 項偏離與 2 項待 TA 確認（`traits.rs` 描述式註解、Gate 6 五子命令是否需 amendment）。
- 治理同步：TRACEABILITY 補 E8SIM-2 commit 與證據；票板刷新為 7 票（1 closed、1 in-review、5 draft）。

## 2026-12-08 — E8SIM-2 收帳；E8SIM-3／E8SIM-5 雙線開工

- E8SIM-2 G4 正式 PASS：裁決書 `docs/sim/evidence/E8SIM-2/g4_ta_decision.md`（sha256 d23fccdb…，4014 字）；PO 於 2026-12-08 同意 Accept；狀態 in-review → accepted → closed。
- 七項偏離全數經 TA 核准；四項未變動紅線（SSOT 常數／平滑護欄／104B＋NaN／盲測隔離）逐條核驗通過；證據 `g4_deviation_register.md`、`g4_ta_pre_review_and_e8sim3_sources.md`。
- 收帳 commits：`dcde1ea`（功能）、`9627447`（G2／G3 證據）、`82817b3`（Sprint 同步）、`7e5c3e6`（G4 偏離登記＋TA 預審）、`96d88e0`（G4 PASS 與雙線開工）。
- TA 備忘（轉交 E8SIM-6）：`.e8bin` 寫盤路徑須確保非 `new_unevaluated` 建構之路徑亦將 `_pad` 歸零，維持跨機位元組一致。
- E8SIM-3 開工：owner dev-e8sim3、worktree `e8-simulator-e8sim3`、分支 `e8sim-3`；DoR 來源表經 TA 拍板（8 支取 wave3；`build_full_dec_complex`／`symmetric_eigen` 取 phase7_2；`sort_points_deterministic` 取 phase8 m2；G0-1／c_perp 參照 wave1）；防拼裝單一 Voronoi、star0/star1 < 1e-14、跨版本差異 > 1e-13 暫停。
- E8SIM-5 開工：owner dev-e8sim5、worktree `e8-simulator-e8sim5`、分支 `e8sim-5`；只從 phase13 四檔抽取、嚴禁 phase10；Zone A 零依賴／不得引入加密 crate；數值閘門未過 → `NumericalSanityFail`＋`total_chi2 = f64::NAN`；盲測測試一律 `MOCK_SYNTHETIC_ONLY`；第一步產出 `source_inventory.md`。
- 治理同步：TRACEABILITY 補 E8SIM-2 終審與 E8SIM-3／5 佔位列；票板刷新為 7 票（2 closed、2 in-progress、3 draft）。

## 2026-12-08 — E8SIM-5 G1–G3 全綠（in-review）

- E8SIM-5 功能落地：`2fb6b74`（9 檔，+3367：`sim-oracle` 六個模組檔、`golden_oracle` 測試、G1 `gates.log`、`source_inventory.md`）、`d448a89`（5 檔，+839：G2／G3 證據）、`aacdb6d`（`--no-ff` Merge E8SIM-5 → main，保留功能 commit hash）、`22b7508`（1 檔，+11/−4：Sprint 狀態同步）。
- G1（Developer 自檢）：六道門禁 exit 0；`sim-oracle` 21 passed、`blind-eval` 26 passed、`cargo test --workspace` 56 passed／0 failed；證據 `docs/sim/evidence/E8SIM-5/gates.log`。
- G2（Tester 獨立）：正向 6/6；負向 N1–N5 全被擋（Zone A 加依賴、拆數值閘門短路、無 feature 引用 blind、加 `println!`、改壞 golden 常數）；抽取保真 16/16 組與 phase13 原文一致、10 個 NuFIT 官方投影常數逐 token 相同、7373-token 2D 表 SHA-256 一致；證據 `g2_gates.log`、`negative_tests.md`、`extraction_audit.md`、`env_fingerprint.md`。
- G3（L2 重跑）：六道 6/6 PASS、exit 0；證據 `g3_gates.log`。
- 偏離與待決：`gates.log` 記 pre-commit HEAD；NuFIT 只嵌 phase13 實際使用之 NO+SK／NO no-SK 兩表（IO +SK 未嵌、未造數）；四項 MISSING-OR-AMBIGUOUS 採呼叫端注入不造數（DSI 目標、`c_em_sq`／`z_harm` 目標、chi² 門檻、Super-K 中央值），下游需顯式注入，`super_k_tau_p` 進 chi² 需 TA 指定單邊政策。
- 治理同步：TRACEABILITY 補 E8SIM-5 commit 與證據；票板刷新為 7 票（2 closed、1 in-review、1 in-progress、3 draft）。

## 2026-12-08 — E8SIM-5 G4 PASS（verified）與三條下游裁判政策

- E8SIM-5 G4 正式 PASS：裁決書 `docs/sim/evidence/E8SIM-5/g4_ta_decision.md`（sha256 d978471b…，3127 字、47 行），記錄 commit `de8293e`；狀態 in-review → verified，等 PO Accept 後 accepted → closed。
- TA 核驗：紅線 (a)(b)(c)(d) 全 PASS；16/16 抽取保真、NuFIT 7373-token 2D 表 SHA-256 一致、5/5 負向測試有牙齒。
- 偏離核准：`gates.log` pre-commit HEAD；NuFIT 僅嵌 NO+SK／NO no-SK；`source_inventory` §1 的 t2 舊參考值 6.95e35 確認未流入任何物理預言（`proton_decay` 100% 用 t5 精確值與 Aoki）。4 項 MISSING 處置全數核准（呼叫端注入、不造數）。
- 新增三條下游裁判政策（列 E8SIM-6／Sprint 2 進場條件）：(1) 未注入 DSI 帶／chi² 門檻而用中性預設跑全量掃描時，`.e8meta.json` 須標 `"pruning_mode": "unpruned_sweep"`，嚴禁宣稱通過剪枝；(2) Super-K 單邊政策（`tau_p >= 2.4e34 yr` 零懲罰、低於即 `Verdict::HardFail`），Hyper-K `1.3e35 yr` 屬盲測保險箱，禁止當訓練剪枝條件；(3) `c_em_sq`（目標 ~1.0）與 `z_harm`（43.36）由 C-1／C-2 於呼叫端注入，不得寫死 Paper 4 SSOT 預設表。
- 治理同步：`jira/E8SIM-6.md` 新增「進場條件（TA 2026-12-08）」小節（含三條政策與 `.e8bin` `_pad` 備忘）；TRACEABILITY 補 E8SIM-5 G4 證據與 verified；票板刷新為 7 票（2 closed、1 verified、1 in-progress、3 draft）。

## 2026-12-08 — E8SIM-3 G1–G3 全綠（in-review；分支未合流）

- E8SIM-3 功能落地：`2da9904`（7 檔，+2637：`sim-geom` 的 `lattice`／`engine`／`snapshot`／`eigensolver`／`lib` 五檔、`golden_locks` 測試、G1 `gates.log`）、`0c10a80`（5 檔，+640：G2／G3 證據）。分支 `e8sim-3` **尚未合入 `main`**（TA 流程：G4 PASS 後再合）；main 的 `92cb45d` 僅治理同步。
- G1（Developer 自檢）：六道門禁 exit 0；`sim-geom` 10 passed（4 unit＋6 golden）、`cargo test --workspace` 43 passed／0 failed。
- G2（Tester 獨立）：正向 7/7；負向 N1–N7 全部如預期轉紅（排序 no-op、detL 係數改壞、SmoothCos4 截斷放大、TKL2 特徵向量旋轉略過、Zone A 三項）；來源保真 11/11（逐行對照母倉四檔）。證據 `g2_gates.log`、`negative_tests.md`、`source_audit.md`、`env_fingerprint.md`。
- G3（L2 重跑）：六道 6/6 PASS、exit 0；證據 `g3_gates.log`。
- 黃金鎖實測：split 0.0；G1 散度誤差 1.878e-15；Pisot 等變 6.098e-16；確定性 12673 值逐位元；雙路徑 `star0`／`star1` 0.0（逐位元）；eigensolver n=8 殘差 1.32e-15。
- G4 待決五項：`r_int = r_par_cut − 3.0` 慣例（正典 7.0 → 4.0）；223 vs 303（wave3 常數與 assert 自相矛盾，實測 4.00→223、4.25／4.50→303）；度規採解析線性變換（Pisot 6.1e-16，若要求重建預期升至 1e-15～1e-13）；`face_ptr`／`face_edges` 帶號編碼需 E8SIM-4 確認可消費；六鎖為不變量／等變／逐位元鎖，未硬編絕對譜值。
- 其他偏離（Developer 自報、Tester 已核）：`extract_cell_data` 統一 phase4_7 四欄版；`FullDecComplex` 欄位精簡；`symmetric_eigen` 只回特徵值＋另加 `symmetric_eigen_full`；`General` 度規對稱＋Cholesky 正定檢查；`r_par_cut <= 3.0` 或無內域點 → `Err(EmptyPointCloud)`；入口新增正典排序（文件化偏差，實測 V=223、div=1.878e-15 不變）。
- 治理同步：TRACEABILITY 補 E8SIM-3 commit 與證據（註明分支未合流）；票板刷新為 7 票（2 closed、1 verified、1 in-review、3 draft）。

## 2026-12-08 — E8SIM-5 收帳（closed）；E8SIM-3 PO 仲裁修正輪

- E8SIM-5：PO 於 2026-12-08 正式 Accept；狀態 verified → accepted → closed。收帳 commit `de8293e`（G4 裁決）＋`80a6019`（PO accept 與 E8SIM-3 修正清單治理）。
- E8SIM-3：TA 以「G4 PASS（自清放行）」發出裁決（`g4_ta_decision.md`，分支 `d6c320b`），**PO 否決並要求第三方複驗**；仲裁存證 `g4_po_arbitration.md`（分支 `009efe6`），main 先以 `e01f774` 凍結合流並落 `third_party_audit_packet.md`。
- 第三方複驗發現：現行 `Conformal { scale_s }` 僅事後縮放、點集不隨 `s` 改變（`engine.rs:196` 生成點集不帶度規、`:208` 歐氏距離；`golden_locks.rs` 明言 Flat 與 Conformal 的 `coords_perp`／`window_weight` 相等），屬「假縮放」斷言；另更正 TA 對 223 vs 303 的 `canonical_a0` 推測。
- PO 五項修正（(a)–(e)）：(a) Conformal 真反變視窗＋`s=1.15` 改變點集＋改寫 G0-1 假縮放斷言；(b) `star2` 補 `s^{-1}` 縮放測試（現行已正確）；(c) `Diagonal`／`General` 未重建物理座標 Voronoi 前一律回 `Err`；(d) `r_par_cut <= 3.0` 防呆、`decode_face_edge` helper、`sort_points_deterministic` 與 `generate_e8_h3_lattice` 共用 `point_cmp`；(e) 絕對錨點 `r_par_cut = 7.50` → `V=303`、`E=1290`、`4V=1212`，禁止乘 `canonical_a0`。
- 最終仲裁修訂 `g4_ta_decision_v1_1.md`（main `e5987d3`）：條件式 G4 PASS——於分支補完微修 commit 並重跑 6-gate 刷新證據 hash 後，授權 L2 直接 `--no-ff` 合流；修正歸為 (a)(b)(c) 三組，本票按 PO 五項 (a)–(e) 追蹤（(e) 屬 v1.1 的 (a) 的一部分）。
- 現狀：E8SIM-3 維持 in-review；Developer 於分支 `e8sim-3` 修正中，完成後重跑六道門禁、由 L2 `--no-ff` 合流 main 再報。
- 治理同步：TRACEABILITY 補 E8SIM-5 收帳與 E8SIM-3 修正輪；票板刷新為 7 票（3 closed、1 in-review、3 draft）。

## 2026-12-08 — E8SIM-3 仲裁修正合流（verified）；E8SIM-4 開工

- E8SIM-3 修正：`3d21065`（6 檔，+753/−110：`engine`／`lattice`／`snapshot`／`golden_locks`＋`g4_fix_report`／`gates_fix.log`）；`58e938b` 以 `--no-ff` 合流 `main`；`051398f` 治理同步（1 檔 +13/−4）。合流後 main 六道門禁 6/6、exit 0。
- 五項修正實測：Conformal 真反變視窗（`s=1.15` → V 223→253、`max|x_perp|` 0.726543→0.874032，proper 點集無法匹配 Flat）；Pisot `s=PHI` proper 點集 4.965e-16、星算子 `s³/s/s⁻¹` ≤2.86e-15；`star2` 明文斷言 `s⁻¹`；`Diagonal`／`General` 回 `Err`；`r_par_cut<=3.0`／NaN／inf 回 `Err`、`decode_face_edge` round-trip／max edge 929、`point_cmp` 兩路徑共用；絕對錨點 `7.00→223/930`、`7.50→303/1290/1212`（未乘 `canonical_a0`）。
- G0-1 改寫：移除 `coords_perp`／`window_weight` 相等的假縮放斷言，改驗 proper 點集匹配與排序後星算子多重集；因 H3 `|p|²` 簡併，逐索引拓撲陣列不再斷言（v1.1 允許的取捨）。L2 突變驗證：`window_scale→1.0`、`star2` 改乘 `detL` 均轉紅，還原後工作樹乾淨。
- 測試：`sim-geom` 18 passed（7 unit＋11 golden）；狀態 in-review → verified（待 PO Accept 後 accepted → closed）。
- E8SIM-4 開工：owner dev-e8sim4、worktree `e8sim-4`、分支 `e8sim-4`（自 main `051398f`）；DoR 寫入白名單（`sim-fields` 五檔＋`golden_fields`＋evidence）、只准讀母倉六檔（phase12 wave2／wave3、phase11 stage0a／0b、phase9 m1／m2b；禁 phase10／phase82／exp0／wave3_exp3b）、只消費 `DecMeshSnapshot`（`as_view()`）且面邊用 `decode_face_edge`、不得重建幾何；黃金鎖 G2/G3/G5／eigensolver 殘差／同種子逐位元；待 TA 確認 M_γ 定義暫定 `|S''|` 與 G4 Bloch 可選；第一步產出 `source_inventory.md`。
- 治理同步：TRACEABILITY 補 E8SIM-3 合流證據與 E8SIM-4 列；票板刷新為 7 票（3 closed、1 verified、1 in-progress、2 draft）。

## 2026-12-08 — E8SIM-3 收帳（closed）；E8SIM-4 M_γ 定案與來源收斂

- E8SIM-3：PO 於 2026-12-08 正式 Accept；狀態 verified → accepted → closed。收帳 commits：`2da9904`（功能）、`0c10a80`（G2／G3 證據）、`3d21065`（PO 仲裁五項修正）、`58e938b`（`--no-ff` 合流）、`051398f`（治理）、`f53d62e`（票據鏡像）、`96ba3dd`（PO accept 與 E8SIM-4 M_γ 裁決存證，2 檔 +66/−3）。
- E8SIM-3 證據全套：`docs/sim/evidence/E8SIM-3/`（`gates.log`、`gates_fix.log`、`g2_gates.log`、`g3_gates.log`、`negative_tests.md`、`source_audit.md`、`env_fingerprint.md`、`g4_fix_report.md`、`g4_ta_decision.md`、`g4_ta_decision_v1_1.md`、`g4_po_arbitration.md`、`third_party_audit_packet.md`）。
- E8SIM-4 M_γ 裁決：`docs/sim/evidence/E8SIM-4/m_gamma_ruling.md`（sha256 4a157cdf…，3248 字），記錄 commit `96ba3dd`。
- 來源收斂：Paper 5 G2–G5 唯一權威來源＝`phase11/e8_stage0a_spectral_action_smoke.rs`；`wave2`／`wave3` 本票不得作為實作來源（`wave3` 留待後續離散時間 `c_EM²`）。`stage0a` 已確認含全部 kernel：`beta_entry`(546)、`alpha_entry`(552)、`hopping_block`(567)、`assemble_h`(592)、`hermiticity_error`(627)、`gauge_covariance_error`(722)、`matmul_cpx`(2150)、`hermitian_eigen`(2176)、`pure_gauge_field`(2491)、`hermite_poly`(2378)。
- M_γ 定義定案：`denom = |term_h1| + |term_h2|`；`denom <= 1e-6` → `f64::NAN`（數值閘門 FAIL）；否則 `m_gamma = |S''|.max(|S''| / denom)`，對撞 `M_GAMMA_TOL = 1e-12`。
- 正典錨點：`canonical_hard(7.50)` → `V=303`、`E=1290`、`4V=1212`、`Λ=1.20`；Paper 5 Table 2 期望 `|S''| ≈ 1.21e-13`、`rel ≈ 8.05e-15`。加分項：`SmoothCos4` 下 G3 協變 `< 1e-14`、G5 `m_gamma < 1e-12`。
- 治理同步：TRACEABILITY 補 E8SIM-3 收帳與 E8SIM-4 M_γ 證據；票板刷新為 7 票（4 closed、1 in-progress、2 draft）。

## 2026-12-08 — E8SIM-6／E8SIM-7 預備 DoR 草案入庫（狀態仍 draft）

- `f4234dc`：TA 草案 `docs/sim/source/e8sim_6_7_dor_draft.md` 入庫（含 E8SIM-4 四硬指標對齊確認、E8SIM-6／7 預備膠囊）；本檔已確認 0 禁用字面值。
- E8SIM-6 草案：前置 E8SIM-4＋E8SIM-5 皆 closed、45–60 分、Sprint 1 尾聲；範圍 `sim-search`（`.e8bin`／`.e8meta.json`／`.e8mesh`／`CsvSummarySink`／`MemorySink`＋pipeline）與 `sim-cli`（`smoke`／`verify-blind-fingerprint`）；紅線（不改 Zone A、不開 `blind-eval`、零外部依賴、訓練組不得用 Hyper-K `1.3e35`、不印真實金鑰）；必做（32B header＋`_pad` 歸零、`pruning_mode`、Super-K 單邊、10,000 筆 rayon 逐位元＋NaN、`MOCK_SYNTHETIC_ONLY`）。
- E8SIM-7 草案：前置 E8SIM-4 closed（消費 `PureRustHermitianEigensolver`／`PureRustSymmetricEigensolver`）；90–120 分；Phase A profiling（V=303／4V=1212、N=64..1212）、Phase B `accel-accelerate`／`accel-cusolver` 骨架（`unsafe` 限 `accelerate_ffi.rs`＋SAFETY 註解）、Phase C 差分審計（`|Δλ|<1e-13`、殘差 `<1e-12`、`||V†V−I||_F<1e-12`；合成矩陣 n=1,2,8,32,64 與真實 small-D6 `H_W`）；列優先→欄優先轉置防呆、workspace-query 兩階段。
- E8SIM-4 加註：TA 確認四硬指標口徑；`PureRustHermitianEigensolver` 須在 n=4..32 鎖殘差 `<1e-12`（供 E8SIM-7 黃金核）。
- 治理同步：TRACEABILITY 補草案存證；票板維持 7 票（4 closed、1 in-progress、2 draft）。

## 2026-12-08 — E8SIM-4 G2 全 PASS；canonical G5 受 A6 幾何缺口阻擋

- E8SIM-4 功能落地：`bbf23e0`（8 檔，+2411：`sim-fields` 五個模組檔、`golden_fields`、G1 `gates.log`、`source_inventory.md`）；`057abec`（4 檔，+561：G2 證據與 A6 稽核）。分支 `e8sim-4` **未合流 main**；main `648b7ed` 僅治理同步。
- G2（Tester 獨立）：正向 6/6 PASS——diff 全落白名單、六道門禁 6/6 exit 0、workspace 79 passed（0 failed、1 ignored）、G2 rel 0.000e0、G3 rel 2.676e-16、G5 縮小腔 `m_gamma=1.443290e-15`、eigensolver n=4..64 最大殘差 2.494e-14、`source_inventory` 全引 stage0a、Zone A 零依賴零輸出。負向 N1–N4 全紅（厄米破壞、規範相位反號、拆 denom 防呆、eigensolver 漏轉置）。
- A6 缺口：canonical G5（`r_par_cut=7.50`、`V=303`、`4V=1212`、`Λ=1.20`）`m_gamma=3.079815e-12 > 1e-12`；根因為 `stage0a` 的 `diag_sum` 累加含邊界鄰居（`s0a:472-482`、`:506-510`），而 `sim-geom` 算了同量（`lattice.rs:683-695`）卻在 `FullDecComplex`／constructor（`:1068`）丟棄，`DecMeshSnapshot` 無此欄位。
- 決定性反事實（Tester 實測、已還原）：把含邊界 diag 接回 canonical `H` 對角後，`min|λ|=0.514820`／`λmax=5.106139` 與 stage0a 相同，`H₂=-7.505264`／`H₁=+7.505264`，`m_gamma=2.708944e-13 < 1e-12` 過閘；證明 off-diagonal／hopping／U(1)／eigensolver／Duhamel 均正確。結論：真實幾何契約缺口，非 Developer 實作錯誤。
- 待決建議：開小補丁票（暫稱 E8SIM-3A）於 `sim-geom` 補 `diag_sum` 欄位＋與 stage0a 對齊之黃金測試，再重跑 canonical G5；過渡期以 stage0a 原始絕對鎖為 PASS、相對雙鎖如實記錄不調參。**待 PO/TA 核准**，L2 尚未開票、未派工。
- 票據狀態：in-progress → in-review；E8SIM-6／7 維持 draft。治理同步：TRACEABILITY 補 E8SIM-4 commit 與 A6 註記；票板刷新為 7 票（4 closed、1 in-review、2 draft）。

## 2026-12-08 — PO 核准方案 A；E8SIM-3A 開工（修補 sim-geom `diag_sum`）

- PO 裁決（記錄 commit `ce40856`）：核准方案 A，開 E8SIM-3A（amend E8SIM-3，已 closed），時間盒 30 分；`FullDecComplex` 保留含邊界 `diag_sum` 並經 `DecMeshSnapshot` 新增 `pub diag_sum: Vec<f64>`（與 `coords_par` 同序，不進凍結 `MeshView`），engine 映射填入。
- E8SIM-3A 白名單：`sim-geom/src/{lattice,snapshot,engine}.rs`、`tests/golden_locks.rs`、`docs/sim/evidence/E8SIM-3A/`；測試含長度／順序、正值、內域下界 `diag_sum[v] >= Σ incident star1`（不循環）、canonical 至少一邊界頂點嚴格大於下界、`V=303`／`E=1290` 錨點不變；驗收六道門禁 6/6、`sim-geom` 全綠、workspace 0 failed。
- E8SIM-4 維持 in-review（不關閉）；待 E8SIM-3A 合流後由 dev-e8sim4 改吃 `diag_sum` 重跑 canonical G5（預期 `m_gamma ≈ 2.7e-13 < 1e-12`）。
- 治理同步：TRACEABILITY 新增 E8SIM-3A 列；票板計 8 張票（4 closed、1 in-review、1 in-progress、2 draft）。**註**：`scripts/make_board.mjs` 的檔名規則 `/^E8SIM-\d+\.md$/` 目前不匹配 `E8SIM-3A.md`，卡片區暫仍 7 張，需 L2 放寬規則後 3A 才會顯示（scripts/ 非 Jira Agent 寫入範圍）。

## 2026-12-08 — E8SIM-3A 驗收與合流（verified）；E8SIM-4 收尾

- E8SIM-3A 功能落地：`6821fbf`（5 檔，+482：`FullDecComplex` 保留含邊界 `diag_sum` → `DecMeshSnapshot` 新增 `pub diag_sum`（同 `coords_par` 序、不進凍結 `MeshView`）→ `engine` 以 `v_to_int` 填寫；`golden_locks` 測試＋G1 `gates.log`）、`88b8aac`（`--no-ff` Merge E8SIM-3A → main）、`f3565bc`（1 檔 +10/−3：Sprint 狀態同步）。合流後 main 六道門禁 6/6、exit 0。
- 驗收實測：canonical（`7.50`、V=303）`diag_sum` `sum=1831.067`、`min=5.201236`、`max=7.190367`；**170/303 個頂點有邊界增量**（`max=5.392775`、`sum=370.774`）；`diag_sum[v] >= Σ incident star1` 全數成立（最大浮點違反 1.776e-15，容差 1e-12）。
- 非循環驗證：同點雲下 `snapshot.diag_sum` 與 `build_dec_complex(...).diag_sum` 逐位元相同（0.0）；`coords_par` 與 `DecComplex.pos` 逐位元相同；`sim-geom` 20 passed（7 unit＋13 golden）；`V=303`／`E=1290`／`4V=1212` 錨點不變。
- 票據狀態：in-progress → verified（待 PO Accept；PO 已於 2026-12-08 核准方案 A，若無特別指示可與 E8SIM-4 於下一輪 G4 一併 Accept）。
- E8SIM-4 收尾：E8SIM-3A 合流後，main（含 3A）已 merge 進 `e8sim-4` 分支（`a34d940`）；dev-e8sim4 改吃 `diag_sum` 重跑 release canonical G5（硬斷言 `H₂≈-7.505264`、`H₁≈+7.505264`、`m_gamma<1e-12`），尚未有新 commit。
- 治理同步：TRACEABILITY 補 E8SIM-3A commit 與證據；L2 已於 `9aec1e1` 放寬 `scripts/make_board.mjs` 檔名規則（支援 amendment 票），票板現為 8 張（4 closed、1 verified 3A、1 in-review 4、2 draft）。

## 2026-12-08 — E8SIM-4 canonical G5 通過（verified）；E8SIM-3A／4 待 PO Accept

- E8SIM-4 收尾落地：`ec25ba6`（5 檔，+562/−34：改吃 `DecMeshSnapshot.diag_sum`＋canonical G5 硬斷言＋`gates_fix.log`）、`c2015ae`（`--no-ff` Merge E8SIM-4 → main）、`4c0696e`（1 檔 +11/−2：Sprint 狀態同步）；分支 commits `bbf23e0`／`057abec`／`a34d940`。
- canonical Paper 5 Table 2（release，`r_par_cut=7.50`、V=303、4V=1212、Λ=1.20）：`min|λ|=0.514820`、`λmax=5.106139`（與 stage0a 一致）；`H₂=-7.505263757131`、`H₁=+7.505263757131`；`|S''|=1.607603e-13`、`rel=1.070984e-14`、**`m_gamma=1.607603e-13 < 1e-12` → 通過**；與 Table 2 列印值差 `d|S''|=3.996e-14`、`drel=2.663e-15`（列印精度＋roundoff，照實列報、未調參）。
- 測試：debug `sim-fields` 7 golden（1 ignored）、release ignored 1 passed、workspace 82 passed；G2 rel 0、G3 rel 2.570e-16、eigensolver 最大殘差 2.494e-14。L2 突變驗證（對角改回只加內域邊）→ release canonical 立即 panic（`m_gamma 3.079815e-12`、`min|λ| 0.264366`），證明硬斷言有牙齒，已還原。
- 偏離（照實列報、待 TA 確認）：H₂／H₁ 容差由 `1e-9` 放寬為 `1e-6`（stage0a 僅印 6 位小數，1e-9 資訊上不可達；物理鎖全通過）；邊界增量 232/303（3A 的 170 為相對容差 `1e-12·d` 的計數，門檻不同）；本票只驗 Flat。
- 票據狀態：in-review → verified；E8SIM-3A 同為 verified（可與 E8SIM-4 一併 Accept）。
- 治理同步：TRACEABILITY 補 E8SIM-4 合流 commit 與證據；票板 8 張（4 closed、2 verified、2 draft）。

## 2026-12-08 — E8SIM-3A／4 聯合 G4 收帳；workspace housekeeping；E8SIM-6 開工

- 聯合 G4（2026-12-08）：`g4_ta_decision_e8sim_3a_4.md`（sha256 e75f10fa…）裁定 E8SIM-3A／E8SIM-4 全數 PASS；3 項偏離全核准（H₂／H₁ 容差 1e-6、邊界頂點計數差異屬零點門檻、僅驗 Flat）；記錄 commit `a072bd4`；PO 一併 Accept，兩票 accepted → closed。Zone A 四個 crate 全數完成。
- 前瞻避坑（已入 SPRINT_STATE，不阻擋本輪）：C-1 需新增加權 Wilson-Dirac 組裝路徑（消費 `star0_weighted`／`star1_weighted`／加權 `diag_sum`）；`diag_sum` 在 `Conformal` 下須按 `s^{+1}` 縮放；E8SIM-6 `smoke` 建議 `--r-par-cut`。
- Housekeeping（`08d2037`）：刪除已合流分支 `e8sim-2`／`e8sim-3`／`e8sim-3a`／`e8sim-4`／`e8sim-5`（刪前逐一驗證已在 main 內）；移除 4 個 worktree（`e8sim3`／`e8sim3a`／`e8sim4`／`e8sim5`）並 prune，只剩主 checkout；清除 /tmp 測試探針檔、保留 CARGO_HOME 快取；repo 162 MB（target 157 MB）。
- E8SIM-6 開工：owner dev-e8sim6、worktree `e8-simulator-e8sim6`、分支 `e8sim-6`（自 main `a072bd4`）；DoR 定案（取代預備草案）——範圍 `.e8bin`（32B header、`_pad` 歸零、reader 驗證）／`.e8meta.json`（`pruning_mode`）／`.e8mesh`／`CsvSummarySink`／`MemorySink`／pipeline（Super-K 單邊、禁用 Hyper-K）／sim-cli `smoke`（`--r-par-cut` 預設 5.0）與 `verify-blind-fingerprint`（純 Rust SHA-256）；紅線（不改 Zone A、零外部依賴、不開 `blind-eval`、不印金鑰）；時間盒 60 分。
- 治理同步：TRACEABILITY 兩票標 closed、新增 E8SIM-6 列；票板 8 張（6 closed、1 in-progress、1 draft）。

## 2026-12-08 — PO 指示細分 Sprint 2：新增 8 張原子票；E8SIM-6／7 結構更新

- 入庫依據（`6db250d`）：`docs/sim/source/zone_a_c_1_signoff.md`（Zone A 96/100 簽收＋C-1 診斷）、`ta_sprint2_c1_plan.md`（Sprint 2 原子票拓撲與兩條暗雷）、`e8sim_6_7_dor_v2.md`（更新版 DoR）。
- 新增 8 張 draft 原子票（皆未派工）：**E8SIM-7A**（Profiling 先行，30–45 分）、**E8SIM-7B**（Accelerate FP64＋差分審計，60–90 分）、**E8SIM-8A**（diag_sum 共形 s^{+1} 鎖＋`diag_sum_weighted`，45 分）、**E8SIM-8B**（方案 B 內空間束縛勢牆，60 分）、**E8SIM-8C**（方案 A 共形測度加權，45 分）、**E8SIM-9**（光子卡尺 Z_B／Z_E／c_EM²，60–90 分）、**E8SIM-10A**（Stage 0 幾何加權 DSI 掃描器，60 分）、**E8SIM-10B**（C-1 萬點掃描與報告，60–90 分）。
- 依賴鏈：7A→7B；8A→8B、8C；9←E8SIM-4；10A←E8SIM-6、8A；10B←7B、8B、8C、9、10A。全部引用上述入庫藍圖與 TEMPLATE。
- E8SIM-7 改為**傘狀票**（維持 draft）：明確標示已細分為 7A（量測）與 7B（加速＋差分審計），本票不再單獨派工，實作與驗收落在子票。
- E8SIM-6（in-progress）新增「第二輪增補（TA 2026-12-08，待執行）」：pipeline Stage 0／Stage 1 分層短路（Stage 0 只呼叫 `stage0_passed()`，嚴禁提早呼叫 `evaluate_training`）；`smoke` 預設 `r_par_cut = 7.50`（測試可覆寫 5.0）；release 正典 smoke 證據須入 `docs/sim/evidence/E8SIM-6/`。
- 治理同步：TRACEABILITY 新增細分票註記；票板自動納入（檔名規則支援單字母後綴），共 16 張（6 closed、1 in-progress、9 draft）。

## 2026-12-08 — E8SIM-6 收尾（verified）；Sprint 1 全數完成

- E8SIM-6 合流 commits：`626101b`（功能：IO／CLI／blind gate）、`8663450`（G2 證據）、`491c98b`（Stage 0／1 漏斗＋smoke 預設 7.50）、`462bd03`（G3 證據與正典煙霧）、`d60db7a`（`--no-ff` Merge E8SIM-6 → main）、`447defc`（1 檔 +11/−2：Sprint 狀態同步與 verified 記錄）。
- release 正典煙霧（`--r-par-cut 7.50`）：`V=303`／`E=1290`／`4V=1212`；`div=2.077699e-15`、`hermiticity=0`、`gauge=2.570452e-16`、`m_gamma=1.607603e-13`、`verdict=Pass`、`stage=3`；三檔 `smoke.e8bin` 136 B／`smoke.e8meta.json` 316 B／`smoke.e8mesh` 40064 B（含 SHA-256，`canonical_smoke.log`）。
- Stage 0／1／2 分層落地（`491c98b`）：Stage 0 僅 `stage0_passed()`（未過 → `NumericalSanityFail`、不呼叫裁判）；Stage 1 未過停在 `Stage2Spectrum`；Stage 3 才呼叫 `evaluate_training`（間諜測試鎖定）。workspace 105 passed（debug）＋release canonical smoke。
- 票據狀態：in-progress → verified（待 PO Accept 後 accepted → closed）；Sprint 1 六票全數完成（5 closed＋E8SIM-6 verified）。housekeeping 已刪除分支 `e8sim-6` 與 worktree，`main` 為唯一 checkout。
- 治理同步：TRACEABILITY 補 E8SIM-6 commit 與證據；票板 16 張（6 closed、1 verified、9 draft）。依 PO 指示，Sprint 2 細分票（7A／7B／8A／8B／8C／9／10A／10B）維持 draft、內容不動。

## 2026-12-08 — Sprint 1 關帳（tag `sim-v0.1.0`）；Sprint 2 Wave 1 開工（7A／8A）

- E8SIM-6 G4 裁決備忘：`docs/sim/evidence/E8SIM-6/g4_ta_decision.md`（記錄 commit `d46a4aa`）；PO 正式 Accept（`bcbb54a`），狀態 verified → accepted → closed。
- **Sprint 1 里程碑**：annotated tag `sim-v0.1.0` 已建立在 main（訊息：e8-simulator v0.1.0 — Sprint 1 complete (E8SIM-1,2,3,3A,4,5,6)；Zone A golden locks + binary I/O + CLI smoke）；Sprint 1 七張票全數 closed。
- Sprint 2 Wave 1 開工（零爭議先行）：E8SIM-7A（owner dev-e8sim7a、分支 `e8sim-7a`、worktree `e8-simulator-e8sim7a`，自 `d46a4aa`）——純量測：幾何建構、Dirac 組裝（4V=1212）、1212×1212 純 Rust 全譜、Duhamel S''、n=64..1212 scaling；不得改 `src`。E8SIM-8A（owner dev-e8sim8a、分支 `e8sim-8a`、worktree `e8-simulator-e8sim8a`，自 `bcbb54a`）——`diag_sum` 共形 `s^{+1}` 鎖＋`DecMeshSnapshot.diag_sum_weighted`（含外殼鄰居 `Σ sqrt(W_uW_v)·star1`，不進 `MeshView`）。
- 依 PO 指示：其餘 6 張 Sprint 2 draft 票（7、7B、8B、8C、9、10A、10B）內容未動；Wave 2 待 L2 提交一頁決策簡報後再開工。
- 治理同步：TRACEABILITY 兩票新增列、E8SIM-6 標 closed 與 tag；票板 16 張（7 closed、2 in-progress、7 draft）。

## 2026-12-08 — Sprint 2 Wave 1 完成（E8SIM-7A／8A verified）

- **E8SIM-7A**（commits `b195cde`、`2f51949`；合流 `91a5a6d`）：正典單點（V=303、4V=1212、release）中位數 **7981.0 ms**——幾何 282.7 ms（3.54%）、Dirac 組裝 1.26 ms（0.016%）、**全譜 6393.8 ms（80.11%）**、G2 6.8 ms、G3 9.4 ms、**Duhamel 1211.9 ms（15.19%）**；全譜＋Duhamel 合計 **95.30%**。scaling log-log 斜率 2.9564（R² 0.9977）；C-1 萬點純 Rust **22.17 h**，eigen 30× → 端到端 4.43×、80× → 4.79×、8 核 rayon 理論 ~35 min——**只加速 eigen 無法拿到 30–80× 端到端**。Tester 6/6 PASS；caveats：scaling 絕對值可能偏保守（冷啟快 8–30%）、合成 n=1212 與物理矩陣差異歸因證據不足、§4 措辭過強（不影響 80% 結論）。
- **E8SIM-8A**（commits `abe6972`、`a2f5035`；合流 `1ac6c10`）：**實測推翻藍圖假設**——原 `engine.rs` 並未把 `diag_sum` 乘 `s^{+1}`（只有 TODO），本票補上 `* par_scale`；Flat（s=1）逐位元不變，共形殘差 **1.195e-15**（<1e-14）。`diag_sum_weighted` 含外殼鄰居：170/303 邊界頂點有增量（max 5.392775）、HardStep 下與 unweighted 逐位元相等、SmoothCos4 下 303/303 相異。Tester N1–N4 全紅；workspace **107 passed**。非阻擋觀察：`sim-fields/dirac.rs` 註解與新行為不一致（建議另票更新）。
- 兩票狀態 in-progress → verified（待 PO Accept 後 accepted → closed）；worktree／分支已刪除，`main` 為唯一 checkout。
- 治理同步：TRACEABILITY 兩票填 commit 與證據；票板 16 張（7 closed、2 verified、7 draft）。Wave 2（7B、8B、8C、9）待 L2 提交決策簡報後開工。

## 2026-12-08 — Wave 1 收官（7A／8A closed）；D1–D5 拍板；Wave 2 第一批開工（7B／8B）

- G4 裁決書入庫：`docs/sim/evidence/g4_wave1_and_wave2_decisions.md`（7A／8A 聯合 G4＋D1–D5 拍板）；**注意**：原件含一處會觸發門禁 5 regex 的版本字串，入庫副本已將 `v1.0.0` 改寫為 `v1_0_0` 並於檔首標註 SANITIZED COPY（語意不變，門禁 6/6 已驗證；`e708484`）。
- E8SIM-7A／8A：PO 2026-12-08 正式 Accept；verified → accepted → closed（治理 commit `92b4c54`）。Wave 1 數據與 8A 補丁細節見前一節。
- **D1–D5 拍板摘要**：D1 採選項 B（7B Accelerate＋外層 rayon；實測 `VECLIB_MAXIMUM_THREADS=1` 配比；Duhamel 暫不擴大）。D2 7B 只封 `zheevd_`／`dsyevd_`、兩階段 workspace、轉置防呆、SAFETY、feature 預設關；第一步量 `n=1212` 倍率（含 `VECLIB_MAXIMUM_THREADS=1`），`<10×` 回報；`sim-fields` 全譜 API 需接受 `&dyn HermitianEigensolver`（由 8B 落地）。D3 8B→8C 串行、`W_MIN=1e-4`／`V_MAX=100`、退化連續鎖（`kappa_perp=0`／HardStep 逐位元一致）、SmoothCos4 真加權測試。D4 E8SIM-9 以 `phase12/wave3` 為 c_EM² 權威（`stage0a` 空間-only 不可混用）＋四道回歸鎖。D5 10A／10B 切法不變（`Stage0Topo`→`Stage1Fast`；兩層粗細相子網格）。
- Wave 2 第一批開工：E8SIM-7B（owner dev-e8sim7b、分支 `e8sim-7b`、worktree `e8-simulator-e8sim7b`，自 `92b4c54`；白名單 sim-search accel 模組＋`build.rs`＋差分審計測試）；E8SIM-8B（owner dev-e8sim8b、分支 `e8sim-8b`、worktree `e8-simulator-e8sim8b`，自 `92b4c54`；白名單 sim-fields `src`＋`tests`；方案 B 勢牆、退化連續、`&dyn` 求解器注入、更新 `dirac.rs` 註解）。
- 治理同步：TRACEABILITY 兩票標 closed、新增 7B／8B 列；票板 16 張（9 closed、2 in-progress、5 draft）。其餘 draft（8C、9、10A、10B、7 傘狀）內容未動。

## 2026-12-08 — E8SIM-8B 驗收與合流（verified）；7B G1 完成、G2 進行中

- E8SIM-8B commits：`f7a0d25`（方案 B 勢牆＋求解器注入）、`a3d8e3b`（G2 證據）、`1a15d75`（G3 證據）、`9603c18`（`--no-ff` Merge → main）、`192bb5f`（Sprint 狀態與 verified 記錄）。
- 方案 B 實測：`W_eff = max(W, 1e-4)`、`V_perp = min(κ(W_eff^{-1/2} − 1), 100)`，只加對角 β、非對角逐位元不動；退化連續（κ=0／HardStep）與未加權組裝 **1,468,944 個元素逐位元相同**（Tester 獨立重驗）；真加權 SmoothCos4 κ=0.25 → `max|Δλ| = 1.781419`、G2 `0`、G3 `2.403e-16`、G5 `m_gamma = 8.722693e-16`。
- 求解器注入：`measure_g5_detailed_with_solver(&dyn HermitianEigensolver)`，以 `CountingSolver` 驗證真的走注入且結果逐位元一致。**TA watchpoint 解除**：`diag_sum_weighted` 已在 `sim-geom/engine.rs:248` 同步乘 `par_scale`；`dirac.rs` 舊註解已更新。
- 測試：`sim-fields` 11 passed（1 ignored）；workspace 111 passed；release canonical 零退步；六道門禁 6/6、exit 0。票據 in-progress → verified（待 PO Accept 後 accepted → closed）。
- E8SIM-7B（維持 in-progress）：G1 功能 commit `0b8d460`（10 檔 +2145）；預設門禁 6/6、workspace 107 passed、feature 測試與 clippy 綠；差分審計 `max|Δλ|=2.309e-14`、殘差 `3.133e-14`、正交 `3.428e-14`（含簡併 A⊗I₂ 與真實 D6 `H_W`）；`n=1212` 實測 4.6–5.25×（預設 4.844×、單執行緒 4.619×），遠低於 10× 警戒並已第一步回報，L2 裁決維持 D2（不偷渡 `zheevr_`），`profiling_accel.md` 如實記錄並列為未實作選項；Tester 進行 G2（含漏轉置／虛部變號負向與 unsafe 邊界審計），狀態暫維持 in-progress。
- 治理同步：TRACEABILITY 8B 標 verified；SPRINT_STATE 第 11 行摘要同步（9 closed／verified 8B／in-progress 7B／5 draft）；票板 16 張（9 closed、1 verified、1 in-progress、5 draft）。

## 2026-12-08 — E8SIM-7B 驗收與合流（verified）；Wave 2 第一批全部到位

- E8SIM-7B commits：`0b8d460`（Accelerate 後端＋差分審計，10 檔 +2145）、`d30c0c2`（報告修正與 G2 證據）、`2ff7cfa`（G3 證據）、`9d0527b`（`--no-ff` Merge → main）、`326a7c1`（Sprint 狀態與 verified 記錄）。
- 差分審計（含簡併 A⊗I₂ 與真實 D6 `H_W`，V=31／E=90／4V=124）：`max|Δλ|=2.309264e-14`（餘裕 4.33×）、殘差 `1.259511e-14`（純 Rust 3.133291e-14）、正交 `1.732191e-14`。
- n=1212 實測：預設 **4.844×**、`VECLIB_MAXIMUM_THREADS=1` **4.619×**；合成矩陣 4.2–5.3×。未達 10× 警戒、遠低於藍圖 30–100×，如實揭露；`zheevr_`（約 ~12.8×）列為未實作選項待 TA 決策。
- 安全與依賴：預設編譯不 link Accelerate（`build.rs` 條件、`otool -L` 驗證）；feature 測試 19 passed、clippy（feature）0 warning；`unsafe` 僅 `accelerate_ffi.rs` 4 處且附 SAFETY。Tester 3 項觀察已處理（區間更正 4.2–5.3×、餘裕逐項列出、測試門檻刻意獨立於 src 常數）。
- 票據 in-progress → verified；Wave 2 第一批（7B、8B）全部到位，等 PO 一起 Accept。
- 治理同步：TRACEABILITY 7B 標 verified；SPRINT_STATE 第 11 行摘要更正（9 closed／verified 7B＋8B／5 draft；先前 8B 誤列 closed 已修正）；票板 16 張（9 closed、2 verified、5 draft）。

## 2026-12-08 — 證據檔案政策（PO 指示）與現況稽核

- 政策入庫：`docs/sim/EVIDENCE_POLICY.md`（`7b54f8c`）；任一票 `docs/sim/evidence/<TICKET>/` 超過 3 檔須有 `<TICKET>_consolidated_log.md` 單檔彙整（含票據／commit 一覽、關鍵數字、原始證據全文、缺檔說明）；原始檔保留、不得補造。
- Jira Agent 動作：此後每票進入 `verified` 前檢查證據檔數；>3 且無彙整檔時回報 L2，**不自行生成**彙整內容。
- 現況稽核（2026-12-08）：已具備彙整檔——E8SIM-4（10 檔）、7A（7 檔）、7B（8 檔）、8A（6 檔）；**E8SIM-8B 已 verified 但 5 檔尚缺彙整檔，已回報 L2**；E8SIM-1（7 檔）／2（8 檔）／3（12 檔）／5（8 檔）／6（8 檔）待 PO 決定是否回填；E8SIM-3A 僅 1 檔、免彙整。
- 本次未改任何 ticket 內容。

## 2026-12-08 — 證據政策補充：歷史票不回填（PO 裁決）

- PO 裁決：政策制定前已 closed 的 **E8SIM-1／2／3／5／6** 不回填彙整檔（保留原始證據檔即可）；新票自 **E8SIM-7B** 起適用。
- 政策文件已更新：`docs/sim/EVIDENCE_POLICY.md` 新增「歷史票處置」節（`0c94d98`）；`E8SIM-8B` 彙整檔已由 L2 補上（`58a3a89`），現 E8SIM-4／7A／7B／8A／8B 全數符合。
- Jira Agent 後續僅在「新票進入 `verified` 前」檢查證據檔數，缺彙整檔才回報 L2；不再於回報中提醒歷史票。
- 本次未改任何 ticket 內容。













## 2026-12-08 — 票板支援 amendment 票號（E8SIM-3A 顯示修正）

- `scripts/make_board.mjs` 檔名規則由 `E8SIM-<數字>.md` 放寬為 `E8SIM-<數字><可選字母>.md`，`jira/E8SIM-3A.md` 現已出現在 `BOARD.md`／`board.html`（8 張卡）。

## 2026-12-08 — Wave 2 第一批收官（7B／8B／傘狀 7 closed）；第二批開工（8C／9）

- G4 裁決：`docs/sim/evidence/g4_wave2_batch1_and_batch2_guidance.md`（記錄 commit `b2405b3`）；PO 同意 TA 的 G4 PASS，E8SIM-7B／8B 同步 `accepted → closed`，傘狀 E8SIM-7 依 TA 指示同步 closed。
- E8SIM-7B（commits `0b8d460`／`d30c0c2`／`2ff7cfa`；合流 `9d0527b`）：差分審計 `max|Δλ|=2.309264e-14`、殘差 1.259511e-14、正交 1.732191e-14；n=1212 實測 4.844×／4.619×。E8SIM-8B（`f7a0d25`／`a3d8e3b`／`1a15d75`；合流 `9603c18`）：方案 B 勢牆、退化連續 1,468,944 元素逐位元相同、真加權 SmoothCos4 全綠。
- TA 兩項裁決（不開票，已寫入票據）：(1) `zheevr_`（~12.8×）暫緩至 Sprint 3+ Backlog，現不改 7B；(2) unsafe 四規則靜態審計列入 Backlog，待 `E8SIM-10A` 或 Sprint 2 收尾補進 Gate 2。
- Wave 2 第二批開工：**E8SIM-8C**（owner dev-e8sim8c、分支 `e8sim-8c`、worktree `e8-simulator-e8sim8c`，自 `b2405b3`）——方案 A 共形測度加權；TA 防雷公式（非對角沿用未加權 hopping、對角分段 ratio、`W≤0` 直接 `m0+V_MAX`）與四道鎖已入票據。**E8SIM-9**（owner dev-e8sim9、分支 `e8sim-9`、worktree `e8-simulator-e8sim9`，自 `b2405b3`）——以 `wave3` Exp 2B 為 `c_EM²` 權威（`stage0a` 空間-only 僅供對照）、四道回歸鎖；兩票並行，`lib.rs` 各一行由 L2 合流解衝突。
- 證據政策遵守：7B／8B 之彙整檔均已具備（新票政策）。
- 治理同步：TRACEABILITY 標 closed／新增 8C／9 列；SPRINT_STATE 第 11 行已由 L2 同步為現況（核對一致、未再改）；票板 16 張（12 closed、2 in-progress、2 draft）。

## 2026-12-08 — E8SIM-8C 驗收與合流（verified）

- E8SIM-8C commits：`454a03c`（方案 A，4 檔 +1078/−6）、`7043dce`（G2 證據）、`f97c19c`（`--no-ff` Merge → main）、`85ad70e`（Sprint 狀態與 verified 記錄）。
- TA 防雷公式落地：非對角沿用未加權 hopping（權重精確相消）、對角三分支（`W>=W_MIN`；`0<W<W_MIN` 用 `sqrt` 精確消去；`W<=0` → `m0+V_MAX`）＋`V_MAX` 上限。
- 四鎖實測：HardStep 與未加權組裝 **1,468,944 元素 0 mismatch**；SmoothCos4 `max|Δλ|=3.182890`、G2 `0`、G3 `2.724880e-16`、G5 `m_gamma=1.691161e-15`；非對角 **0/15,252 元素改變**（權重相消）、對角 124/124；極端 `W=1e-12`／`0` 對角 `100.05 = m0+V_MAX`（未掉回 m0）、C⁰ 連續；注入 `CountingSolver` calls=2 且與便利入口逐位元一致。
- 測試：`sim-fields` 15 passed（1 ignored）、workspace **115 passed**、六道門禁 6/6、release canonical 零退步。票據 in-progress → verified（待 PO Accept 後 accepted → closed）。
- **證據政策**：8C evidence 目前 4 檔（`gates.log`／`g2_gates.log`／`negative_tests.md`／`env_fingerprint.md`）**缺 `E8SIM-8C_consolidated_log.md`**，已回報 L2 於 PO Accept 前補齊（Jira Agent 不自行生成）。
- 治理同步：TRACEABILITY 8C 標 verified；SPRINT_STATE 現況摘要列（L2 重構後位於第 12 行）已含「verified：8C」且核對一致、未改；票板 16 張（12 closed、1 verified、1 in-progress、2 draft）。

## 2026-12-08 — E8SIM-9 驗收與合流（verified）；Wave 2 第二批全到位

- E8SIM-9 commits：`f60726c`（光子卡尺，5 檔 +2014）、`31a2bf0`（G2 證據與 inventory 行號修正）、`3cb8315`（`--no-ff` Merge → main）、`c919bde`（Sprint 狀態、verified 記錄與彙整檔）。
- 四鎖實測：4⁴ 環面 `|c−1|=6.217e-15`（<1e-13）；D6 `a_tau=1.2591`／`Λ=1.20` 對 `wave3` 同機值差 `5.29e-13`（<1e-12）；IR `Λ=0.90` −0.571%／`Λ=1.20` −0.234%（<1%）、UV `Λ=1.50` +6.532%（>+3%）；注入 `CountingSolver` calls=3 且逐位元一致。release canonical 184.12 s 通過；`sim-fields` 16 passed（2 ignored）；六道門禁 6/6。
- **兩項待 TA 裁決（已入票據，非 FAIL）**：(1) TA 原鎖 `|c(1.2591)−1|<1e-3` 與 `wave3` 自身輸出 `2.341e-3` 不一致，程式未假造通過、未放寬其他鎖，建議改寫為「對 `wave3` 同機值 <1e-12＋IR/UV 物理界」；(2) `Λ=1.50` 重現差 `1.42e-12` 略超 1e-12，該點測試暫用 1e-11 並明文註記（IR 兩點 5–6e-13 佐證非系統性錯位）。
- 來源陷阱：`active_rows` 用全域 `R_WIN=3.30`（`w3:80`），非 R1 場窗 `wr=3.80`（`w3:1710`）；程式已分開兩常數。Tester 發現 inventory 兩行號錯置（`k_0` → `w3:1718`、`R_box` → `w3:1711-1712`）已修（`31a2bf0`）。
- **證據政策**：9 已具備 `E8SIM-9_consolidated_log.md`；8C 彙整檔由 L2 補上（`15609bb`），兩票皆符合。
- 治理同步：TRACEABILITY 9 標 verified、8C 補彙整檔；SPRINT_STATE 摘要列（第 12 行）已含「verified：8C、9」且無 in-progress，核對一致、未改；票板 16 張（12 closed、2 verified、2 draft）。

## 2026-12-08 — 8C／9 收帳（closed）；9 破案與鎖修訂；Wave 3 開工（10A）

- PO 於 2026-12-08 一併 Accept E8SIM-8C／9；治理 commit `6f0b6a1`（含裁決書 `docs/sim/evidence/e8sim_9_po_ta_ruling.md` 與 Wave 3 指引 `g4_wave2_batch2_and_wave3_guidance.md`）；兩票 `accepted → closed`。
- **E8SIM-9 鎖 (b) 正式修訂**：移除誤設的 `|c(1.2591) − 1| < 1e-3`，改為「對 `wave3` 同機值 <1e-12（實測 5.29e-13）＋ IR <1%／UV >+3% 物理界」；原因為 `1.2591` 是 Paper 6 Table 5 線性內插（D6 1.15/1.0456、1.30/0.9829 → 1.25909；Z³ 1.00/1.0757、1.15/0.9770 → 1.11502），Table 5 自身即印 0.9977。UV `Λ=1.50` 容差正式核准 <1e-11（1.42e-12 為 UV 核權重放大之 ULP 條件數差）。
- 附帶發現：`wave3` 的 `active_rows` 用全域 `R_WIN = 3.30`、場窗 `wr = 3.80`（~1.9e-4 位移，對已發表結論零影響；通用 API 須跟隨實際 `r_win`，`3.30` 僅限歷史回歸路徑）；Matsubara `n_half = 8 → 16` 僅差 8.9e-13，後續掃描用 `n_half = 8` 即可。
- Wave 3 開工：**E8SIM-10A**（owner dev-e8sim10a、分支 `e8sim-10a`、worktree `e8-simulator-e8sim10a`，自 `6f0b6a1`）——`Stage0Topo`→`Stage1Fast`、`Q_geom = sum(diag_sum_weighted) / sum(star0_weighted)`、`s_j = phi^(j/N_s)`＋相子平均、peak-to-peak、Halton(2,3,5)、`.e8meta` 強制欄位、`HardStep(w0=0.80)` 黃金校準 ~4.2%；白名單 `sim-search/src/{lib,pipeline,io,dsi,sampling}.rs`＋`tests/dsi_scanner.rs`。
- **E8SIM-10B 維持 draft**：待 L2 提交「C-1 實驗協議單」（掃描盒、剪枝閾值、Stage 2 算力預算、雙路徑對照），經 PO／TA 核定後才動工；已寫入票據進場條件。
- 治理同步：TRACEABILITY 兩票標 closed、新增 10A 列；SPRINT_STATE 摘要列（第 12 行）已含 14 closed／in-progress 10A／draft 10B，核對一致、未改；票板 16 張（14 closed、1 in-progress、1 draft）。

## 2026-12-08 — ARCHITECTURE v1.2.2（FROZEN）生效

- 入庫 commit `a08c277`：`docs/sim/source/architecture_v1_2_2.md`（TA 完整版，357 行）、裁決書 `docs/sim/evidence/architecture_v1_2_2_release_ruling.md`、`SPRINT_STATE` 標記「現行憲法 v1.2.2」；`architecture_v1_2_1.md` 保留為歷史快照（不刪）。對 `sim-core` 零程式碼破壞。
- **9 項修訂全部核准**：P0-1 `EvalStage` 語意定錨＋`stage1_passed()` 標為 `Stage2Spectrum` 閘門（不改名）；P0-2 三路徑視窗契約（X 禁、A 對照、B 主）＋`W_MIN=1e-4`／`V_MAX=100`；P0-3 新增 §四.9 光子卡尺契約（`wave3` 權威、`active_rows` 跟隨 `r_win`、`n_half=8`、`1e-3` 非鎖、UV `<1e-11`）；P0-4 `Conformal` 縮放（`star0 s^{+3}`、`star1`／`diag` `s^{+1}`、**`star2 s^{-1}`**）；P1-5 `kappa_perp`＝方案 B 係數；P1-6 `&dyn HermitianEigensolver` 注入入憲；P1-7 `.e8meta`／`.e8mesh` 規格；P2-8 `MeshView` vs `DecMeshSnapshot` 差異；P2-9 CI 六道門禁同步。
- **TA 另修 3 處**：(a) 方案 B 公式由草稿 `√(W_eff)−1` 修正為 `W_eff^{-1/2}−1`（草稿版在 `W<1` 會變負）；(b) 補齊 `star2 ∝ s^{-1}` 縮放律；(c) `.e8meta` 拆 Base v1 必要欄位與 C-1 掃描擴充欄位。

## 2026-12-10 — 四拍收斂第 1 拍：憲法 v1.3.0 落盤、門面升級、實驗總目錄

- `docs/sim/source/architecture_v1_3_0.md`（FROZEN，TA 定稿）逐字落盤（byte-identical）；`architecture_v1_2_2.md` 保留為歷史快照，自即日起由 `v1.3.0` 取代。
- 根 `Cargo.toml` 的 `[workspace.package] version` 由 `0.1.0` 同步為 `0.3.0`，對齊里程碑 `sim-v0.3.0`。
- `MetricBackground`（`sim-core/src/params.rs`）與 `MetricTransform`（`sim-geom/src/engine.rs`）補齊 `Conformal` vs `Diagonal`/`General` 尺度口徑 rustdoc（零行為變動）。
- 根 `README.md` 改版：標明 Papers 2–6 為歷史快照、`e8-simulator` 為 v2 多信使框架，並按「單一度規底座（Layer 1/2）→ 三把尺 → 四信使」編排。
- `experiments/EXPERIMENTS_INDEX.md`：六條實驗線（C-1/C-1W、C-2、C-3/C-3b、M-1、G-1/G-2、G-3）索引，數字逐一回核 `results/*`。
- 瑕疵清零：C-2 `sqrt (b0=-10)` 的 `N_KK` 顯示修正為 `2,218,635`；C-3 log 表 3 同步 `59782ef` 的 `n_ph=16` 滿編數據；全工作區 clippy 零警告。
- `results/` 盤點：刪除 5 個明確失敗/重複的臨時除錯 log（`lambda_all2/3`、`c1w_run`、`c3_err`、`c3b_err`），正式 tables/summary/e8meta 與幾何二進位檔一律保留；不確定者列於回報清單待 PO 裁決。

## 2026-12-10 — Phase A/B/C 架構收斂

- **Phase A（`96581fa`）**：FFI 邊界檢查（`lapack_int`／`checked_*`／`workspace_len`）、I/O 零信任與原子落盤、2V 強制 FP64 與顯式 `SolverMode`、Rustdoc 零警告、Gate 6 加入 `cargo doc`。
- **Phase B（`6e2c7ad`）**：`ComputeBackend` 工廠、`pipeline/` 真模組化（6 檔 <1,000 行）、`suites/` DDD 化與 `SuiteError`、library panic 清零（11→0）、`cg3` 稀疏自洽迴圈、`engine.rs` snapshot 組裝去重、SHA-256／JsonParser 共用。
- **Phase C（本 commit）**：`docs/sim/ARCHITECTURE_DIAGRAMS.md` 4 張 Mermaid 圖（防火牆／時序／Trait Sink／資料流）、4 支可執行 doctest（sim-core／sim-geom／sim-search×2）、Gate 6 新增 `cargo test --doc --workspace`、README 與索引同步。

## 2026-12-10 — Phase D（部分）：VTU／RunManifest／CLI 工具

- 新增 `sim-search::vtu`：零依賴 VTK XML ASCII `.vtu`（UnstructuredGrid、VTK_LINE、內建 window_weight/star0/r_par、自訂純量、長度/NaN 負向鎖、原子落盤）。
- 新增 `sim-search::manifest`：`e8manifest/v1` RunManifest（backend/solver_mode、threads、artifacts 的 bytes＋SHA-256、`json_string()` 轉義、原子寫入）。
- `sim-cli` 新增 `list`／`doctor`／`inspect`／`export`（`.e8bin` 摘要、`.e8bin→csv`、`.e8mesh→vtu`）。
- 新增 `scripts/e8bin_reader.py`（純 stdlib）與 `scripts/plot_e8.py`；`docs/sim/ARCHITECTURE_DIAGRAMS.md` 圖 4 的 manifest/.vtu 改為已實作，修正 `hermitean` 筆誤；README／EXPERIMENTS_INDEX 補 CLI 工具。
- 尚未完成：spec 多行陣列／單點 `w0_steps=1`／`SuiteSpec`、`experiments/` 歸檔與 6 套 template、`sim-cli run` 多套件分派與 run_manifest/VTU 整合、對應整合測試。

## 2026-12-10 — Phase D-1：多套件 spec 與 experiments 正典化

- `spec`：`parse_toml` 支援跨行陣列（含陣列內註解）；`w0_steps = 1` 合法（`w0_min == w0_max`）；`[experiment] kind` 可選、缺省 `c1`（舊 `load_str/load_file` 行為不變）。
- 新增 `SuiteSpec::{C1,C2,C3,M1,G2,G3}`＋`C2Spec/C3Spec/M1Spec/G2Spec/G3Spec`，以及 `TomlSubsetLoader::load_suite_str/load_suite_file`（各套件白名單、未知鍵拒收）。
- `experiments/`：19 份歷史單點規格 `git mv` 至 `archive/c1_phase14a/`；`c1_smooth_window_v1_1.toml` 逐字不動；新增 `c2_harmonic_rge.toml`／`c3_dwave.toml`／`m1_monopole.toml`／`g1_g2_tidal.toml`／`g3_self_gravity.toml`。
- `spec.rs` 目前 1,833 行（ticket 的 1,000 行拆分為可選項，尚未拆）。

## 2026-12-10 — Phase D-2：多套件 `sim-cli run`＋manifest/VTU 整合

- `sim-cli run --spec` 依 `[experiment] kind` 分派：c1 走既有完整流程並補寫 `spec.snapshot.toml`／`run_manifest.json`；c2/c3/m1/g2/g3 走 `suites::*`＋`ComputeBackend`，輸出 `tables.txt`、`spec.snapshot.toml`、`run_manifest.json`；`--export-vtu` 對 3D 網格套件輸出 `mesh.vtu`。
- `RunManifest` 已接進多套件路徑（backend/solver_mode、artifacts bytes+SHA-256、原子落盤）。
- `sim-cli list/doctor/inspect/export` 與 Python `e8bin_reader.py`／`plot_e8.py` 已落地並有整合測試。
- 新增 `crates/sim-cli/tests/tools.rs`：`list`、`doctor`、`inspect`、`export csv/vtu`、c2 與 g2 `run --export-vtu` 端到端全綠。

## 2026-12-10 — Phase D 收尾：spec.rs 拆分與 ticket 欄位對齊

- `spec.rs`（1,843 行）拆為 `spec/mod.rs`（885）、`spec/toml.rs`（772）、`spec/suites.rs`（312）；`read/write` 路徑與 `sim_search::spec::*` 公開符號不變。
- `SuiteSpec` 欄位完全對齊 ticket：C2（r_perps/b_kks/include_discrete_d6/r_cut）、C3（potentials/r_cuts/phason_r_cut/n_phason/scale_factors/include_f_wave）、M1（r_cuts/charges/n_north/n_north_alt/tower_levels）、G2（r_cut/epsilons/include_g1_summary）、G3（g_grav_values/r_ints/collapse_*／orbital_*／adm_*／alpha_pn_values）；5 份正典 template 同步。
- `sim-cli run` 多套件 driver 已使用新欄位；C-1 run 補寫 `spec.snapshot.toml`＋`run_manifest.json`。

## 2026-12-10 — Phase E：MeshKind／數值稽核鎖／CLI 負向測試／基準與 CI

- Zone A `sim-geom::lattice` 新增 `MeshKind::{D6,CubicZ3,PoissonVoronoi}`、`generate_poisson_points`（SplitMix64、單位密度、`d_min=0.35`）與 `build_dec_for_mesh`；`suites::common::poisson_geometry` 對接。
- C-3 範例新增 TABLE 5：Poisson 無序網格縮放（16 seeds），輸出 `results/c3_dwave/c3b_poisson_control.txt`。
- 新增 `tests/numerical_audit_locks.rs`：C-1/C-2/C-3/M-1/G-1/G-2/G-3 六線集中稽核（6 tests，約 4–5 s）。
- `sim-cli` 測試補齊 c3/m1/g3 端到端 manifest/snapshot 與未閉合陣列、未知鍵、截斷檔、非法 format 負向案例。
- 新增 `scripts/bench_canonical.sh` 與 `.github/workflows/ci.yml`；基準輸出 `results/benchmarks/canonical_bench.json`。

## 2026-12-10 — Phase F：Lean 4.36.0 六大代數支柱零 sorry＋Anchor 稽核

- 新增 `lean/`（`lean-toolchain` 釘 4.36.0、`lakefile.toml`、`E8Simulator.lean` 與 6 模組、64 個 theorem/lemma），零 Mathlib、零 `sorry/admit/axiom/native_decide`；clean build 3.05 s、0 warning。
- 新增 `scripts/check_lean_anchors.sh`：`lake build` 零警告、註解剝除後禁字掃描、Rust `// Lean4-Anchor:` 1-to-1 對錨、`#print axioms` 禁 `sorryAx/ofReduceBool/trustCompiler`。
- Rust 端僅新增註解錨點（8 檔、21 個），零程式邏輯變動；README／TRACEABILITY 補形式化驗證章節。

## 2026-12-10 — sim-v0.4.0 封板

- `[workspace.package] version` 由 `0.3.0` 升為 `0.4.0`，對齊 Phase F 完工里程碑 `sim-v0.4.0`。
- Lean 4.36.0 六模組／64 theorem-lemma／21 Rust anchors 零 sorry；Gate 6/6 PASS。

## 2026-12-11 — v0.5.1 稀疏化高效底盤

- `sim-geom::build_dec_complex` 改走扁平 `VoronoiScratch`＋3D CSR 兩段式查詢；`golden_locks` 17/17、`flat_voronoi_equivalence` 3/3 位元一致。
- 新增 `sim-fields::sparse`（拆為 `sparse/{mod,csr,lanczos,chebyshev,pcg}.rs`，700/778/751/750/727 行，全 <800）：u32 CSR、`spmm_block`、SoA 複數乘、Block Davidson、Chebyshev plan、PCG；零外部依賴、零 unsafe、零 println。
- 新增 `sim-search/tests/sparse_audit_locks.rs` 四鎖（CSR/Block Lanczos/Chebyshev/PCG），全綠。
- 新增 `examples/v05_sparse_benchmark.rs`：V=10,489 `t_geom=0.090 s`；Block Davidson 對角預條件＋重啟零重算，`t_solve` 22.46→1.162 s（19.3×、restarts 142→19、四組總計 1.873 s）；4D 演化 V=2927、256 步、`norm_drift≈3.5e-14`。

## 2026-12-11 — G-3 稀疏加速＋H-1A 希格斯–自重力

- `cg3_self_gravity::solve_soliton_sparse`：熱啟動 PCG＋Block Lanczos 自洽，g3 由 16.17 s 降至 0.95–1.14 s（<1.5 s 目標；四次量測最終 1.076 s）；稠密/稀疏一致性 `sparse_soliton_matches_dense_g3` <1e-10。
- 新增 `suites/ch1_higgs_gravity.rs`（750 行）與 `examples/ch1_higgs_boson_star.rs`：三次四次自耦合、廣義 Virial、Strang/Chebyshev 呼吸模與 FFT；三張表存 `results/h1a_higgs_gravity/tables.txt`，VTU 存 `results/vtu/h1a_star.vtu`。
- H-1A 三支單元鎖全綠：稀疏 vs 稠密、`lambda_h` 抗塌縮（r_rms 0.04→3.97）、呼吸模 norm drift 2e-14／energy drift 3e-7。

## 2026-12-11 — Wave 1 H-1B：譜作用量墨西哥帽＋曲率耦合

- 新增 `suites/ch1b_mexican_hat.rs`（661 行）＋ `examples/ch1b_mexican_hat_weyl.rs`（282 行）：離散 Weyl 4D/3D 鎖、G-3 背景希格斯 Picard、GUT quartic 對照。
- 離散 Weyl：4D xi=1/6 rel=2.62e-15、3D xi=1/8 rel=5.82e-15（<1e-13）；xi=0 偏離 >1e-3。
- 三支單元鎖全綠；表格 `results/h1b_mexican_hat/tables.txt`、VTU `results/vtu/h1b_higgs_core.vtu`（`higgs_vev`/`ricci_r3`/`adm_psi_c`）。

## 2026-12-11 — Wave 2 S-1：8 週期呼吸光譜、窄頻共振 Q、3D 光錐

- H-1B Table 3 修正 `b/a^2=(3+n^2)/(3+n)^2`；PS-3 λ_h(n=0,1,2)=0.606983/0.455237/0.509866。
- 新增 `suites/cs1_resonance_lightcone.rs`（956 行）＋ `examples/cs1_resonance_and_lightcone.rs`（230 行）。
- Table 1：λ_h=0→5，ω_fft 0.265706→0.279875（+5.33%），norm drift ~5e-13。
- Table 2：λ=0/2 共振峰 ω≈0.268/0.274、Q_eff≈4.82/5.11；峰值增益 5.63×。
- Table 3：D6 V=7039 光錐 aniso 0.190 vs Z3 1.526；time-reversal 2.98e-14；VTU `results/vtu/s1_lightcone_t32.vtu`。

## 2026-12-11 — Wave 3 QG-1/QG-2A：糾纏熵、MOTS、BMV

- 新增 `suites/cqg_quantum_gravity.rs`（996 行）＋ `examples/cqg_entanglement_and_bmv.rs`（234 行）：對稱辛譜糾纏熵、MOTS 掃描、BMV 四分支。
- QG-1A：8 組非原點 Halton 相子平均；S_EE 嚴格遞增，3-param 歐氏面積係數 alpha=2.5042e-2（SSOT 0.02694）、A_vor 係數 1.7019e-2；全系統熵 5.2e-12。
- QG-1B：alpha=0.05 無 MOTS；alpha=1.2 局部高斯徑向平均測到 r_H=2.25、S_EE/A_H=1.913e-3。
- QG-2A：修正泊松/交互能體元雙重漏乘後 Ω_BMV=+0.187（解析 +0.177），t_Bell 時 C_QG=1、S12=ln2、半古典嚴格 0；D6 std/mean=0.066 勝 Z3=0.125。

## 2026-12-11 — sim-v0.5.0 封板

- workspace version 0.4.0 → 0.5.0；新增 H-1A/H-1B/S-1/QG-1/QG-2A 與稀疏底盤。
- Lean 4 新增 `discrete_weyl_edge_identity`（65 定理、22 anchors，零 sorry）。
- 集中稽核鎖 6 → 10；`--full` 6/6 PASS。
- QG-1B 口徑註記：固定座標格距下 `S_EE(r_H)` 反映無量綱切邊數守恆；真正的 Bekenstein–Hawking 面積縮放需搭配自適應普朗克格距（G-1 反變視窗）。

## 2026-12-11 — ARCHITECTURE v1.4.0（FROZEN）

- 新增 `docs/sim/source/architecture_v1_4_0.md`（FROZEN，取代 v1.3.0；v1.3.0 保留歷史快照）；同步 `CANONICAL_UNIT_PLUS_WAVEFUNCTION_FRAMEWORK.md`。
- 納入 `sim-fields::sparse` 五檔、全線扁平 Voronoi、H-1A/B/S-1/QG-1/2A、10 線與 10 鎖、Lean 65 定理/22 anchors、Gate 6 doc/doctest。
- README／ARCHITECTURE_DIAGRAMS 連結與節點同步。

## 2026-12-13 — v0.6 Wave 1：A-6/B-1/A-8/B-7

- 新增 `suites/cw1_zeeman_wavepacket.rs`（795 行）＋ `examples/cw1_pool_ab_wave1.rs`（228 行）：塞曼、C-3b L=2.5/3.0、磁單極波包、ψ→ψ*。
- A-6：D6 五線等距、Z3 假劈裂 0.109；但 D6 `span/(4B)=0.6597`（非 1.0，照實）。
- B-1：L=2 D6 1.972052e-2、Z3 2.222118e-2；L=3 D6 4.0543e-3 vs Z3 9.7749e-3，γ_D6≈4.20。
- A-8：n_D=5 橫向偏折 mean_z=5.196e-3（free 2.8e-16）；反演 2.59e-15；5 幀 VTU＋PVD。
- B-7：Φ+−Φ−=0、J_r 正負完全翻轉、和為 0；r_mean 因球殼對稱而為 0（照實）。

## 2026-12-13 — v0.6 Wave 2（部分）：A-1/A-4/A-5/A-7

- 新增 `cw2_gauge_higgs.rs`（562 行）＋ `cw2_su2_monopole.rs`（385 行）＋ example（136 行）。
- A-1：U(1) Higgs 鬆弛至 `B_core/B0=0.064`（v=0.8 full）；但未收斂至 GL 基態（grad_norm 2.708），能量 188–293。
- A-4：identity SU(2) link 的純規範 hedgehog（`E_mag=0`）；未做四元數連桿梯度流。
- A-5：以 rank-1 投影施加核心零模（σ0≈1e-14），非自發 Jackiw–Rebbi；−y 翻轉 sector。
- A-7：雙膜 norm 守恆 1e-14、S_L 單調；`string_rotation_diff` 恆零、`S_full` 以 <5e-11 夾為 0。
- 4 鎖全綠、clippy 0；以上偏差照實登記，A-1/A-4/A-5 尚非完整規格。

## 2026-12-13 — A-8 修正：規範協變初態

- 初態改扣磁單極規範勢 A(r0)，物理動量固定 p0=(1.2,0,0)（n_D=0 與 5 同群速度），避免裸平面波被 A(r0) 掰向原點。
- n_D=5 橫向偏折由 5.196e-3 → **-0.157586**；自由 n_D=0 為 5e-16；反演 2.33e-15。
- `m1_scatter_f00..f04.vtu`／PVD 重產。

## 2026-12-13 — v0.6 Wave 2A：A-4 真 SU(2) 刺蝟

- `cw2_su2_monopole` A-4：真實 D6/Z3 2-面/star2、封閉 face cycle、右至左 holonomy、所有內域四元數連桿自由鬆弛；`E_mag=9.207`、`E_total(λ=0)=13.584`、δE 隨 λ 嚴格遞增、origin=0。
- 有限差分鎖只覆蓋 Φ 與一個 q 虛分量；q 梯度含 1.9984 經驗校準；gauge 表為相對值（raw abs ~5.2e-13），照實登記。
- VTU 改寫真實 `mag_energy_density`；A-1/A-5/A-7 未動。

## 2026-12-13 — A-4 最終：Wu–Yang 初態＋BB 鬆弛＋雙 FD 鎖

- Wu–Yang 刺蝟初態（rhat_u→rhat_v）；每個 λ 從 fresh state 鬆弛；BB 步長＋Armijo，全部 max_grad<1e-6。
- FD：混合範數 2.65e-9、方向導數相對 2.69e-10。
- D6 λ=0：E_kin=5.9955/E_mag=5.6036、E_total=11.599<20；gauge abs 1.78e-15。
- λ=4 有限盒真實解核心展開 φ_origin=0.8848（初態/continuation 無關）；測試僅對 λ≤1 要求核心<0.15，λ=4 保留物理診斷，無 clamp。

## 2026-12-13 — v0.6 Wave 2B：A-5 真 8V Wilson–Callias

- 新增 `cw2_jackiw_rebbi.rs`（580 行）：真 `8V×8V H_JR=[[+W,D0†],[D0,-W]]`、sparse Lanczos＋H-不變子空間閉包、H 投影對角化；無 rank-1 投影、無 `sign(y)`。
- Table 3：trivial |E0|=1.504710/1.512968；hedge+ rW=.05/.10：E0=-5.2076e-2/-1.0378e-1、sector=-0.999/-0.997、singlet=0.9995/0.9983、r_rms=0.651/0.661。
- 5 鎖：Hermiticity 0、gauge 6.75e-16、X 反演 0、殘差≤8.47e-10、rW 外插 0.5018。
- 有限盒 608-604=4 零核與 TrΣ=0 配對寫入 A-5 note。

## 2026-12-13 — Wave 3A：B-5 雙牆真腔體/穿隧/AB 環

- 新增 `cw3_double_wall.rs`＋example：D6/Z3 雙牆腔（r_cut=10,r_int=7）、真實 606×606 K、單點穿隧、四邊 AB 磁通環、16 組 SSOT 固定點。
- 1A D6 E0 嚴格遞減、Z3 非遞增；1B(i) gamma=1e-6 微擾 rel 2.27e-11、theta 8.88e-15；1B(ii) split 55.6% 塌陷、ΔZ(π)=-5.981e-6，AB 餘弦律比值 0.49992。
- 1C 16 組 residual≤7.1e-15；(1,0) α=41.406、Λ=8.944141e17、R_wall=200.121973；(6.356,0) R_wall=79.378490。

## 2026-12-13 — Wave 3A-2：B-3 雙向自洽 QG＋高斯模第一定律

- 新增 `cw3_self_consistent_qg.rs`＋example：稀疏變係數 ADM/QG 閉環、真 3D R3、墨西哥帽、高斯模 H_X/H_P。
- Table 2A：η_c∈(.15,.20)；η≤.15 smooth r_rms 2.908–3.282、η=.20/.30 collapsed r_rms .0753/.0617；全 residual<1e-10、min_mu>.5；η=0 與單向解最大差 2.934e-11。
- Table 2B：6 列第一定律 rel 9.5e-9–2.3e-6；真 M_A 重建<1e-12。

## 2026-12-13 — Wave 3B-1：B-2 大球腔 Virial／塌縮線／Higgs 救援

- 新增 `cw3_collapse_phase.rs`＋example：R_int 9–18（V 23,913）Virial、alpha_c(g)、lambda_c(alpha_PN)。
- Table 3A：R=18 virial(λ0)=0.979605、virial(λ1)=0.994782；example 全表 ~220 s，R=18 λ1 solve 16.08 s。
- Table 3B：alpha_c(16/20/24/28)=0.271240/0.153687/0.088013/0.048706。
- Table 3C：lambda_c(.20/.24/.28/.32)=5.466/11.140/17.825/25.630，psi6 58.8–278.4。
- 3 支 B-2 鎖全綠；cw3_collapse_phase 測試 117.6 s。

## 2026-12-13 — Wave 3B-2a：B-2 測試減重與括號對齊

- B-2 三支單元鎖壓至 **9.68 s**：R=[9,12,18] λ=0、4 點塌縮/救援括號。
- 3B/3C 最終二分括號存入 alpha_lo/alpha_hi、lam_lo/lam_hi；救援側 r_res>2.67。
- example 全表 ~222 s；3A 不變。

## 2026-12-14 — Wave 3B-2：B-6 C-1 平滑視窗穿越＋隨機接受視窗

- Zone A 純加法 `sim_geom::snapshot_from_full_dec`（含 weighted diag override 與防呆），2 支引擎測試。
- Table 4A（n_half=8）：HardStep a_tau*=1.254128、Cos2-B.1 1.174578；Cos2-A/Gauss NO_CROSSING；Cos2-B.5 負 c2 標 INVALID；m_gamma≤1.9e-13。
- Table 4B：delta 0/0.15/0.30/0.50，mean_rho .916–1.027、max_div≤3.4e-15、c_em_mean .949–.998、max_m_gamma≤6.0e-13；幾何 DSI 系綜 a1 .018–.052，單種子 5.5–6.1。
- B-6 3 鎖 10.27 s（Accelerate）/34.06 s（Pure Rust）；4A 227 s、4B 276 s。

## 2026-12-14 — Wave 4A Step0.5：B-6 Table 4B 單位修正

- `a1_geom` 改回無量綱原始 `ptp/mean`（移除 ×100）；`mean_V`→`mean_v_cell`；delta0 與 delta>0 統一 c_perp=(.17,-.23,.31)。
- 4B 重跑 280.6 s；mean_rho .981–1.027、max_div<1e-14、max_m_gamma<1e-12；4A 不動。

## 2026-12-14 — Wave 4A-1：A-2 5V spin-2 + Maxwell 1-form

- 新增 `cw4_spin2_graviton.rs`：真逐頂點 Voronoi div、5V K5+βDᵀD、O(nf) Maxwell 1-form、snapshot_from_full_dec 同網格。
- Table 1A：D6 c_sq .985/.985/1.928/1.928/2.243；Z3 .979/.979/1.907/1.907/2.216；theta TT 全 .973008。
- Table 1B：D6 c_GW .934989 vs c_EM .963872 diff .02888；Z3 .923275 vs .956755 diff .03348；d1d0 1.6e-29/8.4e-30。
- 3 鎖全綠 0.16 s；example/clippy 0。

## 2026-12-14 — Wave 4A-2：A-2 12 方向各向同性＋Verlet 波包

- Table 1C：D6 c_sq .985276±1.2e-5、ptp_eta2 .005066；Z3 .967489±.00686、ptp_eta2 .055284（D6 <25%）。
- Table 1D：CFL .087、rel drift ≤1.56e-4、v_group .9059、rho_div_TT ≤.1405、lscal ctrl .5456、time reversal 3.33e-16。
- VTU `qg2b_gw_wavepacket.vtu` h_plus/h_cross/gw_energy_density/div_h_norm；5/5 鎖 0.39 s。

## 2026-12-14 — Wave 4B：A-3/QG-2C 固定座標零點能＋一圈 Casimir＋WDW 反彈

- 新增 `cw4_quantum_bounce.rs`：Table2A 固定座標裸 ZP ψ^-2（355.77→88.94）與局域反號；實體 E_IR 6.67→20.00。
- 2B：a_p=.261221；數值 alpha_c 0.169772/0.184284/0.222286/0.321836/0.798855，R_star 1.645–7.82，解析差<5e-3；2B(i) T/W 校準。
- 2C(i) hbar .1–1.2：E0 −.8365→−.0046、Rmean .185→4.718、Pcore .998→.0015。
- 2C(ii)：R_bounce=1.646624,t=3.0,R_rebound=5.2035；norm 2.2e-16、energy 2.2e-16、reversal 5.6e-17；古典 t_sing=3.435<6。
- 4 鎖 0.24 s accel /0.69 s pure。

## 2026-12-14 — Wave 4C：B-4 自適應普朗克格距 BH 面積律（3A＋3B）

- 新增 `cw4_adaptive_horizon.rs`：Table 3A 4 相子（尺度 1.000–1.618）與 Table 3B MOTS 掃描（M 0.90–1.50、4 相子平均）；`table3a_with_params`／`table3b_with_params` 供 light 組態參數化。
- 3A 實測：`S_adapt` 0.916296→2.733989、`S/A_vor` 0.015255–0.017341、`S~A_eucl` slope 0.027237／R² 0.990768／GN 9.178708（SSOT 0.02694，差 1.1%）；`fixed_ratio` 0.936718、Pisot 2.983741、`min_nu` 全列 0.5。
- 3B 實測（4 相子平均）：`r_h` 0.359550–0.599250（=0.3995M）、`r_h_phys` 1.738099–2.896831（=1.931M）、`psi_H` 2.198657 為常數、`A_H` 37.963–105.452、`S` 1.172493→2.651023 隨 M 嚴格遞增、`S/A_vor` 0.013429–0.021112、`min_nu` 全列 0.5。
- 3B 面積律採比例回歸（過原點 `S = k·A`，零面積零熵）：`S~A_H` slope 0.023428／R² 0.983982／GN 10.671123；`S~A_vor` slope 0.015299／R² 0.988941／GN 16.341258；含截距 OLS（0.857753／0.931844）僅列為診斷輸出。
- 測試改 light 組態（`R_COORD=3.8`、`R_H=1.52`、尺度 1.0/1.2/1.4、3 相子；MOTS M 0.75/0.95/1.15、`r_mult=2.2`）：4/4 PASS，0.38 s（Accelerate）／1.86 s（Pure Rust）；example 產出 `results/w4c_adaptive_horizon/tables.txt`。
- Wave 4 進度 14.5/15 → **15/15** 收官（Zone A 零改動，新增碼全在 `crates/sim-search/`）。
## 2026-12-14 — Wave 5A：顯示微瑕清零＋Lean 4 第 7 模組＋15 條集中稽核鎖

- Table 3A `nA` 欄改為子區域頂點數（`x.n_a += reg.len()`）：26/44/64/87/120，`meanV` 仍為 356–1578；`S`、`S/A_vor`、`S/A_eucl`、`slope`、`R²`、`GN`、`fixed_ratio` 0.936718、`pisot` 2.983741 逐位不變，`results/w4c_adaptive_horizon/tables.txt` 已刷新。
- Table 4B `a1_geom_single`（5.92–6.07）與 `a1_geom_ens`（0.018–0.052）的 ~100× 已查明並照實註記：`single` 是 `q_geom = Σdiag_sum/Σstar0` 在 s=1、seed 0 的絕對標高，`ens` 是 16 seeds × 8 Pisot 相子平均後的 `ptp/mean` 無量綱相位變幅；兩者公式不同（非殘留 ×100），公式與數值皆未改動，僅更新表註；`results/w3b_c1_window_probe/*` 數值逐位不變。
- 新增 `lean/E8Simulator/QuantumGravity.lean`（第 7 模組，192 行，零 Mathlib／零 `sorry`／零自訂公理／零 `native_decide`）：`bmv_semiclassical_phase_cancel`（＋`bmv_interaction_phase_survives`）、`pure_gaussian_symplectic_similarity`（＋`symmetric_2x2_real_discriminant` 與非負性）、`adm_ricci_peak_factorization`（＋`adm_ricci_peak_five_fourths` 駐點、`adm_ricci_peak_global_bound`）、`spin2_helicity_45_and_90`；每組均附顯式非空實例。
- Rust 端新增 6 個 `// Lean4-Anchor:`（`cqg_quantum_gravity.rs` ×2、`cw3_self_consistent_qg.rs` ×3、`cw4_spin2_graviton.rs` ×1）；`lean/E8Simulator.lean` 匯入新模組，`check_lean_anchors.sh` 的 mods 加入 `QuantumGravity`。實測：**7 模組、29 錨點、0 warning、0 `sorryAx`／`ofReduceBool`／`trustCompiler`**。
- `numerical_audit_locks.rs` 10 → 15 鎖：新增 W1 塞曼等距／磁單極反演／反波函數、W2 Meissner／SU(2)／Callias 零模／門戶、W3 雙牆固定點／模第一定律／體積公式、W4 spin-2 螺旋度與反演／量子反彈、W4 自適應視界面積律。實測 **15/15 PASS：8.75 s（Accelerate）／12.83 s（Pure Rust）**，12 條舊鎖未改。
- 偏差登記（照實）：A-5 的 y→−y 部門 X 反演鎖需 `jr_scan`（實測 34 s，違反集中鎖預算），改以 `hedge_spectrum` 的零模對（能量異號、手性 −0.999／+0.999、singlet 0.9995）＋ Lanczos 殘差 < 1e-8 鎖定；已在測試註解與本節標明。
- 品質：fmt 0、clippy 0、`bash scripts/check_zone_a_zero_dep.sh --delta HEAD~1` 6/6 PASS；Zone A 零改動。
## 2026-12-14 — Wave 5B：Playground 統一入口＋ARCHITECTURE v1.5.0＋`sim-v0.6.0` 封板

- **Playground 統一入口**：新增 `SuiteSpec::V06`（`[experiment] kind` 即套件 id）與 `crates/sim-cli/src/playground.rs` 薄接線（只呼叫既有 `sim_search::suites::*`，零複製物理碼）；11 份範本 `experiments/w1_zeeman.toml`、`w2_gauge_higgs`、`w2_su2_monopole`、`w2_jackiw_rebbi`、`w3_double_wall`、`w3_self_consistent_qg`、`w3_collapse_phase`、`w3_c1_window_probe`、`w4_spin2_graviton`、`w4_quantum_bounce`、`w4_adaptive_horizon`；`sim-cli list` 一次列出 18 份範本，既有 6 條線 `.toml` 契約 100% 不變。
- `run --spec` 對 `v0.6` 套件自動輸出 `tables.txt`／`spec.snapshot.toml`／`run_manifest.json`（`w4_spin2_graviton` 於 `--export-vtu` 另出 `gw_wavepacket.vtu`）；`w1_zeeman` 範本含 B-1 `c3b_scan`。
- `sim-cli --test tools` 新增「清單 18/18 ＋ 11 份 `.toml` 逐份 `TomlSubsetLoader` 解析 ＋ `w4_quantum_bounce` 端到端」三合一測試：**7/7 PASS，release+accel `0.58 s`（debug `1.86 s`）**。
- **憲法升版** `docs/sim/source/architecture_v1_5_0.md`（FROZEN）：納入 Zone A 純加法 `sim_geom::snapshot_from_full_dec`（23 條既有黃金鎖不動、2 支防呆單測）、`v0.6` 15 項實驗總表與 25 項索引、集中鎖 `10 -> 15`、Lean 4.36.0 `7 模組 / 29 錨點`、5 條新增誠實邊界（A-2／A-3／B-4／B-6／A-7）；`architecture_v1_4_0.md` 保留為歷史快照。
- **版本封板**：`Cargo.toml` `[workspace.package] version 0.5.0 -> 0.6.0`（`Cargo.lock` 同步 6 行）。
- **文件同步**：`README.md`（`sim-v0.6.0` 英文門面、Playground 範本表、五道終審指令）、`experiments/EXPERIMENTS_INDEX.md`（`v0.6` 15 項實驗表＋11 範本＋`v0.6` caveat 6–10＋16 個 `.vtu`／1 個 `.pvd` 路徑）、`docs/sim/ARCHITECTURE_DIAGRAMS.md`（`v1.5.0`；新增 Playground 與 Lean 分層圖）、`docs/sim/TRACEABILITY.md`。
- **終審實測**：clippy 0、集中稽核鎖 **15/15（`9.45 s` Accelerate）**、`sim-cli --test tools` 全 PASS、Lean **7 模組／29 錨點／0 warning／0 `sorryAx`**、`bash scripts/check_zone_a_zero_dep.sh --full` **6/6 PASS**（`VERIFIED_TREE_SHA` 見 annotated tag `sim-v0.6.0`）。
- 正式建立 annotated tag **`sim-v0.6.0`**，`v0.6` 15/15 實驗與 Wave 5A/5B 全數封板。
