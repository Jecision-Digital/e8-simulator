#!/usr/bin/env python3
"""數值一致性檢查：把書稿章節的數字宣稱對照 `results/*/tables.txt`。

用法：
  python3 scripts/check_book_numbers.py                     # 掃 docs/book/src/*.md
  python3 scripts/check_book_numbers.py path/to/ch.md ...    # 掃指定檔案
  python3 scripts/check_book_numbers.py --strict             # 有未匹配高精度數字則 exit 1
  python3 scripts/check_book_numbers.py --no-consts          # 只對照 results 表、略過 Rust `pub const f64`
  python3 scripts/check_book_numbers.py --tol 5e-3 --min-sig 3

規則：
  * 索引：results/*/tables.txt 內全部數值 token（記下來源檔名與行號）。
  * 掃描：Markdown 章節（略過 ``` 圍籬程式碼區塊）；抽出含小數點或指數的數值 token。
  * 可檢查數字（checkable）：有效數字 >= --min-sig（預設 3）。整數（無小數／無指數）略過。
  * 匹配：|v - t| <= tol * max(|v|, |t|)，預設 tol = 5e-3（0.5%）。
  * 白名單：docs/book/number_whitelist.txt（每行一個字面數字；`re:` 開頭為 regex；# 註解）。
  * 行內關閉：該行含 `<!-- num-ok -->` 則略過該行。
"""
import argparse
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NUM_RE = re.compile(r'(?<![A-Za-z0-9_.])([-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?)(?![A-Za-z0-9_.])')
# LaTeX 科學記號：`3.23\times 10^{-19}`、`3.23 × 10^{-19}`、`3.23\cdot 10^{-19}` → `3.23e-19`
LATEX_SCI_RE = re.compile(r'(\d+(?:\.\d+)?)\s*(?:\\times|\\cdot|×)\s*10\^\{?\s*([-+]?\d+)\s*\}?')
CONST_RE = re.compile(r'pub\s+const\s+([A-Z0-9_]+)\s*:\s*f64\s*=\s*([-+]?[0-9][0-9_]*(?:\.[0-9_]+)?(?:[eE][-+]?\d+)?)\s*;')


def sig_digits(tok: str) -> int:
    body = tok.lstrip('+-')
    mant = body.split('e')[0].split('E')[0].replace('.', '').lstrip('0')
    return len(mant)


def checkable(tok: str) -> bool:
    return ('.' in tok or 'e' in tok.lower())


def load_tables(paths):
    index = []
    for path in paths:
        rel = os.path.relpath(path, ROOT)
        with open(path, encoding='utf-8', errors='replace') as fh:
            for lineno, line in enumerate(fh, 1):
                for m in NUM_RE.finditer(line):
                    try:
                        val = float(m.group(1))
                    except ValueError:
                        continue
                    index.append((val, rel, lineno, m.group(1)))
    return index


def load_consts():
    index = []
    for path in sorted(glob.glob(os.path.join(ROOT, 'crates', '**', '*.rs'), recursive=True)):
        rel = os.path.relpath(path, ROOT)
        with open(path, encoding='utf-8', errors='replace') as fh:
            for lineno, line in enumerate(fh, 1):
                m = CONST_RE.search(line)
                if not m:
                    continue
                try:
                    val = float(m.group(2).replace('_', ''))
                except ValueError:
                    continue
                index.append((val, rel + ':' + m.group(1), lineno, m.group(2)))
    return index


def load_whitelist(path):
    literals, regexes = [], []
    if not os.path.exists(path):
        return literals, regexes
    with open(path, encoding='utf-8') as fh:
        for raw in fh:
            line = raw.split('#', 1)[0].strip()
            if not line:
                continue
            if line.startswith('re:'):
                regexes.append(re.compile(line[3:].strip()))
            else:
                try:
                    literals.append(float(line))
                except ValueError:
                    literals.append(line)
    return literals, regexes


def whitelisted(tok, literals, regexes, tol):
    for item in literals:
        if isinstance(item, float):
            try:
                v = float(tok)
            except ValueError:
                continue
            if abs(abs(v) - abs(item)) <= max(abs(v), abs(item), 1e-300) * tol or v == item:
                return True
        elif item in tok:
            return True
    return any(r.search(tok) for r in regexes)


def match(index, v, tol):
    # 幅度匹配（忽略正負號：散文常把負號寫在符號外，如 `eta2=-**0.049500**`）。
    av = abs(v)
    best = None
    best_err = None
    for t, where, lineno, raw in index:
        at = abs(t)
        if at == 0.0 and av == 0.0:
            return t, where, lineno, raw
        err = abs(av - at) / max(av, at, 1e-300)
        if err <= tol and (best_err is None or err < best_err):
            best = (t, where, lineno, raw)
            best_err = err
    return best


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('files', nargs='*', help='Markdown files (default: docs/book/src/*.md)')
    ap.add_argument('--tables', default=os.path.join(ROOT, 'results', '*', 'tables.txt'))
    ap.add_argument('--no-consts', action='store_true', help='skip Rust pub const f64 literals in the index')
    ap.add_argument('--whitelist', default=os.path.join(ROOT, 'docs', 'book', 'number_whitelist.txt'))
    ap.add_argument('--tol', type=float, default=5e-3, help='relative tolerance (default 0.005 = 0.5 percent)')
    ap.add_argument('--min-sig', type=int, default=3, help='minimum significant digits (default 3)')
    ap.add_argument('--strict', action='store_true', help='exit 1 when unmatched numbers exist')
    ap.add_argument('--show-matched', action='store_true', help='print sources of matched numbers')
    args = ap.parse_args()

    table_paths = sorted(glob.glob(args.tables))
    if not table_paths:
        print('no tables found for pattern: ' + args.tables, file=sys.stderr)
        return 2
    index = load_tables(table_paths)
    const_count = 0
    if not args.no_consts:
        consts = load_consts()
        const_count = len(consts)
        index += consts
    files = args.files or sorted(glob.glob(os.path.join(ROOT, 'docs', 'book', 'src', '*.md')))
    if not files:
        print('no markdown files to scan', file=sys.stderr)
        return 2
    literals, regexes = load_whitelist(args.whitelist)
    total_c = total_m = total_u = total_w = 0
    unmatched = []
    for path in files:
        rel = os.path.relpath(path, ROOT) if os.path.isabs(path) or not path.startswith('docs/') else path
        if not os.path.exists(path) and os.path.exists(os.path.join(ROOT, path)):
            path = os.path.join(ROOT, path)
        n_c = n_m = n_u = n_w = 0
        in_fence = False
        with open(path, encoding='utf-8', errors='replace') as fh:
            for lineno, line in enumerate(fh, 1):
                if line.lstrip().startswith('```'):
                    in_fence = not in_fence
                    continue
                if in_fence or '<!-- num-ok -->' in line:
                    continue
                line = LATEX_SCI_RE.sub(lambda m: f"{m.group(1)}e{m.group(2)}", line)
                for m in NUM_RE.finditer(line):
                    tok = m.group(1)
                    if not checkable(tok) or sig_digits(tok) < args.min_sig:
                        continue
                    try:
                        v = float(tok)
                    except ValueError:
                        continue
                    n_c += 1
                    hit = match(index, v, args.tol)
                    if hit is not None:
                        n_m += 1
                        if args.show_matched:
                            print(f'  OK {os.path.basename(path)}:{lineno} {tok} <- {hit[1]}:{hit[2]} ({hit[3]})')
                    elif whitelisted(tok, literals, regexes, args.tol):
                        n_w += 1
                    else:
                        n_u += 1
                        snippet = line.strip()
                        if len(snippet) > 110:
                            snippet = snippet[:107] + '...'
                        unmatched.append((os.path.relpath(path, ROOT), lineno, tok, snippet))
        total_c += n_c; total_m += n_m; total_u += n_u; total_w += n_w
        print(f'{os.path.basename(path)}: checkable={n_c} matched={n_m} whitelisted={n_w} unmatched={n_u}')
    if unmatched:
        print('UNMATCHED (verify by hand or add to docs/book/number_whitelist.txt):')
        for rel, lineno, tok, snippet in unmatched:
            print(f'  {rel}:{lineno}: {tok} | {snippet}')
    print(f'SUMMARY: tables={len(table_paths)} consts={const_count} files={len(files)} checkable={total_c} matched={total_m} whitelisted={total_w} unmatched={total_u}')
    if args.strict and total_u:
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
