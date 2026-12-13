#!/usr/bin/env python
"""Extract native ION* class names + Class::Method strings from exe_strings_all.txt."""
import re
lines = open('captures/exe_strings_all.txt', encoding='utf-8', errors='replace').read().splitlines()

classes = set()
methods = set()
for s in lines:
    for m in re.finditer(r'\b([AUF]ION[A-Za-z0-9_]*)\b', s):
        classes.add(m.group(1))
    for m in re.finditer(r'\b((?:[AUF]ION[A-Za-z0-9_]*|ION[A-Za-z0-9_]*))::([A-Za-z_][A-Za-z0-9_]*)', s):
        methods.add(f"{m.group(1)}::{m.group(2)}")
    # standalone tokens that are exactly class names in reflection table
    t = s.strip()
    if re.fullmatch(r'[AUF]ION[A-Za-z0-9_]*', t):
        classes.add(t)

with open('captures/exe_native_classes.txt', 'w') as fh:
    fh.write("\n".join(sorted(classes)) + "\n")
with open('captures/exe_native_methods.txt', 'w') as fh:
    fh.write("\n".join(sorted(methods)) + "\n")
print(f"classes={len(classes)} methods={len(methods)}")
# game source files
src = [l for l in lines if 'NeoION\\MainBranch' in l or 'Source\\IONBranch' in l or 'Source\\IONLoadingScreen' in l]
with open('captures/exe_game_source_paths.txt', 'w') as fh:
    fh.write("\n".join(sorted(set(src))) + "\n")
print(f"game_source_paths={len(set(src))}")
for s in sorted(set(src))[:50]:
    print(s)
