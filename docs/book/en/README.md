# `e8-simulator` English Edition (mdBook)

This directory contains the English translation of the book manuscript
*Regulators, Wavefunctions, and the Geometric-Frequency Universe: A Complete Mathematical and Physical Manual with Machine-Checked Algebraic Invariants in Lean 4 for `e8-simulator` (`sim-v0.9.3`)*.

## Layout

- `src/`: mdBook source (23 translated Markdown files: SUMMARY, preface, reading map, frontispiece, 12 chapters, 3 standalone companion chapters, 4 appendices; `src/TOC.md` is generated).
- `book.toml`: mdBook configuration (`language = "en"`, KaTeX preprocessor).
- `number_whitelist.txt`: numeric whitelist used by `scripts/check_book_numbers.py`.
- `TRANSLATION_GLOSSARY.md`: shared terminology and translation conventions used while producing this edition.
- Single-file English edition: `docs/book/E8_SIMULATOR_BOOK_v0.9.3_EN.md` (generated; do not hand-edit).

## Build and check

From the repository root:

```bash
python3 scripts/make_book_toc.py --lang en && python3 scripts/make_book_single.py --lang en
python3 scripts/check_markdown_hygiene.py --lang en
bash scripts/build_book.sh --strict --en
mdbook serve docs/book/en --open   # preview at http://localhost:3000
```

`build_book.sh --en` checks that TOC and the single file are up to date, runs the numeric consistency checker on `docs/book/en/src/*.md`, runs `scripts/check_book_en_parity.py` (line/structure/math/num-ok/CJK/link/code-fence parity against the Chinese source), and builds the mdBook HTML into `docs/book/en/book/`.

## Translation rules (summary)

- Preserve every number, formula (`$...$`/`$$...$$`), table layout, code block, link target, HTML comment, and `<!-- num-ok -->` marker exactly.
- Chinese prose inside LaTeX `\text{...}`-type macros is translated; LaTeX structure and symbols are untouched.
- Write natural, idiomatic academic English. No Chinglish and no machine-translation feel; this is a review criterion, not a style preference.
- Book tables are `Table X-Y`; external result tables are `external Table` with the `results/...` path.
- See `TRANSLATION_GLOSSARY.md` and the English-edition section of `.dsh/skills/e8-book-editor/SKILL.md` for the full rules and shared terminology.
