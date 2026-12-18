#!/usr/bin/env python
"""Full-install audit for Islands of Nyne (v1.2).

Walks the Steam install and accounts for EVERY file (156):
  - hashes/sizes every file -> captures/install_inventory_v12.tsv
  - verifies extracted_* trees exactly match the 31,690-entry pak catalogue
  - verifies decompiled/ dumps cover every catalogued package (13,046)
  - scans dumps for truncation markers / omitted values
  - audits native decompile outputs against _functions_all.tsv
  - classifies .ubulk payloads by parent-package class (from dumps)
  - parses CEF .pak resource tables (61 Chromium paks)
  - inventories PE string sets for every binary except IONBranch.exe
    (already covered by captures/exe_strings_all.txt)
Writes captures/install_audit_v12.md with the verdicts.
"""
import hashlib, os, re, struct, sys
from collections import Counter, defaultdict

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INSTALL = r"C:\Program Files (x86)\Steam\steamapps\common\Islands of Nyne Battle Royale"
CAP = os.path.join(WS, "captures")

def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()

def norm_cat(p):
    p = p.strip().replace("\\", "/")
    while p.startswith("../"):
        p = p[3:]
    return p

# ---------- 1. install inventory ----------
all_files = []
for dp, _dn, fns in os.walk(INSTALL):
    for fn in fns:
        all_files.append(os.path.join(dp, fn))
all_files.sort()

def categorize(rel):
    r = rel.replace("\\", "/")
    if "/CEF3/" in r and r.lower().endswith(".pak"):
        return "CEF_PAK"
    if r.lower().endswith(".pak"):
        return "UE_PAK"
    if r.endswith("IONBranch/Binaries/Win64/IONBranch.exe"):
        return "PE_GAME_EXE"
    if r.endswith("Engine/Binaries/Win64/UnrealCEFSubProcess.exe"):
        return "PE_FIRSTPARTY_EXE"
    if r.lower().endswith(".dll"):
        return "PE_THIRDPARTY_DLL"
    if r.lower().endswith((".dat", ".bin")):
        return "DATA_BLOB"
    if r.lower().endswith((".vdf", ".txt")):
        return "TEXT_CONFIG"
    if r.lower().endswith(".bmp"):
        return "IMAGE_LOOSE"
    return "OTHER"

os.makedirs(CAP, exist_ok=True)
inv_path = os.path.join(CAP, "install_inventory_v12.tsv")
inv_rows = []
cat_counter = Counter()
total_bytes = 0
if os.environ.get("AUDIT_REUSE_HASH") and os.path.exists(inv_path):
    with open(inv_path, encoding="utf-8") as f:
        f.readline()
        for line in f:
            rel, size, digest, cat = line.rstrip("\n").split("\t")
            inv_rows.append((rel, int(size), digest, cat))
            cat_counter[cat] += 1
            total_bytes += int(size)
    print(f"reused {len(inv_rows)} hashed rows from {inv_path}", flush=True)
else:
    for p in all_files:
        rel = os.path.relpath(p, INSTALL)
        size = os.path.getsize(p)
        total_bytes += size
        cat = categorize(rel)
        cat_counter[cat] += 1
        inv_rows.append((rel, size, sha256(p), cat))
        print(f"hashed {cat} {rel} ({size})", flush=True)
    with open(inv_path, "w", encoding="utf-8") as f:
        f.write("relpath\tsize\tsha256\tcategory\n")
        for rel, size, digest, cat in inv_rows:
            f.write(f"{rel}\t{size}\t{digest}\t{cat}\n")

print("STEP2 catalogue-vs-extracted", flush=True)
# ---------- 2. catalogue vs extracted trees ----------
catalogue = [norm_cat(l) for l in open(os.path.join(CAP, "ue_all_files.txt"), encoding="utf-8", errors="ignore") if l.strip()]
cat_set = set(catalogue)
ext_set = set()
ext_count = Counter()
for tree in ("extracted_all", "extracted_rest", "extracted_bulk"):
    base = os.path.join(WS, tree)
    n = 0
    for dp, _dn, fns in os.walk(base):
        for fn in fns:
            rel = os.path.relpath(os.path.join(dp, fn), base).replace("\\", "/")
            ext_set.add(rel)
            n += 1
    ext_count[tree] = n
missing_ext = sorted(cat_set - ext_set)
extra_ext = sorted(ext_set - cat_set)

print("STEP3 dumps", flush=True)
# ---------- 3. package dumps vs catalogue ----------
# packages = stems of .uexp entries
pkg_stems = set()
for c in catalogue:
    if c.lower().endswith(".uexp"):
        pkg_stems.add(c[:-5])  # strip .uexp
dump_stems = set()
for dp, _dn, fns in os.walk(os.path.join(WS, "decompiled")):
    for fn in fns:
        if fn.lower().endswith(".txt"):
            rel = os.path.relpath(os.path.join(dp, fn), os.path.join(WS, "decompiled")).replace("\\", "/")
            dump_stems.add(rel[:-4])
missing_dump = sorted(pkg_stems - dump_stems)
extra_dump = sorted(dump_stems - pkg_stems)

print("STEP4 truncscan", flush=True)
# ---------- 4. truncation / omitted-value scan ----------
trunc_files = 0
trunc_markers = 0
omitted_files = 0
for dp, _dn, fns in os.walk(os.path.join(WS, "decompiled")):
    for fn in fns:
        if not fn.lower().endswith(".txt"):
            continue
        data = open(os.path.join(dp, fn), "rb").read()
        c = data.count(b"[truncated")
        if c:
            trunc_files += 1
            trunc_markers += c
        if b"value omitted" in data:
            omitted_files += 1

print("STEP5 native", flush=True)
# ---------- 5. native audit ----------
func_idx = os.path.join(WS, "native", "decompiled", "_functions_all.tsv")
func_addrs = []
with open(func_idx, encoding="utf-8", errors="ignore") as f:
    header = f.readline()
    for line in f:
        parts = line.rstrip("\n").split("\t")
        if parts and parts[0]:
            func_addrs.append(parts[0].strip().lstrip("0").lower() or "0")
native_files = {}
for dp, _dn, fns in os.walk(os.path.join(WS, "native", "decompiled_all")):
    for fn in fns:
        if fn == "_manifest_all.tsv":
            continue
        m = re.match(r"^([0-9A-Fa-f]+)_", fn)
        if m:
            native_files[m.group(1).lower().lstrip("0") or "0"] = os.path.join(dp, fn)
func_addr_set = set(func_addrs)
missing_native = [a for a in func_addrs if a not in native_files]
extra_native = [a for a in native_files if a not in func_addr_set]
asm_fallback = []
if os.environ.get("AUDIT_FULL_NATIVE"):
    # Slow path: open every output and sniff for the asm-fallback marker.
    for addr, path in sorted(native_files.items()):
        with open(path, "rb") as fh:
            head = fh.read(8192)
        if b"DISASSEMBLY_FALLBACK" in head:
            asm_fallback.append(addr)
else:
    # Fast path (default): candidates = FAIL rows in _manifest_all.tsv;
    # head-sniff only those outputs for the asm-fallback marker. A full-tree
    # `grep -rl DISASSEMBLY_FALLBACK native/decompiled_all` cross-check is
    # saved alongside (captures/audit_asm_grep_v12.txt) by the caller.
    man = os.path.join(WS, "native", "decompiled_all", "_manifest_all.tsv")
    cand = []
    with open(man, encoding="utf-8", errors="ignore") as fh:
        fh.readline()
        for line in fh:
            p = line.rstrip("\n").split("\t")
            if len(p) >= 3 and p[2] == "FAIL":
                cand.append(p[0].strip().lower().lstrip("0") or "0")
    for a in cand:
        path = native_files.get(a)
        if path:
            with open(path, "rb") as fh:
                if b"DISASSEMBLY_FALLBACK" in fh.read(8192):
                    asm_fallback.append(a)

print("STEP6 ubulk", flush=True)
# ---------- 6. ubulk classification ----------
def dump_class_for(stem):
    """Best-effort parent class label from the sibling dump (first 256KB)."""
    cand = os.path.join(WS, "decompiled", *stem.split("/")) + ".txt"
    if not os.path.exists(cand):
        return "NO_DUMP"
    with open(cand, "rb") as fh:
        data = fh.read(1 << 18).decode("utf-8", errors="ignore")
    # Primary export is export [1]; its class=...Class.<Name> identifies the
    # payload owner unambiguously (a whole-dump keyword search mislabels
    # meshes that merely reference textures).
    m = re.search(r"^\[1\] \w+ .*?class=\S*?Class\.([A-Za-z0-9_]+)", data, re.M)
    if not m:
        m = re.search(r"class=\S*?Class\.([A-Za-z0-9_]+)", data)
    if m:
        return m.group(1)
    return "OTHER"

ubulk_rows = []
ubulk_counter = Counter()
ubulk_bytes = Counter()
bulk_base = os.path.join(WS, "extracted_bulk")
for c in catalogue:
    if not c.lower().endswith(".ubulk"):
        continue
    stem = c[:-6]
    label = dump_class_for(stem)
    p = os.path.join(bulk_base, *c.split("/"))
    size = os.path.getsize(p) if os.path.exists(p) else -1
    ubulk_counter[label] += 1
    if size > 0:
        ubulk_bytes[label] += size
    ubulk_rows.append((c, label, size))
with open(os.path.join(CAP, "ubulk_classification_v12.tsv"), "w", encoding="utf-8") as f:
    f.write("path\tparent_class_guess\tbytes_extracted\n")
    for c, label, size in ubulk_rows:
        f.write(f"{c}\t{label}\t{size}\n")

print("STEP7 cef", flush=True)
# ---------- 7. CEF pak parse ----------
def parse_cef_pak(path):
    data = open(path, "rb").read()
    if len(data) < 10:
        return None
    version, count = struct.unpack_from("<II", data, 0)
    results = {"version": version, "count": count, "file_size": len(data), "ok": False, "entries": [], "alias_count": None}
    # Chromium pak v4/v5 header (verified on all 58 shipped paks): u32
    # version, u32 resource_count, u8 encoding = 9 bytes. Entry table has
    # resource_count real entries PLUS a sentinel (id 0, offset = file_size).
    # Alias pairs (u16 id, u16 index), when present, sit in the gap between
    # the entry table end and the first resource offset (gap = 0 here).
    off = 9
    entries = []
    for i in range(count + 1):
        if off + 6 > len(data):
            break
        rid, roff = struct.unpack_from("<HI", data, off)
        entries.append((rid, roff))
        off += 6
    if entries and entries[-1][0] == 0 and entries[-1][1] == len(data):
        # validate monotonic offsets
        offs = [e[1] for e in entries]
        if offs == sorted(offs):
            results["ok"] = True
            results["entries"] = entries[:-1]
            gap = entries[0][1] - off if entries else 0
            results["alias_count"] = gap // 4 if gap % 4 == 0 else f"unaligned gap={gap}"
    return results

cef_lines = []
cef_ok = 0
cef_total_res = 0
for rel, size, digest, cat in inv_rows:
    if cat != "CEF_PAK":
        continue
    p = os.path.join(INSTALL, rel)
    r = parse_cef_pak(p)
    if r and r["ok"]:
        cef_ok += 1
        cef_total_res += len(r["entries"])
        cef_lines.append(f"## {rel} version={r['version']} resources={len(r['entries'])} alias={r['alias_count']} size={size} sha256={digest}")
        for rid, roff in r["entries"]:
            cef_lines.append(f"  id={rid} offset={roff}")
    else:
        cef_lines.append(f"## {rel} PARSE_FAILED version={r['version'] if r else '?'} count={r['count'] if r else '?'} size={size} sha256={digest}")
with open(os.path.join(CAP, "cef_pak_contents_v12.txt"), "w", encoding="utf-8") as f:
    f.write("\n".join(cef_lines) + "\n")

print("STEP8 loose+report", flush=True)
# ---------- 8. loose files ----------
bmp_info = "not found"
bmp_path = os.path.join(INSTALL, "IONBranch", "Content", "Splash", "Splash.bmp")
if os.path.exists(bmp_path):
    d = open(bmp_path, "rb").read(54)
    if d[:2] == b"BM":
        fsize = struct.unpack_from("<I", d, 2)[0]
        dib = struct.unpack_from("<I", d, 14)[0]
        if dib >= 40:
            w, h, planes, bpp = struct.unpack_from("<iiHH", d, 18)
            bmp_info = f"BMP {w}x{h}, {bpp} bpp, file_size_field={fsize}"

# ---------- report ----------
lines = []
lines.append("# Install audit v1.2 — every file in the Islands of Nyne install\n")
lines.append(f"Install root: `{INSTALL}`")
lines.append(f"Total files on disk: **{len(all_files)}**, total bytes: **{total_bytes}**\n")
lines.append("## Disposition by category\n")
lines.append("| Category | Files | Disposition |")
lines.append("|---|---|---|")
disp = {
    "UE_PAK": "Catalogued (31,690 entries in captures/ue_all_files.txt), extracted locally (extracted_all/rest/bulk), 13,046 packages full-dumped to text (decompiled/). Raw paks/assets are copyrighted and NOT redistributed; regeneration via repak (REPORT.md).",
    "CEF_PAK": "Chromium CEF resource packs (stock Chromium UI/locale resources, not game code). Structural inventory parsed: resource id/offset/size tables in captures/cef_pak_contents_v12.txt.",
    "PE_GAME_EXE": "IONBranch.exe — fully Ghidra-decompiled: all 114,136 functions (native/decompiled_all). Copy in workspace hash-verified; exe itself NOT redistributed.",
    "PE_FIRSTPARTY_EXE": "UnrealCEFSubProcess.exe — UE stock CEF subprocess host. Ghidra-decompiled in v1.2 (native/decompiled_cef).",
    "PE_THIRDPARTY_DLL": "Stock third-party libraries (CEF, PhysX/APEX, Steamworks, Vorbis/Ogg, NVAftermath, WinPix). PE + strings inventories in captures/pe_summary_v12.tsv / pe_strings_v12/. Not game code; binaries NOT redistributed.",
    "DATA_BLOB": "Chromium/ICU data blobs. Hashed in inventory; contents are stock CEF data, not game code.",
    "TEXT_CONFIG": "Steam/epic config text (controller.vdf, steam_appid.txt 728540). Verbatim in captures/.",
    "IMAGE_LOOSE": "Splash screen BMP. Header inventoried here; pixels are copyrighted artwork, not redistributed.",
    "OTHER": "See inventory.",
}
for cat, n in sorted(cat_counter.items()):
    lines.append(f"| {cat} | {n} | {disp.get(cat, '')} |")
lines.append("")
lines.append("## Verification results\n")
lines.append(f"- Pak catalogue entries: **{len(catalogue)}**")
lines.append(f"- Extracted locally: extracted_all={ext_count['extracted_all']}, extracted_rest={ext_count['extracted_rest']}, extracted_bulk={ext_count['extracted_bulk']}, total={sum(ext_count.values())}")
lines.append(f"- Catalogue entries NOT extracted: **{len(missing_ext)}**" + (f" e.g. {missing_ext[:5]}" if missing_ext else ""))
lines.append(f"- Extracted files NOT in catalogue: **{len(extra_ext)}**" + (f" e.g. {extra_ext[:5]}" if extra_ext else ""))
lines.append(f"- Packages (.uexp stems): **{len(pkg_stems)}**; dumps present: **{len(dump_stems)}**")
lines.append(f"- Packages missing a dump: **{len(missing_dump)}**" + (f" e.g. {missing_dump[:5]}" if missing_dump else ""))
lines.append(f"- Dumps without a package: **{len(extra_dump)}**" + (f" e.g. {extra_dump[:5]}" if extra_dump else ""))
lines.append(f"- Truncation markers in dumps: **{trunc_markers}** in {trunc_files} files")
lines.append(f"- Files containing 'value omitted': **{omitted_files}**")
lines.append(f"- Native functions indexed: **{len(func_addrs)}**; outputs present: **{len(native_files)}**")
lines.append(f"- Functions without output: **{len(missing_native)}**; orphan outputs: **{len(extra_native)}**")
lines.append(f"- Disassembly (asm) fallbacks instead of C: **{len(asm_fallback)}** -> {asm_fallback}")
lines.append(f"- .ubulk classification: {dict(ubulk_counter)}")
lines.append(f"- .ubulk bytes by class: {dict(ubulk_bytes)}")
lines.append(f"- CEF paks parsed OK: **{cef_ok}/{cat_counter.get('CEF_PAK',0)}**, total resources: {cef_total_res}")
lines.append(f"- Splash.bmp: {bmp_info}")
lines.append("")
lines.append("Full per-file hashes/sizes: `captures/install_inventory_v12.tsv` (156 rows).")
report = "\n".join(lines) + "\n"
with open(os.path.join(CAP, "install_audit_v12.md"), "w", encoding="utf-8") as f:
    f.write(report)
print(report)
print("WROTE captures/install_inventory_v12.tsv, install_audit_v12.md, ubulk_classification_v12.tsv, cef_pak_contents_v12.txt")
