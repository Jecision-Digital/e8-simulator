#!/usr/bin/env python3
"""把整本書按 SUMMARY 順序匯編成單一 Markdown：docs/book/E8_SIMULATOR_BOOK_v0.9.3.md。

用法：
  python3 scripts/make_book_single.py            # 重新生成單檔
  python3 scripts/make_book_single.py --check    # 檢查單檔是否為最新（不同則 exit 1）
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from make_book_toc import headings, parse_summary

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def _lang(argv):
    for i, a in enumerate(argv):
        if a == '--lang' and i + 1 < len(argv):
            return argv[i + 1]
        if a.startswith('--lang='):
            return a.split('=', 1)[1]
    return 'zh'


LANG = _lang(sys.argv)
SRC = os.path.join(ROOT, 'docs', 'book', 'en', 'src') if LANG == 'en' else os.path.join(ROOT, 'docs', 'book', 'src')
OUT = os.path.join(ROOT, 'docs', 'book', 'E8_SIMULATOR_BOOK_v0.9.3_EN.md' if LANG == 'en' else 'E8_SIMULATOR_BOOK_v0.9.3.md')

HEADER_ZH = '''# 《正則子、波函數與幾何頻率宇宙：`e8-simulator` 計算物理原理、統一數學語言與可驗證工程全書》

> 英文副題：*Regulators, Wavefunctions, and the Geometric-Frequency Universe: A Complete Mathematical and Physical Manual with Machine-Checked Algebraic Invariants in Lean 4 for `e8-simulator` (`sim-v0.9.3`)*
>
> 本檔由 `scripts/make_book_single.py` 自 `docs/book/src/` 按 `SUMMARY.md` 順序自動匯編（序言＋閱讀地圖＋門面大公式＋12 章正文＋3 篇獨立補／續篇（`CH04B` / `CH08B` / `CH10B`）＋4 篇附錄）；章節檔案與 HTML 版見 `docs/book/`。
'''

HEADER_EN = '''# Regulators, Wavefunctions, and the Geometric-Frequency Universe: A Complete Mathematical and Physical Manual with Machine-Checked Algebraic Invariants in Lean 4 for `e8-simulator` (`sim-v0.9.3`)

> English edition. This single file is assembled by `scripts/make_book_single.py --lang en` from `docs/book/en/src/` in the order of `SUMMARY.md` (preface + reading map + frontispiece + 12 chapters + 3 standalone supplements/continuations (`CH04B` / `CH08B` / `CH10B`) + 4 appendices). Chapter source files and the HTML edition live under `docs/book/en/`.
'''

HEADER = HEADER_EN if LANG == 'en' else HEADER_ZH


def build():
    summary = os.path.join(SRC, 'SUMMARY.md')
    items = parse_summary(summary)
    out = [HEADER.rstrip(), '', '---', '', '## Contents' if LANG == 'en' else '## 目錄', '']
    seen_part = False
    for kind, title, target in items:
        if kind == 'part':
            seen_part = True
            out.append('- **' + title + '**')
            continue
        if target == 'TOC.md':
            continue
        indent = '  ' if seen_part else ''
        out.append(indent + '- ' + title)
        if target != 'FRONTISPIECE.md':
            path = os.path.join(SRC, target)
            if os.path.exists(path):
                for level, h in headings(path):
                    out.append(indent + ('  ' if level == 2 else '    ') + '- ' + h)
    out += ['', '---', '']
    for kind, title, target in items:
        if kind == 'part':
            out += ['', '# ' + title, '']
            continue
        if target == 'TOC.md':
            continue
        path = os.path.join(SRC, target)
        if not os.path.exists(path):
            continue
        body = open(path, encoding='utf-8').read().strip()
        out += ['', body, '', '---', '']
    text = '\n'.join(out)
    text = re.sub(r'(?m)[ \t]*<!--\s*num-ok\s*-->(?=[ \t]*$)', '', text)
    text = re.sub(r'(?m)^[ \t]*<!--\s*num-ok\s*-->[ \t]*', '', text)
    text = re.sub(r'[ \t]*<!--\s*num-ok\s*-->[ \t]*', ' ', text)
    text = re.sub(r' ([，。；：、）！？」』])', r'\1', text)
    if LANG == 'en':
        cleaned = []
        in_fence = False
        for line in text.splitlines():
            if line.lstrip().startswith('```'):
                in_fence = not in_fence
                cleaned.append(line)
                continue
            if not in_fence:
                line = re.sub(r'(?<=[^\s|]) +([,;:!?\)])', r'\1', line)
            cleaned.append(line)
        text = '\n'.join(cleaned)
    while '\n\n\n\n' in text:
        text = text.replace('\n\n\n\n', '\n\n\n')
    return text.rstrip() + '\n'


def main():
    text = build()
    if '--check' in sys.argv:
        cur = open(OUT, encoding='utf-8').read() if os.path.exists(OUT) else ''
        if cur != text:
            print('single-file book is out of date — run: python3 scripts/make_book_single.py' + (' --lang en' if LANG == 'en' else ''), file=sys.stderr)
            return 1
        print('single-file book is up to date')
        return 0
    with open(OUT, 'w', encoding='utf-8') as fh:
        fh.write(text)
    print('wrote', os.path.relpath(OUT, ROOT), f'({len(text.splitlines())} lines, {len(text)} chars)')
    return 0


if __name__ == '__main__':
    sys.exit(main())
