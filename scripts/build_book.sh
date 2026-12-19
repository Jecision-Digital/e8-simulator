#!/usr/bin/env bash
# 建置 mdBook 書稿 + 數值一致性檢查（中文書稿：docs/book/src；英文版：docs/book/en/src）。
# 用法：bash scripts/build_book.sh [--strict] [--en]
set -euo pipefail
cd "$(dirname "$0")/.."
STRICT=""
EN=0
for arg in "$@"; do
  case "$arg" in
    --strict) STRICT="--strict" ;;
    --en|--lang=en) EN=1 ;;
    *) echo "[build_book] unknown argument: $arg" >&2; exit 2 ;;
  esac
done
if [ "$EN" = 1 ]; then
  python3 scripts/check_markdown_hygiene.py --lang en
  python3 scripts/make_book_toc.py --lang en --check
  python3 scripts/make_book_single.py --lang en --check
  python3 scripts/check_book_numbers.py $STRICT --whitelist docs/book/en/number_whitelist.txt docs/book/en/src/*.md
  python3 scripts/check_book_en_parity.py
  if command -v mdbook >/dev/null 2>&1; then
    mdbook build docs/book/en
  else
    echo "[build_book] mdbook not found — install with: cargo install mdbook --locked" >&2
    echo "[build_book] (number check above already ran; skipping HTML build)" >&2
  fi
else
  python3 scripts/check_markdown_hygiene.py
  python3 scripts/make_book_toc.py --check
  python3 scripts/make_book_single.py --check
  python3 scripts/check_book_numbers.py $STRICT
  if command -v mdbook >/dev/null 2>&1; then
    mdbook build docs/book
  else
    echo "[build_book] mdbook not found — install with: cargo install mdbook --locked" >&2
    echo "[build_book] (number check above already ran; skipping HTML build)" >&2
  fi
fi

