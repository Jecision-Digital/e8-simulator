#!/usr/bin/env python3
"""Parity checks between the Chinese book source and the English translation.

Usage: python3 scripts/check_book_en_parity.py [file ...]

Checks for each docs/book/en/src/<name>.md (against docs/book/src/<name>.md):
  * same splitline count and same trailing-newline flag
  * no CJK / full-width punctuation left in the English file
  * same checkable numeric-token multiset (tokens containing '.' or an exponent)
  * same per-line counts of pipes, heading depth, '$', backticks, num-ok markers
  * same code-fence bodies, link targets, and order of num-ok lines
"""
import os
import re
import sys
from collections import Counter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ZH = os.path.join(ROOT, 'docs', 'book', 'src')
EN = os.path.join(ROOT, 'docs', 'book', 'en', 'src')
NUM_RE = re.compile(r'(?<![A-Za-z0-9_.])([-+]?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?)(?![A-Za-z0-9_.])')
CJK_RE = re.compile(r'[\u3000-\u303f\u3400-\u4dbf\u4e00-\u9fff\uf900-\ufaff\uff00-\uffef]')
LINK_RE = re.compile(r'\]\(([^)]+)\)')

def checkable(tok):
    return ('.' in tok) or ('e' in tok.lower())

def fence_lines(text):
    out, in_f, body = [], False, []
    for line in text.splitlines():
        if line.lstrip().startswith('```'):
            if in_f:
                out.append(body)
                body = []
            in_f = not in_f
            continue
        if in_f:
            body.append(line)
    return out

def check_one(name):
    zp = os.path.join(ZH, name)
    ep = os.path.join(EN, name)
    if not os.path.exists(ep):
        return [f'{name}: missing English file']
    z = open(zp, encoding='utf-8').read()
    e = open(ep, encoding='utf-8').read()
    zl, el = z.splitlines(), e.splitlines()
    issues = []
    if len(zl) != len(el):
        issues.append(f'line count {len(zl)} != {len(el)}')
    if z.endswith('\n') != e.endswith('\n'):
        issues.append('trailing-newline mismatch')
    cjk = CJK_RE.findall(e)
    if cjk:
        issues.append(f'{len(cjk)} CJK/full-width char(s) remain')
    zts = Counter(t for t in NUM_RE.findall(z) if checkable(t))
    ets = Counter(t for t in NUM_RE.findall(e) if checkable(t))
    if zts != ets:
        missing = sorted((zts - ets).elements())[:6]
        extra = sorted((ets - zts).elements())[:6]
        issues.append(f'numeric multiset diff missing={missing} extra={extra}')
    zf, ef = fence_lines(z), fence_lines(e)
    if len(zf) != len(ef):
        issues.append('code-fence count mismatch')
    else:
        for a, b in zip(zf, ef):
            if a != b and not CJK_RE.search('\n'.join(a)):
                issues.append('code-fence content mismatch')
                break
    if LINK_RE.findall(z) != LINK_RE.findall(e):
        issues.append('link-target mismatch')
    if len(zl) == len(el):
        for i, (a, b) in enumerate(zip(zl, el), 1):
            if a.count('|') != b.count('|'):
                issues.append(f'L{i}: pipe count'); break
            if len(a) - len(a.lstrip('#')) != len(b) - len(b.lstrip('#')):
                issues.append(f'L{i}: heading depth'); break
            if a.count('$') != b.count('$'):
                issues.append(f'L{i}: dollar count'); break
            if a.count('`') != b.count('`'):
                issues.append(f'L{i}: backtick count'); break
            if ('<!-- num-ok -->' in a) != ('<!-- num-ok -->' in b):
                issues.append(f'L{i}: num-ok marker'); break
    return [f'{name}: ' + x for x in issues]

def main():
    files = sys.argv[1:]
    if not files:
        files = sorted(f for f in os.listdir(EN) if f.endswith('.md') and os.path.exists(os.path.join(ZH, f)))
    bad = 0
    for f in files:
        issues = check_one(f)
        if issues:
            bad += 1
            print('FAIL ' + f)
            for x in issues:
                print('  - ' + x)
        else:
            print('OK   ' + f)
    print(f'{len(files) - bad}/{len(files)} English files passed parity checks')
    return 1 if bad else 0

if __name__ == '__main__':
    sys.exit(main())

