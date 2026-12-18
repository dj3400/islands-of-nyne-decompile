# Install audit v1.2 — every file in the Islands of Nyne install

Install root: `C:\Program Files (x86)\Steam\steamapps\common\Islands of Nyne Battle Royale`
Total files on disk: **156**, total bytes: **21174750550**

## Disposition by category

| Category | Files | Disposition |
|---|---|---|
| CEF_PAK | 58 | Chromium CEF resource packs (stock Chromium UI/locale resources, not game code). Structural inventory parsed: resource id/offset/size tables in captures/cef_pak_contents_v12.txt. |
| DATA_BLOB | 3 | Chromium/ICU data blobs. Hashed in inventory; contents are stock CEF data, not game code. |
| IMAGE_LOOSE | 1 | Splash screen BMP. Header inventoried here; pixels are copyrighted artwork, not redistributed. |
| PE_FIRSTPARTY_EXE | 1 | UnrealCEFSubProcess.exe — UE stock CEF subprocess host. Ghidra-decompiled in v1.2 (native/decompiled_cef). |
| PE_GAME_EXE | 1 | IONBranch.exe — fully Ghidra-decompiled: all 114,136 functions (native/decompiled_all). Copy in workspace hash-verified; exe itself NOT redistributed. |
| PE_THIRDPARTY_DLL | 30 | Stock third-party libraries (CEF, PhysX/APEX, Steamworks, Vorbis/Ogg, NVAftermath, WinPix). PE + strings inventories in captures/pe_summary_v12.tsv / pe_strings_v12/. Not game code; binaries NOT redistributed. |
| TEXT_CONFIG | 2 | Steam/epic config text (controller.vdf, steam_appid.txt 728540). Verbatim in captures/. |
| UE_PAK | 60 | Catalogued (31,690 entries in captures/ue_all_files.txt), extracted locally (extracted_all/rest/bulk), 13,046 packages full-dumped to text (decompiled/). Raw paks/assets are copyrighted and NOT redistributed; regeneration via repak (REPORT.md). |

## Verification results

- Pak catalogue entries: **31690**
- Extracted locally: extracted_all=26169, extracted_rest=776, extracted_bulk=4745, total=31690
- Catalogue entries NOT extracted: **0**
- Extracted files NOT in catalogue: **0**
- Packages (.uexp stems): **13046**; dumps present: **13046**
- Packages missing a dump: **0**
- Dumps without a package: **0**
- Truncation markers in dumps: **0** in 0 files
- Files containing 'value omitted': **0**
- Native functions indexed: **114136**; outputs present: **114136**
- Functions without output: **0**; orphan outputs: **0**
- Disassembly (asm) fallbacks instead of C: **5** -> ['140798f50', '1407e20d0', '140819ff0', '1408ec200', '140942b20']
- .ubulk classification: {'Texture2D': 4734, 'StructProperty': 1, 'OTHER': 1, 'BodySetup': 1, 'BoxComponent': 2, 'LightMapTexture2D': 6}
- .ubulk bytes by class: {'Texture2D': 15134575616, 'StructProperty': 65536, 'OTHER': 43319296, 'BodySetup': 29577216, 'BoxComponent': 142499840, 'LightMapTexture2D': 66846720}
- CEF paks parsed OK: **58/58**, total resources: 256613
- Splash.bmp: BMP 600x200, 24 bpp, file_size_field=360056

Full per-file hashes/sizes: `captures/install_inventory_v12.tsv` (156 rows).
