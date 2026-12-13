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
