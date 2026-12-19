# Translation glossary and rules (English edition)

This file is the shared terminology and formatting reference for translating the `e8-simulator` book from Traditional Chinese into English.

## Non-negotiable formatting rules

1. Preserve the **exact line count and line order** of the source file: translate line-by-line and do not reflow, merge, split, or rewrap lines or paragraphs. Blank lines stay blank lines.
2. Preserve all numbers, units, operators and numeric literals exactly. Do not add, remove, or round any numeric value.
3. Preserve every math expression exactly (both inline `$...$` and display `$$...$$`), including LaTeX commands and spacing. The only exception: translate Chinese prose inside `\text{...}`, `\textbf{...}`, `\textrm{...}`, `\mbox{...}` and similar text macros into English (keep valid LaTeX; do not touch symbols, subscripts, superscripts, greek letters, or variable names).
4. Preserve all Markdown structure: heading levels and order, lists, blockquotes, emphasis markers, tables (pipe layout and column count), code fences, inline code, links, images, and HTML comments. Keep every link target / anchor / filename / path / command / URL unchanged; translate only link display text. Keep every `<!-- num-ok -->` marker exactly on its original line.
5. Do not translate anything inside backticks (inline code), fenced code blocks, file paths, Rust identifiers, command lines, LaTeX variable names, or `e8-simulator`.
6. Translate all Chinese prose (including headings, table prose/titles, figure/table captions, `\text{...}` labels, blockquotes, callouts, step lists) into natural, precise scientific English. There must be no CJK characters left in the English file, except optionally the author's personal names in the preface (prefer romanizing them or leaving institutional names like `Gemini 4 Neon`; if a name is unavoidable, use pinyin).
7. Keep the author's voice: clear, direct, lively where appropriate, but academically exact. Do not add new claims, numbers, references, or explanatory text. Do not summarize; translate completely.
8. Chapter/section titles: translate naturally. Keep `Chapter N`, `Chapter N · Supplement`/`Continuation` structure, e.g. `# 第一章：...` -> `# Chapter 1: ...`; `### 10.2.2 ...` -> `### 10.2.2 ...`. Section numbering is preserved.
9. For `SUMMARY.md` (handled separately), file targets stay identical.
10. Do not edit `docs/book/src/**`, scripts, Rust, or results. Write only the requested target files.

## Core terminology (use consistently)

- 正則子 = regulator (as in the English subtitle *Regulators, Wavefunctions, and the Geometric-Frequency Universe*)
- Layer 1 / Layer 2 / Layer 3 = Layer 1 / Layer 2 / Layer 3
- 準晶 = quasicrystal; 切投 = cut-and-project; 相子 = phason; 相子偏移 = phason shift; 內空間 = internal space; 物理空間 = physical space; 視窗 = window
- 離散外微積分 (DEC) = discrete exterior calculus (DEC); 離散拉普拉斯 = discrete Laplacian; 星算子 = Hodge star; 餘微分 = codifferential; 0-形式/1-形式 = 0-form/1-form; 電導 = conductance; 邊電導 = edge conductance
- 共形尺規 = conformal ruler; 共形因子 = conformal factor; 里奇純量 = Ricci scalar; 愛因斯坦–希爾伯特 = Einstein–Hilbert; 內稟 = intrinsic; 單純形 = simplex; 二面角 = dihedral angle; 虧角 = deficit angle; 拓撲翻轉 = Pachner move / topology flip (choose by context); HMC = HMC
- 譜作用量 = spectral action; 熱核 = heat kernel; 譜維度 = spectral dimension; 紫外截斷 = UV cutoff; 紅外 = IR; 布里淵區 = Brillouin zone
- 跡反常 = trace anomaly; 反常 = anomaly; 鬼態 = ghost; 無鬼態 = ghost-free; 么正性 = unitarity; 厄米 = Hermitian; 辛 = symplectic; 本徵值 = eigenvalue; 本徵態 = eigenstate; 零模 = zero mode; 負模 = negative mode; 模第一定律 = modular first law; 糾纏面積律 = entanglement area law
- 旋量 = spinor; 磁單極 = magnetic monopole; 手性 = chiral; 淬火 = quench; Wilson = Wilson; Dirac = Dirac; Maxwell = Maxwell; 光子 = photon; 重力子 = graviton; 自旋-2 = spin-2; 光速鎖 = speed-of-light lock; 螺旋度 = helicity
- 各向異性 = anisotropy; 變異係數 = coefficient of variation; 球對稱 = spherical symmetry; 離心 = off-center; 正交 = orthogonal; 格點 = lattice site; 球腔 = spherical cavity; Voronoi 房間 = Voronoi cell
- 電弱 = electroweak; 希格斯 = Higgs; 單態 = singlet; 伴生單態 = companion singlet; 門戶 = portal; 耦合 = coupling; 兩圈 = two-loop; 一圈 = one-loop; 樹階 = tree-level; 跑動 = running; 沙漠 = desert; UV 島 = UV island; 走廊 = corridor
- 盲測 = blind test; 否證 = falsification; 硬牆 = hard wall; No-Go 榮譽榜 = No-Go honor roll; 排除 = exclusion; 存活 = survival; 主導通道 = dominant channel; 放寬 = relax (a bound); 衰變寬度 = decay width; 截面 = cross section; 成核 = nucleation; 過冷 = supercooling; 受困 = trapping; 相變 = phase transition; 一級相變 = first-order phase transition; 氣泡壁 = bubble wall
- 約束極小態 = constrained local minimum; 拉格朗日乘子 = Lagrange multiplier; 作用量 = action; 臨界鞍點 = critical saddle point; 超臨界約束態 = supercritical constrained state; 固定體積荷約束 = fixed volume-charge constraint
- 暗物質 = dark matter; 核子截面 = nucleon cross section; 世代 = generation; 殼層 = shell; 費米子 = fermion; 中微子 = neutrino; 高斯濾波器 = Gaussian filter; 窄帶 = narrow-band; 純 R 牆 = pure R-wall; 交疊 = overlap
- 耦合和弦 = coupled chord; 和弦 = chord; 撥弦 = pluck; 頂針 = thimble; 最速下降 = steepest descent; 鞍點 = saddle point; 路徑積分 = path integral; 混合量子化 = hybrid quantization; Picard–Lefschetz = Picard–Lefschetz; Wick 旋轉 = Wick rotation; 真・洛倫茲 = true Lorentzian
- 雙牆 = double wall; 牆 = wall; 琴身尺標 = instrument-body scale (or simply corpus scale; stay consistent within a chapter); 封板 = seal; 收官 = closing/final wave; 診斷 = diagnostic; 主線 = main line
- 路線 A / 路線 B = Route A / Route B; 規約 I = Convention I; 規約 = convention; 單位/量綱 = units/dimensions
- 「超普朗克解」= trans-Planckian solution; 母群 = parent group; 血緣收斂假說 = common-ancestry convergence hypothesis; 超重一石三鳥橋 = superheavy three-birds-one-stone bridge (or similar natural rendering; stay consistent)
- 審稿人 = reviewer; 盲審 = blind review; 二審 = Round-2 review; 編輯方針 = editorial policy; 公開試玩版 = Public Playground Edition; 主體架構 = main framework
- 白光? (no); 封底? (no)

## Source/target convention

Chinese original: `docs/book/src/<name>.md`. English target: `docs/book/en/src/<name>.md` (same basename). Never modify the Chinese original.

## Revision terminology (2026-12 Chinese rewrite)

- 書內表 = book table (Table X-Y); 外部表 = external table, e.g. external Table TABLE 3B (results/.../tables.txt); 表 8B-1 = Table 8B-1; 表 10-1 = Table 10-1; 表 10B-1 = Table 10B-1
- 數字出處 / 數值出處 = numerical sources / source of the numbers; 原始表 = raw table; 表號 = table number; 對帳 = reconciliation
- 速讀導引 = speed-read guide; 白話直覺 = plain-language intuition; 本章學習目標 = Learning objectives for this chapter; 本章定位與範圍 = Scope and positioning of this chapter; 如何使用這本書 = How to use this book
- 閱讀地圖 = Reading map; 閱讀路徑 = reader path; 工程代號與人話對照 = engineering codes in plain language; 路線圖 = roadmap; 本章的順序 = the order of this chapter
- KK 塔 = KK tower; HT+Daisy / 1L-Daisy = HT+Daisy / 1L-Daisy; MOTS = MOTS (marginally outer trapped surface); 正頻子空間 = positive-frequency subspace; 流逝函數 = lapse function
- 母群 = parent group; 血緣 = common ancestry; 母群血緣 = parent-group common ancestry; 開放問題卡 = open-problem card; 開放子題 = open subproblem
- 超普朗克 = trans-Planckian; 殺手通道 = killer channel; 產生率 = production rate; 分支比 = branching ratio; 雙噴流 = dijet; 雙膠子 = digluon; 雙光子 = diphoton
- 二維山谷 = two-dimensional valley; 直角三角形 = right triangle; 淬火 = quench; 打鐵淬火 = quenching hot iron; 防崩隙 = preventing the Aoki gap-collapse; 交叉鎖 = cross-check; 檢驗鎖 = verification lock
- 重跑 = rerun; 一鍵重現 = one-command reproduction; 口徑 = convention / measurement convention (choose the natural English term in context)
- 「一槍否證」 etc. are removed in the new Chinese; do not translate Chinese rhetorical idioms literally. Render the concrete action instead.
- Chapter display titles: CH04B uses Chapter 4 · Supplement; CH08B and CH10B use Chapter 8 · Continuation and Chapter 10 · Continuation. Keep the Chapter N structure.
- The English edition must not restore raw HTML, emoji, or old repetitive opening paragraphs that the Chinese edition removed.

- 交界單態 = interface singlet; 主從關係 = master–servant relationship (e.g. the reversal of the master–servant relation); 剃刀走廊 = razor corridor; 呼吸模 = breathing mode; 真空度規彈性 = vacuum metric elasticity; 共形重力影子 = conformal gravity shadow; 跡反常光譜刀 = trace-anomaly spectral scalpel; 幾何頻率聲學宇宙 = geometric-frequency acoustic universe; 純 R 牆暗物質 = pure R-wall dark matter
- 等權投影 = equal-weight projection; 平坦方向比 = flat-direction ratio; 輕夸克媒介 = leptoquark mediator; 鏡像暗物質 = mirror dark matter; 黃金窗 = golden window; 假綠陷阱 = false-green trap; 盲測保險箱 = blind-test vault; 黃金膨脹 = golden dilation; 光譜刀 = spectral scalpel; 母群收斂 = parent-group convergence
- 單元鎖 = unit lock; 雙線互補 = dual-track complementarity; 高能鎖 = high-energy lock; 上邊界算子 = coboundary operator
- 黏合根 = glue root; 正典拉扯剖分 = Canonical Pulling triangulation; 共球退化 = cospherical degeneracy; 內法向 Gram 矩陣 = inward-normal Gram matrix; 局部調和／幾何平均剛度 = local arithmetic-mean stiffness
- 光速卡尺 = speed-of-light caliper; 自適應普朗克格距 = adaptive Planck spacing; 左膜 = left membrane; 薄片卡死 = sliver jamming; 逆高斯 = inverse Gaussian; UV 倖存島 = UV survivor island; 雙線互補 = dual-track complementarity; 流逝函數 = lapse function

## 2026-12 translation review corrections (P0/P1)

- T_i = 9 is the fermion Dynkin-index sum per gauge factor; N_W = 81 is the total number of Weyl fermions. Do not render these as "internal-space colors" or "weak colors".
- 退化 is ambiguous in Chinese. For a reduction to a special symmetry limit use reduction / symmetry-limit / decoupling-limit (e.g. O(5) symmetry-limit); reserve degeneracy for true level degeneracy or singular matrices (cospherical degeneracy and sixfold degeneracy remain correct).
- 時間反演 = time reversal (or time-reversal error), never inversion; inversion is reserved for spatial parity or matrix/algebra inversion.
- The Higgs field in the monopole sections is the dynamical/complex Higgs field; "real Higgs field" means a real-valued scalar and is wrong there.
- Use exact (term-complete) 4-Pass Adjoint; no stdout/stderr I/O; warm-start Jacobi-PCG; no-printing lock; no unexpected stdout/stderr printing.
- Prefer spectral scalpel (not knife), resonator-cavity scale, primary driver of classical inflation, stabilizing the Euclidean GHP cliff, experimental bounds/testbed, safeguards/guardrails, LUX-ZEPLIN (LZ).
- H2/H3 headings use Title Case; use straight double quotes; numeric ranges use an en dash (for example 4.441e-15–8.882e-15).

### 2026-12 strict-review follow-ups

- Write `'t Hooft–Polyakov` with a lowercase `t`, even in headings and the table of contents.
- Use `O(5) Two-Loop Symmetry Limit` as a noun; keep the hyphen only in attributive forms such as `symmetry-limit lock` and `symmetry-limit condition`.
- The ratio with a minus sign is the cosine of the interior dihedral angle between two faces, not the cosine of the angle between their outward normals.
- Put code identifiers containing underscores in backticks (`VERIFIED_TREE_SHA`, `check_book_numbers.py`, `D6_shift`, `M_KK = ...`) so mdBook does not turn them into emphasis.
- Use `LUX-ZEPLIN (LZ)` at first use, `same-mesh`, `triple-duty bridge` / `triple-duty critical line`, `Theorems/Lemmas` in headings, and `Blind-test data exist`.
- Titles: all H2/H3 headings use Title Case; use straight double quotes; ranges use an en dash.
- If a strict review finds an error in the Chinese source itself (sign wording, chronology, missing backticks), correct both editions together and rerun bilingual parity and both strict builds.

## Natural-English review rules (highest priority)

- **No Chinglish.** Do not preserve Chinese word order, topic-comment structure, repeated verbs, or four-character idioms. If a literal rendering sounds translated, rewrite the sentence in natural English.
- **No machine translation.** Avoid stiff, uniform, or literal renderings; read each paragraph as an English editor would. Use English subordinate clauses, active verbs, varied sentence length, and natural collocations.
- **Preserve the argument.** Do not add claims or remove qualifications. The English must carry the same numbers, boundaries, and uncertainty as the Chinese.
- **Author voice.** Clear, direct, and precise, with occasional authorial warmth. Not defensive, not marketing, not a reviewer-response letter.
- **Technical prose.** Prefer concrete subjects and verbs; avoid stacked nominalizations, excessive "we can see that", "it is worth noting", and repeated "this shows".
- **Common problems to remove:** "one by one", "hardcore", "take a shot", "honest No-Go honor roll" when overused, "killer channel" excessively, "from beginning to end", "at the same time" overuse, literal translations of 口號 and 網路語.
- **Terminology.** Use the core terminology above; report any new term rather than silently inventing one.
- **Table labels.** Book tables: Table 8B-1, Table 10-1, Table 10B-1; external repository tables: external Table TABLE 3B. Do not call an external table simply "Table 1" when that could be confused with a book table.
- **Line-level parity.** The English file must still match the Chinese line count and per-line Markdown structure; naturalness must not be achieved by merging or deleting lines.




