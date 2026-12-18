#!/usr/bin/env python
"""PE + strings inventory for every binary in the install except IONBranch.exe
(already covered by captures/exe_strings_all.txt). Stock UE4.20 helper exe and
third-party DLLs: identity, PE headers, string counts, full sorted-unique
string dumps under captures/pe_strings_v12/."""
import hashlib, os, re, struct, sys

WS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
INSTALL = r"C:\Program Files (x86)\Steam\steamapps\common\Islands of Nyne Battle Royale"
OUT = os.path.join(WS, "captures", "pe_strings_v12")
os.makedirs(OUT, exist_ok=True)
SUMMARY = os.path.join(WS, "captures", "pe_summary_v12.tsv")

targets = []
for dp, _dn, fns in os.walk(INSTALL):
    for fn in fns:
        low = fn.lower()
        if low.endswith((".exe", ".dll")) and fn != "IONBranch.exe":
            targets.append(os.path.join(dp, fn))
targets.sort()
print(f"{len(targets)} PE files to inventory")

rows = []
for path in targets:
    data = open(path, "rb").read()
    sha = hashlib.sha256(data).hexdigest()
    meta = {"pe_offset": "", "machine": "", "sections": "", "timestamp": "", "magic": ""}
    try:
        pe = struct.unpack_from("<I", data, 0x3C)[0]
        machine, nsec, ts = struct.unpack_from("<HHI", data, pe + 4)
        magic = struct.unpack_from("<H", data, pe + 24)[0]
        meta = {"pe_offset": hex(pe), "machine": hex(machine), "sections": nsec,
                "timestamp": hex(ts), "magic": "PE32+" if magic == 0x20B else "PE32"}
    except Exception as e:
        meta["error"] = str(e)
    ascii_strs = [s.decode("latin1") for s in re.findall(rb"[\x20-\x7e]{6,}", data)]
    u16 = [s.decode("utf-16-le") for s in re.findall(rb"(?:[\x20-\x7e]\x00){5,}", data)]
    uniq = sorted(set(ascii_strs + u16))
    stem = os.path.splitext(os.path.basename(path))[0]
    outname = stem + ".txt"
    # disambiguate PROFILE variants etc. by full filename stem already unique enough;
    # APEX/PhysX PROFILE vs non-PROFILE differ in stem.
    with open(os.path.join(OUT, outname), "w", encoding="utf-8", errors="replace") as f:
        f.write("\n".join(uniq) + "\n")
    rel = os.path.relpath(path, INSTALL)
    rows.append((rel, len(data), sha, meta.get("machine", ""), meta.get("sections", ""),
                 meta.get("timestamp", ""), meta.get("magic", ""), len(ascii_strs), len(u16), len(uniq), outname))
    print(f"{rel}: {len(data)} bytes, {len(uniq)} unique strings -> captures/pe_strings_v12/{outname}", flush=True)

with open(SUMMARY, "w", encoding="utf-8") as f:
    f.write("relpath\tsize\tsha256\tmachine\tsections\ttimestamp\tmagic\tascii_count\tutf16_count\tunique_strings\tstrings_file\n")
    for r in rows:
        f.write("\t".join(str(x) for x in r) + "\n")
print(f"WROTE {SUMMARY} ({len(rows)} rows)")
