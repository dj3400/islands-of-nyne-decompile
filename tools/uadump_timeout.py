#!/usr/bin/env python
"""
Per-file-timeout runner around uadump.exe (batch uadump can hang forever in a
parser loop on huge level packages, e.g. Mlv_Island01.umap with a 224 MB .uexp).
Each package is staged via hardlinks into _tmp_one/, uadump runs as a child
process with an external timeout; on timeout the child is killed, the package
is logged TIMEOUT and skipped (its header-level dump remains the fallback).
Resume-safe: packages whose output .txt already exists are skipped.

Usage:
  python tools/uadump_timeout.py <input_root> <output_root> <kind:all|uasset|umap>
                                 <timeout_sec> <timeout_umap_sec> <logfile> [offset] [limit]
Output .txt files mirror input_root-relative paths under output_root.
"""
import os, shutil, subprocess, sys, time

UADUMP = r"tools\uadump\target\release\uadump.exe"
TMP = "_tmp_one"

def link_or_copy(src, dst):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    try:
        os.link(src, dst)
    except OSError:
        shutil.copy2(src, dst)

def main():
    inp, outp, kind = sys.argv[1], sys.argv[2], sys.argv[3]
    t_asset, t_umap = float(sys.argv[4]), float(sys.argv[5])
    logpath = sys.argv[6]
    offset = int(sys.argv[7]) if len(sys.argv) > 7 else 0
    limit = int(sys.argv[8]) if len(sys.argv) > 8 else 0

    files = []
    for r, _ds, fs in os.walk(inp):
        for f in fs:
            if f.lower().endswith(('.uasset', '.umap')):
                files.append(os.path.join(r, f))
    files.sort(key=lambda p: tuple(p.split(os.sep)))

    todo = []
    for f in files:
        is_umap = f.lower().endswith('.umap')
        if kind == 'uasset' and is_umap: continue
        if kind == 'umap' and not is_umap: continue
        rel = os.path.relpath(f, inp)
        out_txt = os.path.join(outp, os.path.splitext(rel)[0] + '.txt')
        if os.path.exists(out_txt) and os.path.getsize(out_txt) > 0:
            continue
        todo.append(f)
    if limit:
        todo = todo[offset:offset+limit]
    elif offset:
        todo = todo[offset:]

    log = open(logpath, 'a', encoding='utf-8')
    print(f"todo={len(todo)} kind={kind} timeouts asset={t_asset}s umap={t_umap}s", file=log, flush=True)
    done_ok = done_to = done_fail = 0
    for i, f in enumerate(todo):
        rel = os.path.relpath(f, inp)
        if os.path.isdir(TMP):
            shutil.rmtree(TMP, ignore_errors=True)
        link_or_copy(f, os.path.join(TMP, rel))
        uexp = os.path.splitext(f)[0] + '.uexp'
        if os.path.exists(uexp):
            link_or_copy(uexp, os.path.join(TMP, os.path.splitext(rel)[0] + '.uexp'))
        is_umap = f.lower().endswith('.umap')
        timeout = t_umap if is_umap else t_asset
        t0 = time.time()
        try:
            r = subprocess.run([UADUMP, TMP, outp], capture_output=True, text=True, timeout=timeout)
            el = time.time() - t0
            line = next((l for l in r.stdout.splitlines() if l.strip()), f"rc={r.returncode}")
            if line.startswith('FAIL'):
                done_fail += 1
            else:
                done_ok += 1
            print(f"{i}\t{'UMAP' if is_umap else 'ASSET'}\t{el:.1f}s\t{line[:220]}", file=log, flush=True)
        except subprocess.TimeoutExpired:
            el = time.time() - t0
            done_to += 1
            print(f"{i}\t{'UMAP' if is_umap else 'ASSET'}\t{el:.1f}s\tTIMEOUT\t{rel}", file=log, flush=True)
    if os.path.isdir(TMP):
        shutil.rmtree(TMP, ignore_errors=True)
    print(f"DONE ok={done_ok} timeout={done_to} fail={done_fail}", file=log, flush=True)
    log.close()

if __name__ == '__main__':
    main()
