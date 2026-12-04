#!/usr/bin/env python3
"""Check the documentation: every relative markdown link resolves, and the
counts quoted in the front-page docs match verification/STATUS.md.

Usage: python3 documentation/check_docs.py [repo root]   (exit 1 on a problem)
"""
import os, re, subprocess, sys, posixpath

root = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), '..')
os.chdir(root)
try:
    files = subprocess.check_output(['git', 'ls-files', '*.md'], text=True).split()
except Exception:
    files = [os.path.join(d, f)[2:] for d, _, fs in os.walk('.') for f in fs if f.endswith('.md') and '.git' not in d]
link = re.compile(r'\]\(([^)\s]+)\)')
broken = []
for f in files:
    text = re.sub(r'```.*?```', '', open(f, encoding='utf-8').read(), flags=re.S)
    for t in link.findall(text):
        if re.match(r'^(https?:|mailto:|#)', t):
            continue
        p = t.split('#')[0]
        if p and not os.path.exists(posixpath.normpath(posixpath.join(posixpath.dirname(f), p))):
            broken.append(f'{f}: {t}')
for b in broken:
    print('BROKEN LINK', b)

problems = len(broken)
status = 'documentation/verification/STATUS.md'
if os.path.exists(status):
    s = open(status, encoding='utf-8').read()
    k = re.search(r'Kani harnesses listed\D+(\d+)', s)
    l = re.search(r'Lean theorems\D+(\d+)', s)
    for doc in ['README.md', 'documentation/verification/README.md', 'docker/README.md', 'docker/PROOFS.md']:
        if not os.path.exists(doc):
            continue
        d = open(doc, encoding='utf-8').read()
        for m in re.finditer(r'(\d+) (?:Kani )?harnesses', d):
            if k and m.group(1) != k.group(1) and 'run-kani' in d[max(0, m.start()-300):m.end()+300] and int(m.group(1)) > 60:
                print(f'COUNT MISMATCH {doc}: {m.group(0)} (STATUS says {k.group(1)})'); problems += 1
        for m in re.finditer(r'(\d+) (?:Lean )?theorems', d):
            if l and int(m.group(1)) > 100 and m.group(1) != l.group(1):
                print(f'COUNT MISMATCH {doc}: {m.group(0)} (STATUS says {l.group(1)})'); problems += 1
print('docs check:', 'OK' if not problems else f'{problems} problem(s)')
sys.exit(1 if problems else 0)
