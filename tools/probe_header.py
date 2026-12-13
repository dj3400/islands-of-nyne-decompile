import struct, sys
p = sys.argv[1]
d = open(p, 'rb').read()
out = []
off = 0
def i32():
    global off
    v = struct.unpack_from('<i', d, off)[0]; off += 4; return v
def u32():
    global off
    v = struct.unpack_from('<I', d, off)[0]; off += 4; return v
def fstr():
    global off
    ln = i32()
    if ln > 0:
        s = d[off:off+ln]; off += ln; return s.rstrip(b'\0').decode('latin1')
    elif ln < 0:
        w = -ln; s = d[off:off+w*2].decode('utf-16-le', 'replace'); off += w*2; return s.rstrip('\0')
    return ""
out.append(f"len={len(d)} magic={d[:4].hex()}")
out.append(f"tag={hex(u32())}")
out.append(f"legacy={i32()}")
out.append(f"verUE4={i32()}")
out.append(f"verLic={i32()}")
n = i32(); out.append(f"customVersions={n}")
for i in range(n):
    g = d[off:off+16].hex(); off += 16; v = i32(); out.append(f" cv {g} {v}")
out.append(f"totalHeaderSize={i32()}")
out.append(f"packageName={fstr()!r}")
out.append(f"flags={hex(u32())}")
nc = i32(); no = i32(); out.append(f"nameCount={nc} nameOffset={no}")
ec = i32(); eo = i32(); out.append(f"exportCount={ec} exportOffset={eo}")
ic = i32(); io_ = i32(); out.append(f"importCount={ic} importOffset={io_}")
out.append(f"dependsOffset={i32()}")
out.append(f"next={[i32() for _ in range(10)]}")
# try name map at no: FString + uint16 hash
save = off
off = no
names = []
for i in range(min(nc, 8)):
    s = fstr(); h = struct.unpack_from('<H', d, off)[0]; off += 2
    names.append((s, hex(h)))
out.append(f"names_preview={names}")
out.append(f"name_map_end={off} exportOffset={eo} importOffset={io_}")
open(sys.argv[2], 'w').write("\n".join(out))
print("\n".join(out[:16]))
