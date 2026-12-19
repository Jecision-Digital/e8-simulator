# `e8-simulator` 全書書稿（mdBook）

本目錄是《正則子、波函數與幾何頻率宇宙：`e8-simulator` 計算物理原理、統一數學語言與可驗證工程全書》（對應 `sim-v0.9.3`）的 mdBook 書稿。

## 目錄結構

- `src/SUMMARY.md`：全書 12 章＋3 篇獨立補／續篇（CH04B／CH08B／CH10B）＋4 附錄目錄（檔名依全書寫作藍圖固定）
- `src/FRONTISPIECE.md`：門面大公式（審計後升級版）
- `src/CH01_…md` … `src/APP_D_…md`：12 章正文 ＋ 3 篇獨立補／續篇（CH04B／CH08B／CH10B）＋ 4 附錄（皆已完成）
- `number_whitelist.txt`：數值一致性檢查人工白名單
- `book.toml`：mdBook 設定（`language = "zh-TW"`、`[preprocessor.katex]`）

## 自動生成的兩份成品

- `src/TOC.md`：全書目錄（`python3 scripts/make_book_toc.py`，`--check` 可在 CI 驗最新）。
- `E8_SIMULATOR_BOOK_v0.9.3.md`：**單檔全書**（書名＋純文字目錄＋序言＋閱讀地圖＋門面＋12 章＋3 篇補／續篇＋4 附錄；`python3 scripts/make_book_single.py`，`--check` 可驗最新）。

## 建置

```bash
mdbook build docs/book          # 產出 docs/book/book/（html）
mdbook serve docs/book --open   # 本機預覽（預設 http://localhost:3000）
```

需要 mdbook ＋ mdbook-katex（`cargo install mdbook --locked`、`cargo install mdbook-katex --locked`；本機驗證版本 0.5.4 與 0.10.0）。

數學公式：`$...$`（行內）與 `$$...$$`（區塊）由 **mdbook-katex** 在建置時以 KaTeX 預渲染（不使用 `mathjax-support`；已驗證 `_`、`\\` 換行、表格內公式皆不再被 Markdown 吃掉）。注意：`\tilde{x}` 的 KaTeX 輸出含 ASCII `~`，會被 pulldown-cmark 當成刪除線分隔符（產生 `<del>`），**公式請用 `\widetilde{x}`**；同一行也不要出現落單的 `~`。

## 數值一致性檢查

書中數字應能對回 `results/*/tables.txt` 與 Rust `pub const f64`（SSOT 常數）：

```bash
python3 scripts/check_book_numbers.py                 # 掃 docs/book/src/*.md
python3 scripts/check_book_numbers.py docs/book/src/CH10_....md
python3 scripts/check_book_numbers.py --strict        # 未匹配 → exit 1（適合 CI 門禁）
python3 scripts/check_book_numbers.py --show-matched  # 列出每個數字對到的表/檔與行號
```

規則：

- 只檢查含小數點或指數、且有效數字 ≥ 3（`--min-sig`）的數值；整數（年份、章號、計數）略過。
- 匹配採**幅度**（忽略正負號）相對誤差 ≤ 0.5%（`--tol` 可調）。
- 對不到的可（1）修正數字（2）加進 `number_whitelist.txt`（每行一個數字或 `re:` regex，`#` 註解）（3）在該行放 `<!-- num-ok -->`。
- 圍籬程式碼區塊（```）內的數字不檢查。

## 寫作約定（給各章作者）

1. 關鍵實測數字照 `results/*/tables.txt` 的位數抄；若需換算單位（如 GeV→MeV）請在對照時注意 checker 不做單位換算，需列入白名單或於行內加 `<!-- num-ok -->`。
2. 章節檔名固定用 `SUMMARY.md` 裡的路徑，勿改名。
3. 文件內請嚴守 Gate 4／Gate 5 禁用字面值（`scripts/check_zone_a_zero_dep.sh` 會掃）。

## English edition

The English translation lives in `docs/book/en/` (mdBook source `docs/book/en/src/`; shared terminology in `docs/book/en/TRANSLATION_GLOSSARY.md`). Its single-file edition is `docs/book/E8_SIMULATOR_BOOK_v0.9.3_EN.md`. Build/check from the repository root:

```bash
python3 scripts/make_book_toc.py --lang en && python3 scripts/make_book_single.py --lang en
bash scripts/build_book.sh --strict --en
python3 scripts/check_book_en_parity.py   # optional standalone parity check
```

