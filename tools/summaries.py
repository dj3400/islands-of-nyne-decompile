#!/usr/bin/env python
import os, re
from collections import Counter

def lp(p):
    ap = os.path.abspath(p)
    return '\\\\?\\' + ap if len(ap) > 240 else p

# 1) bytecode totals from first uadump run log
total_expr = 0; files_expr = 0; ok = 0
logp = 'captures/uadump_ionbranch.log'
if os.path.exists(logp):
    for line in open(logp, encoding='utf-8', errors='replace'):
        if line.startswith('OK\t'):
            ok += 1
            m = re.search(r'bytecode_exprs=(\d+)', line)
            if m:
                n = int(m.group(1)); total_expr += n
                if n: files_expr += 1
print(f"uadump_ok_lines={ok} files_with_bytecode={files_expr} total_kismet_expressions={total_expr}")

# 2) BP hierarchy + functions for Core/Items/Gameplay (full dumps)
root = 'decompiled/IONBranch/Content/ION'
hier = []
funcs = []
for sub in ['Core', 'Items', 'Gameplay']:
    base = os.path.join(root, sub)
    for r, _d, fs in os.walk(base):
        for f in fs:
            if not f.endswith('.txt'): continue
            p = os.path.join(r, f)
            rel = os.path.relpath(p, 'decompiled/IONBranch')
            try:
                text = open(lp(p), encoding='utf-8', errors='replace').read()
            except OSError:
                continue
            for m in re.finditer(r'^\[\d+\] ClassExport name=(\S+) .*?super=(\S+)', text, re.M):
                hier.append(f"{rel}\t{m.group(1)}\tsuper={m.group(2)}")
            fn = re.findall(r'^\[\d+\] FunctionExport name=(\S+)', text, re.M)
            if fn:
                funcs.append(f"{rel}\t{len(fn)}\t{','.join(fn)}")
open('captures/bp_hierarchy_core_items.txt', 'w').write("\n".join(sorted(hier)) + "\n")
open('captures/bp_functions_core_items.txt', 'w').write("\n".join(sorted(funcs)) + "\n")
print(f"bp_hierarchy_entries={len(hier)} bp_files_with_functions={len(funcs)}")

# 3) DataTable exports anywhere in full dumps
dts = []
for r, _d, fs in os.walk('decompiled/IONBranch'):
    for f in fs:
        if not f.endswith('.txt'): continue
        p = os.path.join(r, f)
        try:
            text = open(lp(p), encoding='utf-8', errors='replace').read()
        except OSError:
            continue
        if 'DataTableExport' in text:
            rows = re.findall(r'^\s+ROWS (\d+)', text, re.M)
            rel = os.path.relpath(p, 'decompiled')
            dts.append(f"{rel}\trows={rows}")
open('captures/datatables.txt', 'w').write("\n".join(sorted(dts)) + "\n")
print(f"datatable_files={len(dts)}")
for d in sorted(dts)[:20]: print(" DT", d)

# 4) BlueprintGeneratedClass parent (native) classes across ALL full dumps: ClassExport super=import.../Script/IONBranch.X
parents = Counter()
for r, _d, fs in os.walk('decompiled/IONBranch'):
    for f in fs:
        if not f.endswith('.txt'): continue
        p = os.path.join(r, f)
        try:
            text = open(lp(p), encoding='utf-8', errors='replace').read()
        except OSError:
            continue
        for m in re.finditer(r'ClassExport name=(\S+) .*?super=\S*?\.([A-Za-z0-9_]+)(?:\s|$)', text):
            parents[m.group(2)] += 1
open('captures/bp_native_parents.txt', 'w').write("\n".join(f"{k}\t{v}" for k, v in parents.most_common()) + "\n")
print(f"distinct_native_parents_in_full_dumps={len(parents)}")
