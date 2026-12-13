use std::io::Cursor;
use std::path::{Path, PathBuf};
use unreal_asset::{
    engine_version::EngineVersion,
    exports::{Export, ExportBaseTrait, ExportNormalTrait},
    properties::PropertyDataTrait,
    Asset,
};

fn clean_debug(s: String) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if s[i..].starts_with("name_map: RefCell {") {
            let mut depth = 0i32;
            let mut j = i + "name_map: RefCell ".len();
            let mut in_str = false;
            let mut esc = false;
            while j < bytes.len() {
                let c = bytes[j] as char;
                if in_str {
                    if esc { esc = false; } else if c == '\\' { esc = true; } else if c == '"' { in_str = false; }
                } else if c == '"' { in_str = true; }
                else if c == '{' { depth += 1; }
                else if c == '}' { depth -= 1; if depth == 0 { j += 1; break; } }
                j += 1;
            }
            out.push_str("name_map:<omitted>");
            i = j;
        } else {
            let ch_len = s[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
            out.push_str(&s[i..i + ch_len]);
            i += ch_len;
        }
    }
    out
}

fn dbg<T: std::fmt::Debug>(v: &T) -> String { clean_debug(format!("{:?}", v)) }

fn trunc(s: String, max: usize) -> String {
    if s.chars().count() > max {
        let t: String = s.chars().take(max).collect();
        format!("{} ...[truncated {} chars]", t, s.chars().count() - max)
    } else {
        s
    }
}

fn resolve(idx: i32, asset: &Asset<Cursor<Vec<u8>>>) -> String {
    if idx > 0 {
        let eidx = (idx - 1) as usize;
        if let Some(e) = asset.asset_data.exports.get(eidx) {
            return format!("export{}:{}", idx, e.get_base_export().object_name.get_content());
        }
        format!("export{}", idx)
    } else if idx < 0 {
        let iidx = (-idx - 1) as usize;
        if let Some(imp) = asset.imports.get(iidx) {
            return format!(
                "import{}:{}/{}.{}",
                idx,
                imp.class_package.get_content(),
                imp.class_name.get_content(),
                imp.object_name.get_content()
            );
        }
        format!("import{}", idx)
    } else {
        "null".to_string()
    }
}

fn dump_bytecode(
    bc: &Option<Vec<unreal_asset::kismet::KismetExpression>>,
    raw: &Option<Vec<u8>>,
    size: i32,
    out: &mut String,
) -> usize {
    let mut n = 0;
    out.push_str(&format!("  script_bytecode_size={}\n", size));
    match bc {
        Some(exprs) => {
            n = exprs.len();
            out.push_str(&format!("  script_bytecode_expressions={}\n", n));
            for (i, e) in exprs.iter().enumerate() {
                out.push_str(&format!("    [{}] {}\n", i, trunc(dbg(e), 1_000_000_000)));
            }
        }
        None => {
            out.push_str("  script_bytecode: <none parsed>\n");
        }
    }
    if let Some(r) = raw {
        if !r.is_empty() {
            out.push_str(&format!("  script_bytecode_raw_len={}\n", r.len()));
            let hex: String = r.iter().take(128).map(|b| format!("{:02x}", b)).collect();
            out.push_str(&format!("  script_bytecode_raw_head_hex={}\n", hex));
        }
    }
    n
}

fn dump_package(path: &Path, rel: &Path) -> (String, String) {
    // returns (status_line, text_dump or error)
    let mut data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => return (format!("FAIL\t{}\tread {}", path.display(), e), String::new()),
    };
    let stem = path.with_extension("");
    let uexp_path = stem.with_extension("uexp");
    let has_uexp = uexp_path.exists();
    if has_uexp {
        if let Ok(mut d) = std::fs::read(&uexp_path) {
            data.append(&mut d);
        }
    }
    let ubulk_path = stem.with_extension("ubulk");
    let has_ubulk = ubulk_path.exists();
    // NOTE: not appending .ubulk; bulk payloads (pixels/vertices) are not needed for BP/property dump

    match Asset::new(Cursor::new(data), None, EngineVersion::VER_UE4_20) {
        Err(e) => (
            format!(
                "FAIL\t{}\tuexp={}\tubulk={}\t{}",
                rel.display(),
                has_uexp,
                has_ubulk,
                trunc(format!("{:?}", e), 300)
            ),
            String::new(),
        ),
        Ok(asset) => {
            let mut out = String::new();
            let names = asset.get_name_map().get_ref().get_name_map_index_list().to_vec();
            // The vendored unreal_asset patches FName Debug to print indices only,
            // so property formatting is linear again; the names-only (cheap) mode
            // below is retained but disabled.
            let cheap = false;
            out.push_str(&format!("== {} ==\n", rel.display()));
            out.push_str(&format!("uasset_bytes={}\nuexp_present={}\nubulk_present={}\n", path.metadata().map(|m| m.len()).unwrap_or(0), has_uexp, has_ubulk));
            out.push_str(&format!("object_version={:?}\npackage_flags={:?}\n", asset.asset_data.object_version, asset.asset_data.package_flags));
            out.push_str(&format!("\n-- NAME_MAP ({} entries) --\n", names.len()));
            for (i, n) in names.iter().enumerate() {
                out.push_str(&format!("{}: {}\n", i, n));
            }
            out.push_str(&format!("\n-- IMPORTS ({} entries) --\n", asset.imports.len()));
            for (i, imp) in asset.imports.iter().enumerate() {
                out.push_str(&format!(
                    "{}({}): {}.{} outer={} name={}\n",
                    i + 1,
                    -(i as i32) - 1,
                    imp.class_package.get_content(),
                    imp.class_name.get_content(),
                    resolve(imp.outer_index.index, &asset),
                    imp.object_name.get_content()
                ));
            }
            let mut total_bc = 0usize;
            out.push_str(&format!("\n-- EXPORTS ({} entries) --\n", asset.asset_data.exports.len()));
            for (i, e) in asset.asset_data.exports.iter().enumerate() {
                let b = e.get_base_export();
                let variant = match e {
                    Export::BaseExport(_) => "BaseExport",
                    Export::ClassExport(_) => "ClassExport",
                    Export::EnumExport(_) => "EnumExport",
                    Export::LevelExport(_) => "LevelExport",
                    Export::NormalExport(_) => "NormalExport",
                    Export::PropertyExport(_) => "PropertyExport",
                    Export::RawExport(_) => "RawExport",
                    Export::StringTableExport(_) => "StringTableExport",
                    Export::StructExport(_) => "StructExport",
                    Export::FunctionExport(_) => "FunctionExport",
                    Export::DataTableExport(_) => "DataTableExport",
                };
                out.push_str(&format!(
                    "\n[{}] {} name={} class={} super={} template={} outer={} serial_size={} serial_offset={} not_for_client={} not_for_server={}\n",
                    i + 1,
                    variant,
                    b.object_name.get_content(),
                    resolve(b.class_index.index, &asset),
                    resolve(b.super_index.index, &asset),
                    resolve(b.template_index.index, &asset),
                    resolve(b.outer_index.index, &asset),
                    b.serial_size,
                    b.serial_offset,
                    b.not_for_client,
                    b.not_for_server
                ));
                match e {
                    Export::StructExport(s) => {
                        out.push_str(&format!(
                            "  super_struct={} children={:?}\n",
                            resolve(s.super_struct.index, &asset),
                            s.children
                                .iter()
                                .map(|c| resolve(c.index, &asset))
                                .collect::<Vec<_>>()
                        ));
                        out.push_str("  loaded_properties:\n");
                        for p in &s.loaded_properties {
                            if cheap {
                                out.push_str("    (loaded property omitted: large package)\n");
                            } else {
                                out.push_str(&format!("    {}\n", trunc(dbg(p), 1_000_000_000)));
                            }
                        }
                        total_bc += dump_bytecode(
                            &s.script_bytecode,
                            &s.script_bytecode_raw,
                            s.script_bytecode_size,
                            &mut out,
                        );
                    }
                    Export::FunctionExport(f) => {
                        out.push_str(&format!(
                            "  function_flags={:?} super_struct={} children={:?}\n",
                            f.function_flags,
                            resolve(f.struct_export.super_struct.index, &asset),
                            f.struct_export
                                .children
                                .iter()
                                .map(|c| resolve(c.index, &asset))
                                .collect::<Vec<_>>()
                        ));
                        out.push_str("  loaded_properties:\n");
                        for p in &f.struct_export.loaded_properties {
                            if cheap {
                                out.push_str("    (loaded property omitted: large package)\n");
                            } else {
                                out.push_str(&format!("    {}\n", trunc(dbg(p), 1_000_000_000)));
                            }
                        }
                        total_bc += dump_bytecode(
                            &f.struct_export.script_bytecode,
                            &f.struct_export.script_bytecode_raw,
                            f.struct_export.script_bytecode_size,
                            &mut out,
                        );
                    }
                    Export::DataTableExport(t) => {
                        out.push_str(&format!("  ROWS {}\n", t.table.data.len()));
                        for r in &t.table.data {
                            out.push_str(&format!("  ROW {}\n", r.name.get_content()));
                            for p in &r.value {
                                out.push_str(&format!(
                                    "    {} = {}\n",
                                    p.get_name().get_content(),
                                    trunc(dbg(p), 1_000_000_000)
                                ));
                            }
                        }
                    }
                    Export::EnumExport(_) => {
                        out.push_str(&format!("  {}\n", trunc(dbg(e), 1_000_000_000)));
                    }
                    Export::RawExport(_) => {
                        if let Export::RawExport(r) = e {
                            out.push_str(&format!("  raw_data_len={}\n", r.data.len()));
                            out.push_str("  raw_data_hex_begin\n");
                            for chunk in r.data.chunks(64) {
                                let hex: String = chunk.iter().map(|b| format!("{:02x}", b)).collect();
                                out.push_str(&format!("    {}\n", hex));
                            }
                            out.push_str("  raw_data_hex_end\n");
                        }
                    }
                    _ => {}
                }
                if let Some(ne) = e.get_normal_export() {
                    if !ne.properties.is_empty() {
                        out.push_str("  properties:\n");
                        for p in &ne.properties {
                            if cheap {
                                out.push_str(&format!("    {} (value omitted: large package)\n", p.get_name().get_content()));
                            } else {
                                out.push_str(&format!(
                                    "    {} = {}\n",
                                    p.get_name().get_content(),
                                    trunc(dbg(p), 1_000_000_000)
                                ));
                            }
                        }
                    }
                    if !ne.extras.is_empty() {
                        out.push_str(&format!("  extras_len={}\n", ne.extras.len()));
                    }
                }
            }
            (
                format!(
                    "OK\t{}\tnames={}\timports={}\texports={}\tbytecode_exprs={}\tubulk={}",
                    rel.display(),
                    names.len(),
                    asset.imports.len(),
                    asset.asset_data.exports.len(),
                    total_bc,
                    has_ubulk
                ),
                out,
            )
        }
    }
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                collect(&p, out);
            } else if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
                if ext.eq_ignore_ascii_case("uasset") || ext.eq_ignore_ascii_case("umap") {
                    out.push(p);
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: uadump <input_dir> <output_dir>");
        std::process::exit(2);
    }
    if std::env::var_os("UADUMP_SHOW_PANIC").is_none() {
        std::panic::set_hook(Box::new(|_| {})); // per-package panics are caught below and logged as FAIL
    }
    let input = PathBuf::from(&args[1]);
    let output = PathBuf::from(&args[2]);
    let mut files = Vec::new();
    collect(&input, &mut files);
    files.sort();
    eprintln!("found {} packages", files.len());
    let mut ok = 0;
    let mut fail = 0;
    for f in &files {
        let rel = f.strip_prefix(&input).unwrap_or(f).to_path_buf();
        // resume support: skip packages whose dump already exists on disk
        let mut existing = output.join(&rel);
        existing.set_extension("txt");
        if existing.exists() && existing.metadata().map(|m| m.len()).unwrap_or(0) > 0 {
            println!("SKIP\t{}", rel.display());
            ok += 1;
            continue;
        }
        let (status, text) = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            dump_package(f, &rel)
        })) {
            Ok(v) => v,
            Err(_) => (
                format!("FAIL\t{}\tpanic in asset parser (caught, skipped)", rel.display()),
                String::new(),
            ),
        };
        println!("{}", status);
        if status.starts_with("OK") {
            ok += 1;
            if !text.is_empty() {
                let mut outpath = output.join(&rel);
                outpath.set_extension("txt");
                if let Some(parent) = outpath.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(&outpath, text);
            }
        } else {
            fail += 1;
        }
    }
    eprintln!("done ok={} fail={}", ok, fail);
}
