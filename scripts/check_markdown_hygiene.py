#!/usr/bin/env python3
"""Markdown hygiene checks for the Chinese book sources."""
import argparse, glob, os, re, sys

BT = chr(96)
SRC = 'docs/book/src'
ALLOWED_TAGS = {'<br>'}

def mask_code(line):
    return re.sub(BT + '[^' + BT + ']*' + BT, lambda m: 'X' * len(m.group(0)), line)

def main():
    global SRC
    parser = argparse.ArgumentParser()
    parser.add_argument('--lang', choices=('zh', 'en'), default='zh')
    args = parser.parse_args()
    if args.lang == 'en':
        SRC = 'docs/book/en/src'
    errors = []
    files = sorted(glob.glob(os.path.join(SRC, '*.md')))
    for path in files:
        lines = open(path, encoding='utf-8').read().splitlines()
        in_fence = False
        for n, line in enumerate(lines, 1):
            if line.strip().startswith(BT * 3):
                in_fence = not in_fence
                continue
            if in_fence:
                continue
            if line.count(BT) % 2:
                errors.append(f'{path}:{n}: unbalanced inline-code backticks')
            clean = mask_code(line)
            pos = [m.start() for m in re.finditer(r'\*\*', clean)]
            for a, b in zip(pos[0::2], pos[1::2]):
                if re.match(r'\*\*\s', clean[a:b + 2]):
                    errors.append(f'{path}:{n}: bold opener followed by space')
            for m in re.finditer(r'<[A-Za-z][A-Za-z0-9_-]*>', clean):
                if m.group(0) not in ALLOWED_TAGS:
                    errors.append(f'{path}:{n}: unescaped angle token {m.group(0)}')
            if re.search(r'</?(?:strong|code|span|div|p)\b', line):
                errors.append(f'{path}:{n}: raw HTML tag')
            if re.match(r'^>\s*\*\*[^*]+\*\*\s*$', line.strip()):
                k = n
                has_follow = False
                while k < len(lines) and lines[k].lstrip().startswith('>'):
                    if lines[k].strip() not in ('', '>'):
                        has_follow = True
                        break
                    k += 1
                if not has_follow:
                    errors.append(f'{path}:{n}: empty bold-only blockquote')
            for pat in ('@@BT@@', 'TODO', 'TBD', 'FIXME', '待補'):
                if pat in line:
                    errors.append(f'{path}:{n}: placeholder {pat}')
            if re.search('[\U0001F300-\U0001FAFF\u2600-\u27BF]', line):
                errors.append(f'{path}:{n}: emoji present')
        if in_fence:
            errors.append(f'{path}: unclosed fenced code block')
        for i, line in enumerate(lines):
            if line.startswith('|') and i + 1 < len(lines) and re.match(r'^\|\s*:?-{3,}', lines[i + 1]):
                if line.count('|') != lines[i + 1].count('|'):
                    errors.append(f'{path}:{i + 1}: table header/separator column mismatch')
    if errors:
        print('markdown hygiene: FAIL')
        for e in errors:
            print(' ', e)
        return 1
    print('markdown hygiene: PASS')
    return 0

if __name__ == '__main__':
    sys.exit(main())
