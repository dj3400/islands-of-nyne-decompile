#!/usr/bin/env python
"""Static strings/reflection inventory of the UE4.20 shipping exe (no execution)."""
import re, struct, sys, hashlib

path = sys.argv[1]
data = open(path, 'rb').read()
print(f"file={path}")
print(f"size={len(data)} sha256={hashlib.sha256(data).hexdigest()} md5={hashlib.md5(data).hexdigest()}")
# PE header basics
pe_off = struct.unpack_from('<I', data, 0x3c)[0]
machine, nsec, tstamp = struct.unpack_from('<HHI', data, pe_off + 4)
print(f"pe_offset=0x{pe_off:x} machine=0x{machine:04x} sections={nsec} linker_timestamp=0x{tstamp:08x} ({tstamp})")
opt = pe_off + 24
magic = struct.unpack_from('<H', data, opt)[0]
print(f"optional_header_magic=0x{magic:04x} ({'PE32+' if magic==0x20b else 'PE32'})")

ascii_strs = re.findall(rb'[\x20-\x7e]{6,}', data)
strs = [s.decode('latin1') for s in ascii_strs]
# utf16le strings
u16 = re.findall(rb'(?:[\x20-\x7e]\x00){5,}', data)
ustrs = [s.decode('utf-16-le') for s in u16]
allstr = strs + ustrs
print(f"ascii_strings={len(strs)} utf16_strings={len(ustrs)}")

def dump(name, lines):
    lines = sorted(set(lines))
    with open(name, 'w', encoding='utf-8', errors='replace') as fh:
        fh.write("\n".join(lines) + "\n")
    print(f"{name}: {len(lines)}")
    return lines

dump('captures/exe_strings_all.txt', allstr)
dump('captures/exe_strings_ion.txt',
     [s for s in allstr if 'ION' in s or 'NeoION' in s or 'islandsofnyne' in s.lower() or 'nyne' in s.lower()])
dump('captures/exe_source_paths.txt',
     [s for s in allstr if re.search(r'[A-Za-z]:\\.*\.(cpp|h|hpp)$', s.strip()) or '.cpp' in s and '\\' in s])
dump('captures/exe_urls.txt', [s for s in allstr if 'http://' in s or 'https://' in s])

classes = set()
for s in allstr:
    for m in re.finditer(r'/Script/IONBranch\.([A-Za-z_][A-Za-z0-9_]*)', s):
        classes.add(m.group(1))
    for m in re.finditer(r'IONBranch\.([A-Za-z_][A-Za-z0-9_]*)', s):
        classes.add(m.group(1))
dump('captures/exe_native_classes.txt', sorted(classes))

# UE 4.20 / build strings
dump('captures/exe_build_strings.txt',
     [s for s in allstr if '++UE4' in s or 'Release-4.20' in s or 'Win64-Shipping' in s or 'CL-' in s[:12]])
