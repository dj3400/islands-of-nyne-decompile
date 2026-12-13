#!/usr/bin/env python
"""
Inline-resolve uadump text dumps in place:
  Backed { index: N, number: M, ty: Package, name_map:<omitted> } -> "NAME" (or "NAME_M")
  PackageIndex { index: -N } -> <import-N:ClassPackage/ClassName:ObjectName ...>  (from IMPORTS section)
  PackageIndex { index: N }  -> <exportN:ExportName>                              (from EXPORTS headers)
Usage: python resolve_dump.py <root>   (walks *.txt, rewrites in place)
"""
import os, re, sys

NAME_RE = re.compile(r'Backed \{ index: (\d+), number: (-?\d+), ty: \w+, name_map:<omitted> \}')
PKG_RE = re.compile(r'PackageIndex \{ index: (-?\d+) \}')
EXPORT_HDR = re.compile(r'^\[(\d+)\] \w+ name=(\S+)', re.M)
IMPORT_LINE = re.compile(r'^\d+\((-?\d+)\): (.+)$', re.M)
NAME_LINE = re.compile(r'^(\d+): (.+)$', re.M)

def resolve_text(text):
    names = {}
    m = re.search(r'-- NAME_MAP.*?--\n(.*?)\n-- IMPORTS', text, re.S)
    if m:
        for mm in NAME_LINE.finditer(m.group(1)):
            names[int(mm.group(1))] = mm.group(2)
    imports = {}
    m = re.search(r'-- IMPORTS.*?--\n(.*?)\n-- EXPORTS', text, re.S)
    if m:
        for mm in IMPORT_LINE.finditer(m.group(1)):
            imports[int(mm.group(1))] = mm.group(2)
    exports = {}
    for mm in EXPORT_HDR.finditer(text):
        exports[int(mm.group(1))] = mm.group(2)

    def name_sub(m):
        idx, num = int(m.group(1)), int(m.group(2))
        base = names.get(idx, f"<name#{idx}>")
        return f'"{base}"' if num == 0 else f'"{base}_{num}"'

    def pkg_sub(m):
        idx = int(m.group(1))
        if idx == 0:
            return "<null>"
        if idx < 0:
            return f"<import{idx}:{imports.get(idx, '?')}>"
        return f"<export{idx}:{exports.get(idx, '?')}>"

    text = NAME_RE.sub(name_sub, text)
    text = PKG_RE.sub(pkg_sub, text)
    return text

def longpath(p):
    ap = os.path.abspath(p)
    return '\\\\?\\' + ap if len(ap) > 240 and not ap.startswith('\\\\?\\') else p

def main():
    root = sys.argv[1]
    files = []
    for r, _d, fs in os.walk(root):
        for f in fs:
            if f.endswith('.txt'):
                files.append(os.path.join(r, f))
    files.sort()
    changed = 0
    skipped = 0
    for p in files:
        try:
            with open(longpath(p), encoding='utf-8', errors='replace') as fh:
                orig = fh.read()
        except OSError as ex:
            skipped += 1
            print(f"SKIP {p}: {ex}", file=sys.stderr)
            continue
        if 'name_map:<omitted>' not in orig and 'PackageIndex { index:' not in orig:
            continue
        new = resolve_text(orig)
        if new != orig:
            with open(longpath(p), 'w', encoding='utf-8', errors='replace') as fh:
                fh.write(new)
            changed += 1
    if skipped:
        print(f"skipped {skipped} unreadable (long paths)", file=sys.stderr)
    print(f"resolved {changed}/{len(files)} files", file=sys.stderr)

if __name__ == '__main__':
    main()
