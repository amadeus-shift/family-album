#!/usr/bin/env python3
"""lang/check.py <code>… says what is missing or broken in a language, without writing anything."""
import sys
import build
source = dict(l.split('\t', 1) for l in (build.LANG / 'source.tsv').read_text().splitlines())
plurals = [k for k in dict(build.android()) if k.startswith('p_')]
for code in sys.argv[1:]:
    have = dict(l.split('\t', 1) for l in (build.LANG / f'{code}.txt').read_text().splitlines() if '\t' in l)
    need = [k for k in source if not k.startswith('p_')] + [f'{p}.{f}' for p in plurals for f in build.forms(code)]
    print(code, 'missing', [k for k in need if not have.get(k)][:20], 'placeholders', [k for k in have if k in source and not k.startswith('p_') and build.holes(have[k]) != build.holes(source[k])][:20], 'unknown', [k for k in have if k not in need][:20])
