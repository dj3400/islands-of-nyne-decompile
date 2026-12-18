# Lab notebook — Islands of Nyne (IONBranch) decompile

TARGET: `C:\Program Files (x86)\Steam\steamapps\common\Islands of Nyne Battle Royale` (Steam app 728540)
RIGHTS: user's own local install; local analysis only; original untouched.
GOAL: decompile/explain. DELIVER: REPORT.md + extracted assets + text dumps.
ACCEPT: pak catalogue complete; dumps parse/validate against each other.

## Key commands / evidence
- `repak info/list` (existing build at `~/tigerwork/repak/target/release/repak.exe`):
  60 UE paks, all V5, unencrypted index. 61 CEF paks fail as non-UE (excluded).
  `captures/ue_all_files.txt` = 31,690 entries; `captures/ue_pak_info.txt`.
- Exe fingerprint (`scripts/fingerprint.py`): 59,051,520 B, SHA256
  8a8e0b3e4d1daf8882222beb87d2cf1996850504ebfe7e556a7287fa58f96fc0, PE32+ x86-64.
  Build strings prove UE4.20 (`++UE4+Release-4.20`), source root `E:\NeoION\MainBranch`.
- Filtered extraction (uasset/uexp/umap/ini/uproject/uplugin/locres only, no .ubulk/.wem):
  `extracted_all/` 26,169 files / 5.1 GB from all 60 paks.
- Project config read from `extracted_all/IONBranch/Config/*.ini` + `IONBranch.uproject`:
  v1.9.3 "Twilight", Define Human Studios, maps/GameMode/GameInstance classes,
  PlasmaField settings, inputs, class redirects (MainCharacter→IONCharacter etc.).

## Tools built here
- `tools/uadump` (Rust, `unreal_asset` 0.1.16, offline cargo cache): full package
  dumper (name map/imports/exports/properties/DataTables/Kismet bytecode).
  Ran 7,643 packages OK, 0 fail before being interrupted; resume-skip added.
- `tools/header_dump.py` (stdlib): UE4.20 package header parser (unversioned,
  objver assumed 515; thresholds 459/384/509 header, 504 name hashes (u32),
  508 template idx, 511 i64 serials, 365/485/507 export trailer).
  Validated exact counts vs uadump on BP_PlayerController/BP_GameInstance/BP_GunGameRuleset.
  Dumped remaining 5,077 IONBranch + 326 Engine, 0 fail, 43 s.
- `tools/resolve_dump.py`: inlines `Backed{index}`→names and `PackageIndex`→import/export
  in dumps (7,197 files rewritten; 72 mesh dumps keep truncated LOD lines).
- `tools/exe_analysis.py` + `exe_classes.py`: strings inventory of IONBranch.exe
  (101,071 unique; 149 ION* classes; 74 Class::Method; URLs incl. matchmaking/S3).

## Incident (pause note) — superseded
Mid-run, a peer agent relayed a direct user instruction from the XDefiant thread:
delete `uadump.exe` ("keeps opening") — peer killed PID 19476 and deleted
`tools/uadump/target/release/uadump.exe/.pdb` (source untouched). Relaunching
uadump here was paused pending re-confirmation in this thread; the remaining
5,077 packages therefore initially had header-level dumps only.
The user then instructed in this thread to ignore everything else (incl. the
stray `C:\Users\dj340\MeldStudio` path) and continue with Islands of Nyne only.
uadump was rebuilt with a per-package panic guard (`catch_unwind` in main loop;
2 parser-panic files skipped: WBP_MatchReport_Rank/Result) and rerun on the
Weapons/UI/Character/Placeables/Skins/Projectiles staging set (+2,145 full
dumps, logs captures/uadump_stage2*.log, uadump_stage3.log), then merged into
decompiled/ and resolved. Totals: 9,788 full dumps, 233 files / 17,092 Kismet
expressions. Remaining header-only initially: maps/art (2,932).

## Header tier completed (user: "decompile header then")
Batch uadump: Engine 326 OK, MaterialLibrary 445 OK, NEEDS_SORT 275 OK,
IONTestBranch 1,308 OK (fast). Maps batch hung 100% CPU on
`Mlv_Island01.umap` (parse loop); a peer killed it (user beeping complaint) —
relaunched only via `tools/uadump_timeout.py` (per-file child-process timeout,
hardlink staging): 518 map .uassets OK (20 s timeout, 0 timeouts), then umaps:
364 OK @30 s + 15 timeouts; retries @45 s (+5), @90 s (+8), @240 s (+1:
Slv_Rome_City_LowerDistrict_Deco_01) — slow levels are legitimately
35-97 s (quadratic FName Debug). Root cause for Mlv_Island01 (51,099 exports,
20,072 names): fixed in uadump with names-only mode for >2,000-name packages
(property values omitted there) -> dumps in 2.9 s, 29 MB txt, 222,344 values
omitted. Finally Content/Meshes 5 OK; WBP_MatchReport_Rank/Result still
panic in parser (capacity overflow, caught) — the only 2 of 13,046 packages
without a full dump (header dumps remain). Totals recomputed from dumps:
13,044 full txt, 261 files with bytecode, 22,093 Kismet expressions.

## Final sweep to 100% (goal loop)
- Vendored unreal_asset (`tools/vendor/unreal_asset`): (1) FName Debug prints
  indices only -> kills quadratic dump cost on Mlv_Island01 (now 10.6 s, full
  values, 352 MB txt, 23,713 RelativeLocation values, 0 omitted); (2) clamp
  UnknownProperty length (was capacity-overflow panic) -> WBP_MatchReport_Rank
  (455 exp/149 expr) + Result (423/107) dump OK (one FrameNumber curve subtree
  recorded raw). Assets: 13,046/13,046 full dumps, 263 files / 22,349 exprs.
- extracted_rest/ (776 files: wem/bnk/png/res/fonts/...) + extracted_bulk/
  (4,745 .ubulk, 15 GB) -> 26,169+776+4,745 = 31,690 = full pak catalogue.
- Native: Ghidra 12.2 headless (tools in sibling scratch dir) on a hash-verified
  copy of IONBranch.exe. Project must NOT live under a dot-path: used
  %TEMP%\ionbranch_ghidra. Auto-analysis OOM'd at 2 GB and 16 GB heap:
  root cause AddressTableAnalyzer ("Create Address Tables") + Decompiler
  Switch; disabled via pre-script (correct option names: "Create Address
  Tables", "Decompiler Switch Analysis", "Stack") at 16 GB heap -> analysis saved.
  Post-scripts: IonDecompileScript selects functions referencing 2,325 ION
  seed strings (1,427), +callers (1,138) +callees (expandboth total 5,838):
  5,775 .c files (5,774 Ghidra C + FUN_1408ec200 87 KB as 13,622-line asm
  fallback; 63 fails are EXTERNAL imports size 0). _functions_all.tsv indexes
  all 114,136 functions. SkipAnalysisScript (enableHeadlessAnalysis(false))
  avoids 15-min re-analysis on -process reruns. FName/property dumps and
  Ghidra logs in captures/ghidra_*.log.

## Follow-up: literal 100% (un-truncated + all native functions)
- uadump trunc caps (6000/8000) raised to 1e9; deleted the 4,633 txts with
  '[truncated' markers (captures/truncated_files_before.txt; 45,533 markers,
  1,675 MB truncated) and batch re-dumped (SKIP logic): 0 markers remain,
  decompiled/ 838 MB -> 1.7 GB. RawExport branch now emits full hex payload
  (67 files / 1,334 exports re-dumped; captures/rawexport_files_before.txt).
- Curve subtree root causes found in vendored crate: FrameNumber had no
  reader arm despite being in CUSTOM_SERIALIZATION (added IntProperty arm;
  UE4.20 FFrameNumber = int32), and the MovieSceneFloatChannel version gate
  forced tagged reading for UE4.20 binary channel data (gate removed).
  Remaining: section exports still fall back to RawExport (extrapolation
  framing desync, byte 246) — bytes now preserved as hex in dumps.
  Remaining unknowns are benign EaseIn/EaseOut InterfaceProperty (4-byte).
- Native all-functions: AllDecompileScript.java (12 threads, ThreadLocal
  DecompInterface, 60 s timeout) -> 114,129 OK / 7 timeout fails in ~12 min;
  RetryScript.java at 600 s -> 2 more C (1404b45b0 90 s, 14101a650 51 s) and
  5 asm fallbacks (140798f50 299 KB, 1407e20d0 229 KB, 140819ff0 137 KB,
  140942b20 135 KB, 1408ec200 87 KB). decompiled_all/: 114,136 .c files
  (216 MB), one per function in _functions_all.tsv. RetryScript arg bug:
  headless splits comma args — script now takes addresses as all-but-last-2 args.

## v1.2 follow-up (2026-12-18): whole-install audit + closable items to literal 100%

Goal: pull EVERY file from the install into the decompile workspace and
publish. `tools/install_audit.py` hashed all **156 install files**
(21,174,750,550 B; `captures/install_audit_v12.tsv` + `install_audit_v12.md`):
60 UE_PAK, 58 CEF_PAK, 30 PE_THIRDPARTY_DLL, 1 PE_GAME_EXE, 1 PE_FIRSTPARTY_EXE
(UnrealCEFSubProcess.exe), 3 DATA_BLOB, 2 TEXT_CONFIG, 1 IMAGE_LOOSE (Splash.bmp
600x200). Re-verified set equality: catalogue 31,690 == extracted 31,690
(0/0), dumps 13,046/13,046, 0 truncation markers, 0 'value omitted', native
114,136/114,136 outputs, exactly 5 DISASSEMBLY_FALLBACK (`audit_asm_grep_v12.txt`).
Audit bugs found+fixed: O(n^2) `a not in set(...)` rebuild per FAIL row
(500 s CPU -> precomputed set); whole-dump keyword ubulk classifier labelled
everything Texture2D -> now primary-export `[1] ... class=` regex
(4,734 Texture2D 15,134,575,616 B + 6 LightMapTexture2D + 5 misc).
CEF pak format cracked empirically (v1 assume 10 B header failed 58/58):
9-byte header (u32 ver=4, u32 count, u8 enc), entries (u16 id, u32 offset)
x (count+1) with sentinel (0, file_size), monotonic offsets, alias gap 0.
Result 58/58 OK, 256,613 resources -> `captures/cef_pak_contents_v12.txt`.
Second exe fully decompiled: UnrealCEFSubProcess.exe — import from install
path failed (cmd quote-split on space in 'Program Files (x86)') -> imported
hash-verified workspace copy `native/UnrealCEFSubProcess.exe`
(SHA-256 0499c407...c46f49 == install). Ghidra project `%TEMP%\cef_ghidra`
(parent dir must pre-exist). AllDecompileScript 8 threads 120 s/fn:
**10,590/10,590 OK, 0 FAIL** (`native/decompiled_cef/`, `captures/ghidra_cef_v12.log`).
Mega-function retry at 3600 s/fn (`native/decompiled_mega_retry/`,
`captures/ghidra_mega_v12.log`): 140798f50 re-tried, still timeout at
3600.4 s -> asm fallback rewritten. Remaining 4 stopped by decision:
140819ff0/1408ec200 fail on Ghidra response buffer (v1.1 log: 586 s/267 s),
timeout-independent; 1407e20d0 in-flight killed with job. Asm fallbacks kept.
Movie-scene curve subtree re-probed (timeboxed): outer tag Scale
StructProperty MovieSceneFloatChannel size 1528; bytes 32-47 zero (GUID?);
byte48=0x00, byte49=0xf6=246 invalid RichCurveExtrapolation -> binary reader
hypothesis dead; tagged-inner walks at 48/49 desync at 2nd tag. Scope count:
67 files / 1,320 RawExport exports (REPORT §7a corrected from 'two widgets').
PE/strings: `tools/pe_strings.py` -> `captures/pe_summary_v12.tsv` +
`pe_strings_v12/` (31 binaries, 7.0 MB; all except IONBranch.exe which has
`exe_strings_all.txt`). `controller.vdf` copied verbatim (1,528 B).
Policy unchanged: raw paks/assets/exes/DLLs/.ubulk payloads stay local
(gitignored); GitHub gets dumps, C, inventories, hashes, tools, reports.
Published as release **v1.2** (`tools/build_release_v12.py`).

## v0.1 revival spike (2026-12-18): offline client runs

Started Path A (keep stock UE4.20 client + Rust around it). Ran the installed
client directly (`IONBranch\Binaries\Win64\IONBranch.exe`, no Steam process,
no backend, no network connections):
- Boots to the 1.9.3 "Twilight" main menu offline. Clicking TRAINING (WBP_MainMenu
  calls `IONStatics::OpenShootingRange`) enters ShootingRange locally with a
  `TEST SERVER - 0ms - ... ticks/s - 0 moves/s` HUD; targets and player input
  work. PLAY MATCH needs the dead matchmaking backend.
- Passing a map path on the command line is ignored, but overriding
  `GameDefaultMap` in `%LOCALAPPDATA%\IONBranch\Saved\Config\WindowsClient\
  Engine.ini` loads `Mlv_Island01` directly (~2.1 GB RAM), default Battle
  Royale game mode, local TEST SERVER HUD, controls work, Esc opens pause menu.
  Full BR match loop / bots / LAN not yet verified.
- The client rewrites `Engine.ini` on startup (strips comments, normalizes
  keys; a duplicated section after switching modes produced merged keys), so
  the launcher removes managed keys (`GameDefaultMap`, `EditorStartupMap`,
  `ServerDefaultMap`) and empty GameMapsSettings sections rather than relying
  on comment markers.
- Added `revival/` Rust workspace (std-only, offline build, 11 tests):
  - `ion-launcher`: install discovery (ION_INSTALL_DIR / Steam
    libraryfolders.vdf), reversible `Engine.ini` override for island / training
    / menu, `restore`, `info`, dry-run, windowed/res passthrough. Verified
    Island01 and Training direct launches against the real install and clean
    restore.
  - `ion-backend`: loopback HTTP stub with `/health`, `/`, request logging and
    404 fallback, ready for redirecting dead hosts. Service hosts from strings:
    `https://matchmaking.islandsofnyne.com`,
    `http://master.islandsofnyne.com.s3.amazonaws.com/`,
    `http://skins.islandsofnyne.com.s3.amazonaws.com/steam_icons/`.
  - Docs/screenshots in `revival/docs/` and `revival/README.md`.
- Native leads for next step: 13 IONMatchmaking functions in
  `native/decompiled_all/14/` (e.g. `1404f64e0` IONMatchmaking::
  ConnectPlayerSocket, `14050a880` InitializePlayer, `1404b45b0` skins URL,
  `141da0300` master URL). `matchmaking.islandsofnyne.com` has no direct C
  literal in current Ghidra output (needs string xref).
