#!/usr/bin/env python
"""
Header-level UE4 package fallback dumper (no uadump binary involved).
Parses FPackageFileSummary + name table + import map + export map for
cooked, mostly unversioned (VersionUE4=0) UE4.20 packages.
Object-version thresholds mirror unreal_asset 0.1.16:
  SERIALIZE_TEXT_IN_PACKAGES=459, ADD_STRING_ASSET_REFERENCES_MAP=384,
  ADDED_SEARCHABLE_NAMES=509, LOCALIZATION_ID(unversioned fallback)=515,
  LOAD_FOR_EDITOR_GAME=365, COOKED_ASSETS_IN_EDITOR_SUPPORT=485,
  PRELOAD_DEPENDENCIES_IN_COOKED_EXPORTS=507,
  TemplateIndex_IN_COOKED_EXPORTS=508, 64BIT_EXPORTMAP_SERIALSIZES=511
Usage: python header_dump.py <input_root> <output_root> [--only-missing <done_root>]
"""
import os, struct, sys

SUPPLIED_OBJECT_VERSION = 515

class Reader:
    def __init__(self, d):
        self.d = d; self.off = 0
    def i32(self):
        v = struct.unpack_from('<i', self.d, self.off)[0]; self.off += 4; return v
    def u32(self):
        v = struct.unpack_from('<I', self.d, self.off)[0]; self.off += 4; return v
    def i64(self):
        v = struct.unpack_from('<q', self.d, self.off)[0]; self.off += 8; return v
    def bytes(self, n):
        b = self.d[self.off:self.off+n]; self.off += n; return b
    def fstr(self):
        ln = self.i32()
        if ln > 0:
            s = self.d[self.off:self.off+ln]; self.off += ln
            return s.rstrip(b'\0').decode('latin1', 'replace')
        if ln < 0:
            w = -ln; s = self.d[self.off:self.off+w*2].decode('utf-16-le', 'replace'); self.off += w*2
            return s.rstrip('\0')
        return ""
    def fname(self):
        idx = self.i32(); num = self.i32(); return idx, num

def fname_str(pair, names):
    idx, num = pair
    base = names[idx] if 0 <= idx < len(names) else f"<name#{idx}>"
    return base if num == 0 else f"{base}_{num}"

def pkg_str(idx, imports, exports, names):
    if idx == 0: return "null"
    if idx > 0:
        e = exports[idx-1] if idx-1 < len(exports) else None
        return f"export{idx}:{e['name'] if e else '?'}"
    imp = imports[-idx-1] if -idx-1 < len(imports) else None
    return f"import{idx}:{imp['class_package']}.{imp['class_name']}:{imp['object_name']}" if imp else f"import{idx}"

def parse(path):
    d = open(path, 'rb').read()
    r = Reader(d)
    tag = r.u32()
    if tag != 0x9E2A83C1:
        raise ValueError(f"bad magic {tag:#x}")
    legacy = r.i32()
    if legacy != -4:
        r.bytes(4)  # LegacyUE3Version
    file_version = r.i32()
    unversioned = (file_version == 0)
    objver = SUPPLIED_OBJECT_VERSION if unversioned else file_version
    if legacy <= -8:
        r.i32()  # UE5 object version (not expected here)
    r.i32()  # license version
    if legacy <= -2:
        ncv = r.i32()
        if ncv != 0:
            raise ValueError(f"custom versions count={ncv} unsupported by fallback parser")
    header_size = r.i32()
    folder = r.fstr()
    flags = r.u32()
    name_count = r.i32(); name_offset = r.i32()
    if objver >= 459:  # gatherable text data (after soft object paths in UE5; UE4 order per crate)
        r.i32(); r.i32()
    export_count = r.i32(); export_offset = r.i32()
    import_count = r.i32(); import_offset = r.i32()
    depends_offset = r.i32()
    if objver >= 384:
        r.i32(); r.i32()  # soft package references
    if objver >= 509:
        r.i32()  # searchable names offset
    r.i32()  # thumbnail offset

    # name table: FString + hash (uint32 if objver>=504 VER_UE4_NAME_HASHES_SERIALIZED, else none)
    r.off = name_offset
    names = []
    for _ in range(name_count):
        names.append(r.fstr())
        if objver >= 504:
            r.u32()
    # import map: class_package, class_name, outer_index, object_name
    r.off = import_offset
    imports = []
    for _ in range(import_count):
        cp = r.fname(); cn = r.fname(); outer = r.i32(); on = r.fname()
        imports.append({
            'class_package': fname_str(cp, names), 'class_name': fname_str(cn, names),
            'outer': outer, 'object_name': fname_str(on, names)})
    # export map
    r.off = export_offset
    exports = []
    for _ in range(export_count):
        cls = r.i32(); sup = r.i32()
        templ = r.i32() if objver >= 508 else 0
        outer = r.i32(); oname = r.fname(); oflags = r.u32()
        if objver >= 511:
            ssize = r.i64(); soff = r.i64()
        else:
            ssize = r.i32(); soff = r.i32()
        r.i32(); r.i32(); r.i32()  # forced, not_for_client, not_for_server
        r.bytes(16)  # package guid
        r.u32()  # package flags (export)
        if objver >= 365: r.i32()
        if objver >= 485: r.i32()
        if objver >= 507:
            for _x in range(5): r.i32()
        exports.append({'class': cls, 'super': sup, 'template': templ, 'outer': outer,
                        'name': fname_str(oname, names), 'flags': oflags,
                        'serial_size': ssize, 'serial_offset': soff})
    return {
        'legacy': legacy, 'file_version': file_version, 'object_version': objver,
        'unversioned': unversioned, 'header_size': header_size, 'folder': folder,
        'flags': flags, 'depends_offset': depends_offset,
        'names': names, 'imports': imports, 'exports': exports, 'file_size': len(d)}

def render(rel, info, uexp_present, ubulk_present):
    out = [f"== {rel} ==", "[header-level fallback dump: name/import/export maps only; no properties/bytecode]",
           f"legacy_file_version={info['legacy']} file_version_ue4={info['file_version']} object_version_assumed={info['object_version']} unversioned={info['unversioned']}",
           f"header_size={info['header_size']} folder={info['folder']!r} package_flags=0x{info['flags']:x} depends_offset={info['depends_offset']}",
           f"uexp_present={uexp_present} ubulk_present={ubulk_present} uasset_bytes={info['file_size']}", "",
           f"-- NAME_MAP ({len(info['names'])} entries) --"]
    out += [f"{i}: {n}" for i, n in enumerate(info['names'])]
    out.append(""); out.append(f"-- IMPORTS ({len(info['imports'])} entries) --")
    for i, imp in enumerate(info['imports']):
        out.append(f"{i+1}({-(i+1)}): {imp['class_package']}/{imp['class_name']} outer={pkg_str(imp['outer'], info['imports'], info['exports'], info['names'])} name={imp['object_name']}")
    out.append(""); out.append(f"-- EXPORTS ({len(info['exports'])} entries) --")
    for i, e in enumerate(info['exports']):
        out.append(f"[{i+1}] name={e['name']} class={pkg_str(e['class'], info['imports'], info['exports'], info['names'])} super={pkg_str(e['super'], info['imports'], info['exports'], info['names'])} template={pkg_str(e['template'], info['imports'], info['exports'], info['names'])} outer={pkg_str(e['outer'], info['imports'], info['exports'], info['names'])} serial_size={e['serial_size']} serial_offset={e['serial_offset']}")
    return "\n".join(out) + "\n"

def main():
    inp, outp = sys.argv[1], sys.argv[2]
    only_missing = None
    if len(sys.argv) > 4 and sys.argv[3] == '--only-missing':
        only_missing = sys.argv[4]
    done = set()
    if only_missing and os.path.isdir(only_missing):
        for root, _dirs, files in os.walk(only_missing):
            for f in files:
                if f.endswith('.txt'):
                    rel = os.path.relpath(os.path.join(root, f), only_missing)
                    done.add(os.path.splitext(rel)[0])
    files = []
    for root, _dirs, fs in os.walk(inp):
        for f in fs:
            if f.lower().endswith(('.uasset', '.umap')):
                files.append(os.path.join(root, f))
    files.sort()
    ok = skip = fail = 0
    for p in files:
        rel = os.path.relpath(p, inp)
        stem = os.path.splitext(rel)[0]
        if stem in done:
            skip += 1; continue
        uexp = os.path.splitext(p)[0] + '.uexp'
        ubulk = os.path.splitext(p)[0] + '.ubulk'
        try:
            info = parse(p)
            text = render(rel, info, os.path.exists(uexp), os.path.exists(ubulk))
            op = os.path.join(outp, stem + '.txt')
            os.makedirs(os.path.dirname(op), exist_ok=True)
            with open(op, 'w', encoding='utf-8', errors='replace') as fh:
                fh.write(text)
            print(f"OK\t{rel}\tnames={len(info['names'])}\timports={len(info['imports'])}\texports={len(info['exports'])}")
            ok += 1
        except Exception as ex:
            print(f"FAIL\t{rel}\t{ex}")
            fail += 1
    print(f"done ok={ok} skip={skip} fail={fail}", file=sys.stderr)

if __name__ == '__main__':
    main()
