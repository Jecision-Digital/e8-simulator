#!/usr/bin/env python3
"""掃描 docs/book/src/*.md 的「內部黑話／代號」出現處，供公開出版前校稿。

用法：
  python3 scripts/scan_book_jargon.py              # 總表 + 每檔計數 + 每類前 3 處語境
  python3 scripts/scan_book_jargon.py --ctx N      # 每類顯示前 N 處語境（預設 3）
  python3 scripts/scan_book_jargon.py --pattern RE # 只掃自訂 regex（可重複）
"""
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, 'docs', 'book', 'src')

PATTERNS = [
    ('Paper N', r'Paper\s*\d[A-Za-z]?'),
    ('PS-3', r'PS-3'),
    ('Phase 14', r'Phase\s*14|Phase14'),
    ('SSOT', r'SSOT'),
    ('Row #N', r'Row\s*#\d'),
    ('Wave N', r'Wave\s*\d'),
    ('v0.x-Wy', r'v0\.[5-9]-W\d'),
    ('Step 0', r'Step\s*0'),
    ('Pool A/B', r'Pool\s*[AB]'),
    ('小魚/學姊/TA/t_ring', r'小魚|學姊|\bTA\b|t_ring'),
    ('規約 I', r'規約\s*I'),
    ('Gate N', r'Gate\s*[1-6]'),
    ('島 1/2', r'島\s*[12]'),
    ('牆 1-4', r'牆\s*[1-4]'),
    ('Zone A/B', r'Zone\s*[AB]'),
    ('假綠/絆線/薄接線', r'假綠|絆線|薄接線'),
    ('Tier A/B/C', r'Tier\s*[ABC]'),
    ('v0.x version', r'v0\.[0-9]+'),
    ('實驗代號', r'\b(C-[123]b?|M-1|G-[123]|H-1[AB]|S-1|QG-[123][A-Za-z]?|QG-4[AB]|A-[1-8]|B-[1-7])\b'),
]


def main():
    args = sys.argv[1:]
    ctx_n = 3
    patterns = list(PATTERNS)
    if '--ctx' in args:
        ctx_n = int(args[args.index('--ctx') + 1])
    if '--pattern' in args:
        i = args.index('--pattern')
        patterns = [('custom', args[i + 1])]
    files = sorted(f for f in glob.glob(os.path.join(SRC, '*.md'))
                   if not f.endswith(('TOC.md', 'SUMMARY.md')))
    total = {name: 0 for name, _ in patterns}
    per_file = {}
    contexts = {name: [] for name, _ in patterns}
    for f in files:
        text = open(f, encoding='utf-8').read().split('\n')
        base = os.path.basename(f)
        hits_file = 0
        for name, pat in patterns:
            rx = re.compile(pat)
            hits = [(i, line) for i, line in enumerate(text, 1) if rx.search(line)]
            if hits:
                total[name] += sum(len(rx.findall(line)) for _, line in hits)
                hits_file += sum(len(rx.findall(line)) for _, line in hits)
                if len(contexts[name]) < ctx_n:
                    contexts[name].extend((base, i, line.strip()) for i, line in hits)
        if hits_file:
            per_file[base] = hits_file
    print('=== 模式總計 ===')
    for name, _ in patterns:
        print(f'{name}\t{total[name]}')
    print()
    print('=== 每檔計數 ===')
    for k, v in sorted(per_file.items(), key=lambda kv: -kv[1]):
        print(f'{k}\t{v}')
    print()
    print('=== 語境（每類前 %d 處） ===' % ctx_n)
    for name, _ in patterns:
        if not contexts[name]:
            continue
        print(f'--- {name} ---')
        for base, i, line in contexts[name]:
            print(f'  {base}:{i}: {line[:220]}')


if __name__ == '__main__':
    main()
