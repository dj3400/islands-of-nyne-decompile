#!/usr/bin/env python
"""Build IslandsOfNyne v1.2 release zips (mirrors v1.1 layout + CEF native set)."""
import hashlib, os, zipfile

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(WS, "release_assets")
os.makedirs(OUT, exist_ok=True)

def add_tree(zf, src_dir, arc_prefix):
    n = 0
    for dp, _dn, fns in os.walk(src_dir):
        for fn in sorted(fns):
            full = os.path.join(dp, fn)
            arc = os.path.join(arc_prefix, os.path.relpath(full, src_dir)).replace("\\", "/")
            zf.write(full, arc)
            n += 1
    return n

def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()

# --- Decompile zip ---
p1 = os.path.join(OUT, "IslandsOfNyne-Decompile-v1.2.zip")
with zipfile.ZipFile(p1, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
    c1 = add_tree(zf, os.path.join(WS, "decompiled"), "decompiled")
    c2 = add_tree(zf, os.path.join(WS, "captures"), "captures")
    for f in ("REPORT.md", "notes.md", "README.md"):
        zf.write(os.path.join(WS, f), f)
print(f"{p1}: decompiled={c1} captures={c2} size={os.path.getsize(p1)} sha256={sha256(p1)}", flush=True)

# --- Native zip ---
p2 = os.path.join(WS, "release_assets", "IslandsOfNyne-Native-v1.2.zip")
with zipfile.ZipFile(p2, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
    c1 = add_tree(zf, os.path.join(WS, "native", "decompiled_all"), "native-decompiled-all")
    c2 = add_tree(zf, os.path.join(WS, "native", "decompiled"), "native-decompiled")
    c3 = add_tree(zf, os.path.join(WS, "native", "decompiled_cef"), "native-decompiled-cef")
print(f"{p2}: all={c1} ion={c2} cef={c3} size={os.path.getsize(p2)} sha256={sha256(p2)}", flush=True)
print("DONE")
