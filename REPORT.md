# Islands of Nyne Battle Royale (IONBranch) — decompile report

Workspace: `C:\Users\dj340\.deepai-code\scratch\2026-12-12-decompile-c-program-files-x86-901521fd`
Target (read-only, never modified):
`C:\Program Files (x86)\Steam\steamapps\common\Islands of Nyne Battle Royale` (~20 GB, 156 files on disk)

Rights/frame: user's own local Steam installation, analysed locally for
understanding/interoperability. No licence/DRM circumvention was needed or
performed (paks are unencrypted), nothing is redistributed, and the original
install was not patched. Game copyright: Define Human Studios.

## 1. What the target is (proven)

| Item | Evidence |
|---|---|
| Engine | Unreal Engine **4.20** — exe strings `D:\Build\++UE4+Release-4.20+PhysX_Compile\...`, pak format V5 (RelativeChunkOffsets, UE4.20), VS2015 toolset strings |
| Project/module | `IONBranch` (runtime module + `IONLoadingScreen`), source root `E:\NeoION\MainBranch\Source\IONBranch\...` (assert paths in exe) |
| Game/version | Islands of Nyne, `ProjectVersion=1.9.3 "Twilight"`, Define Human Studios (`DefaultGame.ini`) |
| Steam | App **728540** (`steam_appid.txt`, `SteamDevAppId=728540`, VAC enabled) |
| Main binary | `IONBranch/Binaries/Win64/IONBranch.exe` = shipping `IONBranchClient-Win64-Shipping.exe`, 59,051,520 bytes, SHA-256 `8a8e0b3e4d1daf8882222beb87d2cf1996850504ebfe7e556a7287fa58f96fc0`, PE32+/x86-64, 7 sections, linker timestamp 0x6403769E |
| Entry maps | Default map `/Game/ION/Maps/MainMenu/Mlv_MainMenu?listen`; server map `/Game/ION/Maps/Island01/Mlv_Island01`; default GameMode `BP_BattleRoyale_C` (parent native `IONGameMode`); GameInstance `BP_GameInstance_C` (`IONGameInstance`) — `DefaultEngine.ini` |
| Networking | Steam online subsystem, `IpNetDriver`, server tick 120, `MaxPlayers=99`, push-to-talk required; backends seen in exe strings: `https://matchmaking.islandsofnyne.com`, `http://master.islandsofnyne.com.s3.amazonaws.com/`, `http://skins.islandsofnyne.com.s3.amazonaws.com/steam_icons/` |

## 2. Pak layer (proven)

- 60 Unreal `.pak` files (Engine.pak + 59 game paks) under
  `IONBranch/Content/Paks/...` and `Engine/Content/Paks/Engine.pak`.
  The 58 Chromium CEF `.pak` files under `Engine/Binaries/ThirdParty/CEF3` are
  not Unreal paks; v1.2 structurally parses them
  (`captures/cef_pak_contents_v12.txt`: 58/58 OK, 256,613 resources; pak v4:
  9-byte header, (u16 id, u32 offset) entries + sentinel).
- Every game pak: **format V5, index not encrypted, no AES key, no GUID**
  (`repak info`, 60/60). Index/mount strings are plaintext, e.g.
  `../../../IONBranch/Content/ION/UI/`, `../../../Engine/`.
- Full catalogue: `captures/ue_all_files.txt` — **31,690 entries**:
  13,046 `.uexp`, 12,665 `.uasset`, 4,745 `.ubulk`, 381 `.umap`, 219 `.png`,
  42 `.uplugin`, 22 `.ini`, fonts/localisation, 4 `.wem`/2 `.bnk` Wwise audio, etc.
- Per-pak info for all 60: `captures/ue_pak_info.txt`; pak paths: `captures/ue_pak_list.txt`.

## 3. Extracted raw assets

`extracted_all/` — 26,169 files, 5.1 GB, project-shaped tree
(`IONBranch/...`, `Engine/...`) containing every `.uasset/.uexp/.umap/.ini/.uproject/.uplugin`
and localisation files from all 60 paks. Bulk payloads (`.ubulk` texture pixels /
mesh vertices, `.wem` audio, loose PNGs) were deliberately not extracted —
they are bulk data, not code, and are still available in the paks via `repak list`.
Includes the full project config (`IONBranch.uproject` — modules `IONBranch`,
`IONLoadingScreen`; plugins incl. OnlineSubsystemSteam, WebBrowserWidget,
AssetAssistant, SignificanceManager, Wwise) and `Config/Default*.ini`.

## 4. Decompiled assets

### 4a. Full dumps (properties + Blueprint/Kismet bytecode) — 13,046 packages
`decompiled/**/*.txt` (12,720 IONBranch + 326 Engine), produced with a local Rust tool built on the
`unreal_asset` 0.1.16 crate (`tools/uadump/src/main.rs`, custom dumper:
name map, imports, exports with class/super/template/outer resolution,
all export properties incl. CDO defaults, DataTable rows, and `ScriptBytecode`
Kismet expression streams for Struct/Function exports).
A post-pass (`tools/resolve_dump.py`) inlined name-map/import/export references,
so dumps read as e.g. `"GunGameStages"`, `<export115:K2Node_CustomEvent_SkinID>`;
72 skeletal-mesh dumps keep a few truncated LODInfo lines (mesh data, not logic).

Coverage: Audio, ION Character, **Core** (GameInstance, DataSingleton,
PlayerController, cameras, HUDs, events/BeamDrop/Drone, gameplay/BattleRoyale,
PlasmaField), Effects, Env (Architecture/Natural/Props meshes+materials),
Gameplay (GunGame ruleset), Items (ammo boxes, attachments, wearables),
**Weapons (all firearm/grenade/melee BPs + upgrades), UI (all widgets),
BP_MainCharacter/anim BPs, Placeables/ItemSpawns, Skins, Projectiles,
PhysicalMaterials, Wwise plugin BPs**, Developers tests,
**Maps (all 381 umaps: Island01 + sublevels, ShootingRange, MainMenu),
MaterialLibrary, NEEDS_SORT, IONTestBranch marketplace, Engine.pak content**.
Recomputed from the dumps: **263 files contain Blueprint bytecode, 22,349 Kismet expressions**
(e.g. `BP_PlayerController` ubergraph: 305 expressions — skin-reward calls,
`GetAllActorsOfClass` loops over `BP_MainCharacter`, match-result/announcer events;
reliable client RPC `Client_ShowSkin2Win` → `ExecuteUbergraph` entry 15/8522).

### 4b. Header-level dumps — superseded (all 13,046 packages now full-dumped)
`decompiled_header/**/*.txt` (name map, import map, export map with parent
class of every Blueprint, function/property names, CDO serial sizes) produced by
`tools/header_dump.py`, a stdlib-only UE4.20 package parser written for this run.
Validated against full dumps: exact name/import/export counts and export-map
fields matched on `BP_PlayerController` (388/194/180), `BP_GameInstance` (37/20/6),
`BP_GunGameRuleset` (104/135/6). This tier initially covered 5,077 IONBranch +
326 Engine packages; every one was upgraded to a full dump (§4a) — in stages:
gameplay categories first, then Engine, MaterialLibrary, NEEDS_SORT,
IONTestBranch, and Maps. The last two holdouts, **`WBP_MatchReport_Rank`**
(455 exports, 149 bytecode exprs) and **`WBP_MatchReport_Result`** (423/107),
crashed the stock `unreal_asset` parser with a capacity-overflow panic in
`UnknownProperty` (implausible length from a movie-scene curve struct).
Vendoring the crate (`tools/vendor/unreal_asset`) and clamping that length
to a sane range turns the panic into a graceful dump: both files now have
full dumps (one `FrameNumber` curve subtree is recorded as raw
UnknownProperty entries instead of decoded channel data).
The main level `Mlv_Island01.umap` (214 MB .uexp, 51,099 exports, 20,072 names)
initially appeared hung: FName Debug prints the whole name map per property
(quadratic). Fixed properly in the vendored crate (FName Debug prints
indices only), after which the level dumps **with all property values** in
~11 s (490 MB txt after un-truncation + resolving; 23,713 placed components with RelativeLocation values).
A per-file-timeout runner (`tools/uadump_timeout.py`) was used for the Maps
batch before that fix (364 umaps OK at 30 s, then 45/90/240 s retries).
Final count: **13,046/13,046 packages full-dumped, 0 omitted values**
(verified by inventory script; grep for 'value omitted' = 0 files).

> History: the full run was interrupted when `uadump.exe` was deleted following
> an instruction relayed from another thread. The user then instructed, in this
> thread, to ignore everything else and continue with Islands of Nyne only.
> The tool was rebuilt (panic guard, timeout runner, vendored-crate patches)
> and the run completed for every package.

Worked example: `Weapons/AK47/BP_AK47` — parent `IONFirearm`
(`captures/bp_hierarchy_weapons.txt`: 52 weapon BP parents),
components `FireAudioComponent` (Wwise AkComponent), `FirstPersonMesh` /
`3P Extra Mesh` / `Mesh`, functions `BPEvent_ApplyWeaponSkinMaterial`,
`BPEvent_OnPickedUp`, `ExecuteUbergraph_BP_AK47` (near-empty stub — behaviour is
native `IONFirearm`). CDO values include `FireMode=EFireMode::Auto`,
`ProjectileClass=BP_MK18_Bullet_C` (shared bullet), `BaseAttributes`
(SpreadHip 4.0, AimTime 0.22, …), recoil `CurveVector`s + `CrouchedMultiplier 0.7`,
`MovementSpeedPenalty 0.07`, `BaseScrapValue 60`.
GunGame example (full tier): `BP_GunGameRuleset_C` CDO `GunGameStages[]` =
`{WeaponClass, AttachmentClasses[], NumKills}` progression over 11 weapons
(AK47 → CX4Storm → DesertEagle → … → Sako85) with attachments per stage.

### 4c. Blueprint → native parent map (Core/Items, full tier)
`captures/bp_hierarchy_core_items.txt` (68 entries), e.g.
`BP_BattleRoyale_C → IONGameMode`, `BP_PlayerController_C → BRPlayerController`,
`BP_PlasmaField → PlasmaField`, `BP_GameInstance_C → IONGameInstance`,
`BP_IONDataSingleton_C → IONDataSingleton`, armor `BP_Armor* → IONArmor`,
sights `BP_ACOG/BP_Holo → IONSight`. Function inventories:
`captures/bp_functions_core_items.txt`. No DataTable exports exist in the
full-dumped set (`captures/datatables.txt` is empty) — tuning data lives in
BP CDOs + native defaults/config.

## 5. Native binary (`IONBranch.exe`) — Ghidra decompilation (all functions)

Headless Ghidra 12.2 analysis of a copy of the exe (`native/IONBranch.exe`,
SHA-256 verified identical to the Steam original; project in
`%TEMP%\ionbranch_ghidra` because Ghidra rejects project paths with
dot-prefixed components). Auto-analysis OOM'd twice (16 GB heap); fixed by
disabling three analyzers in a pre-script (`tools/ghidra_scripts/`):
`Create Address Tables` (the actual OOM stack), `Decompiler Switch Analysis`,
and `Stack`. Results in `native/decompiled/` (ION subset, 37 MB) and
`native/decompiled_all/` (complete set, 216 MB, sharded by address prefix):
- `_functions_all.tsv` — **all 114,136 functions** (address, name, size, signature)
- **Every one of the 114,136 functions has an output file** in
  `decompiled_all/`: 114,131 Ghidra C decompilations (12-thread parallel run
  `AllDecompileScript`, 60 s/function; the 7 timeouts retried at 600 s via
  `RetryScript`, 2 more succeeded) and 5 disassembly-listing fallbacks for
  mega-functions (87–299 KB) that exceed the decompiler's limits. Re-retried
  in the v1.2 follow-up at 3600 s/function: `140798f50` still timed out
  (3600.4 s, `captures/ghidra_mega_v12.log`); `140819ff0`/`1408ec200` fail on
  the decompiler response buffer regardless of timeout; fallbacks retained:
  `140798f50`, `1407e20d0`, `140819ff0`, `140942b20`, `1408ec200`.
- ION-focused subset (also in `native/decompiled/`): 5,775 functions
  referencing ION strings (2,325 seeds) ±1 caller/callee level — i.e. the
  `IONBranch` + `IONLoadingScreen` module code and its helpers. The 63
  'failures' in those manifests are external imports (size 0).
- Sample: class registration stubs such as
  `FUN_1408e0340(..., L"AIONCharacter", L"/Script/IONBranch", ...)`.
So the binary is now covered completely at output level: the ~110k stock
UE4.20 engine / PhysX / CRT / Steamworks functions are decompiled alongside
the ION code. Big level/async analyzers were disabled, so decompiled
signatures are unprototyped (`undefined FUN_x(void)`); bodies, strings and
call graphs are intact.
**Second first-party binary (v1.2):** `Engine/Binaries/Win64/UnrealCEFSubProcess.exe`
(3,693,568 bytes, SHA-256 `0499c407…c46f49`, hash-verified workspace copy)
imported into a fresh Ghidra project (`%TEMP%\cef_ghidra`) and decompiled
with the same `AllDecompileScript` (8 threads, 120 s/function):
**10,590/10,590 functions OK, 0 failures** (`native/decompiled_cef/` +
`_manifest_all.tsv`; log `captures/ghidra_cef_v12.log`).
Static inventory in `captures/`:
- `exe_strings_all.txt` — 101,071 unique strings (ASCII + UTF-16)
- `exe_native_classes.txt` — **149 `ION*` native classes** (`AIONCharacter`,
  `AIONGameMode`, `AIONPlasmaProjector`, `UIONInventoryComponent`,
  `UIONSteamInventory`, …), matching the class-redirect table in `DefaultEngine.ini`
  (e.g. `MainCharacter→IONCharacter`, `Weapon→IONWeapon`, `Firearm→IONFirearm`)
- `exe_native_methods.txt` — 74 `Class::Method` log/assert strings
  (e.g. `AIONCharacter::ServerPickUp_Implementation`, dropsuit/armor-skin checks)
- `exe_game_source_paths.txt` — surviving source paths (`IONGameInstance.cpp`,
  `IONGameViewportClient.cpp`, `IONLoadingScreen.cpp`, Wwise plugin)
- `exe_urls.txt`, `exe_build_strings.txt` (UE4.20 build provenance)

## 6. Gameplay/config findings (from configs + dumps)

- Battle-royale flow: MainMenu map → matchmaking (Steam) → Island01 server map;
  `BP_BattleRoyale` GameMode, `PlasmaField` shrinking zone
  (`InitialWaitTime=12s`, `ConvergenceEaseExponent=2.5`, final-convergence damage 6,
  per-stage DamageInterval 1s — `DefaultGame.ini [/Script/IONBranch.PlasmaField]`),
  BeamDrop/skin-drop events, drones, announcer/arena audio components.
- `MaxPlayers=99`, `DamageFactor=1.0`, FOV 90, push-to-talk, VOIP config present.
- Inputs (`DefaultInput.ini`): Fire/Aim/Reload(gun)/R, Interact/F, Map/Q,
  Inventory/Tab, Grenade/G, Health/H, Knife/V, prone/crouch/sprint, voice
  T (proximity) / Y (squad), plus extensive observer-mode binds.
- Collision/physics: custom channels (Projectile, Item, Explosion, Vehicle,
  Camera) and 20 physical surfaces (Concrete…Drone, Shield) in `DefaultEngine.ini`.

## 7. Coverage — what "100%" means here, and the documented exceptions

Verified complete:
- **Assets: 13,046/13,046 UE packages full-dumped** (properties incl. CDO
  values + Kismet bytecode; 0 omitted values), and **every one of the 31,690
  pak catalogue entries extracted** to disk: `extracted_all/` (26,169:
  uasset/uexp/umap/config) + `extracted_rest/` (776: wem/bnk/png/res/fonts/
  misc) + `extracted_bulk/` (4,745 `.ubulk`, 15 GB).
- **Native binary: all 114,136 functions have output** — 114,131 Ghidra C
  decompilations + 5 disassembly fallbacks (§5) — including the 5,775
  ION-related subset.
- **Un-truncated dumps**: the dumper's per-property cap was raised to
  effectively unlimited and the 4,633 affected files re-dumped —
  45,533 truncation markers → **0** (decompiled/ is now 1.7 GB), and
  RawExport payloads (1,334 exports in 67 files) now include their full
  bytes as hex.
Whole-install audit (v1.2, `tools/install_audit.py`): every one of the
**156 files** in the Steam install (21,174,750,550 bytes) is inventoried with
size + SHA-256 in `captures/install_inventory_v12.tsv` and categorised in
`captures/install_audit_v12.md` — 60 UE paks (31,690 entries; extracted set
matches the catalogue exactly, 0 missing / 0 extra), 58 CEF paks (parsed,
256,613 resources), 2 first-party exes (both fully Ghidra-decompiled, §5),
30 stock third-party DLLs (PE + strings inventories:
`captures/pe_summary_v12.tsv`, `captures/pe_strings_v12/`), 3 Chromium data
blobs, 2 text configs (verbatim in `captures/controller_vdf_v12.txt`;
`steam_appid.txt`=728540), 1 loose BMP (600×200 splash, header only).
Re-verified: 13,046/13,046 dumps, 0 truncation markers, 0 omitted values,
114,136/114,136 native outputs.
Documented exceptions (all verified present in some form):
- (a) Movie-scene section exports in **67 UMG widget files (1,320 exports)**
  — including `WBP_MatchReport_Rank/Result` — are preserved as lossless hex
  RawExports rather than decoded curve structs (UE4.20 float-channel framing
  desyncs the parser even after the FrameNumber/binary-channel patches; all
  other exports/properties/bytecode in those files decode normally).
- (b) Five mega-functions (87–299 KB): disassembly listings instead of C
  (decompiler response-buffer/timeout limits, retried at 600 s).
- (c) `.ubulk` payloads are extracted raw and classified by parent-package
  class (`captures/ubulk_classification_v12.tsv`: 4,734 Texture2D (15.1 GB) +
  6 LightMapTexture2D + a handful of physics/other); they are not transcoded
  to PNG/GLTF — the describing headers/models are in the decompiled dumps.
  Raw audio `.wem/.bnk` are extracted as-is.
- (d) Stock third-party DLLs (CEF/PhysX/Steamworks/Vorbis/…) are inventoried
  (hashes, PE headers, strings), not decompiled — they are unmodified vendor
  libraries, not game code. The two first-party binaries are fully covered.
To rerun anything (resume/skip logic skips existing dumps; timeout runner for big umaps):

```bash
cargo build --release --offline --manifest-path tools/uadump/Cargo.toml
tools/uadump/target/release/uadump.exe extracted_all/IONBranch decompiled/IONBranch
python tools/resolve_dump.py decompiled/IONBranch   # per-subdirectory; script takes one root
```

Native re-runs: Ghidra headless with `DisableAnalyzersScript.java` pre-script
and `SkipAnalysisScript.java` + `IonDecompileScript.java` post-scripts
(`tools/ghidra_scripts/`); project lives in `%TEMP%\ionbranch_ghidra`.

## 8. Proven / likely / unknown

- **Proven** (tool output on disk): engine/version/appid, pak format+inventory,
  config values, BP hierarchy/functions/CDO values in full tier, bytecode
  expression streams, native class/method names from reflection strings.
- **Likely**: bytecode semantics follow standard UE4 Kismet VM
  (expressions were parsed, not executed). Native C decompilation is
  Ghidra's interpretation (unprototyped signatures, FUN_ names) — bodies and
  call/string references are verified against the binary, semantics are
  inferred. Every function in the binary now has a decompile output file
  (§5), so no ION function can be missed by selection criteria any more.
- **Unknown**: server/matchmaking backend behaviour (only client URLs/config
  observed); `.ubulk` pixel/vertex semantics beyond the decompiled headers.

## 9. Deliverable map (this workspace)

```
REPORT.md                  this file
notes.md                   lab notebook (commands, hashes, decisions)
captures/                  pak catalogues (ue_all_files.txt, ue_pak_info.txt),
                           exe string/class inventories, BP hierarchy/functions,
                           uadump + header_dump logs (ok/fail counts)
extracted_all/             raw extracted uasset/uexp/umap/ini/uproject (5.1 GB)
extracted_rest/            raw wem/bnk/png/res/fonts/misc payloads (776 files)
extracted_bulk/            raw .ubulk payloads (4,745 files, 15 GB)
decompiled/IONBranch/      FULL dumps: 12,720 packages (properties + bytecode)
decompiled/Engine/         FULL dumps: 326 packages
decompiled_header/         header dumps: 5,077 IONBranch + 326 Engine packages
                           (superseded by decompiled/)
native/IONBranch.exe       copy of the game exe used for Ghidra (hash-verified)
native/decompiled/         Ghidra subsets: 5,775 ION functions + _functions_all.tsv
                           (114,136 functions indexed) + manifests
native/decompiled_all/     Ghidra C for ALL 114,136 functions (sharded) + manifest
native/decompiled_cef/     Ghidra C for UnrealCEFSubProcess.exe: 10,590 functions
captures/install_*_v12.*   whole-install audit: 156-file hash inventory + report
captures/cef_pak_contents_v12.txt  CEF pak tables: 58 paks, 256,613 resources
captures/pe_summary_v12.tsv, pe_strings_v12/   31 PE inventories + strings
captures/ubulk_classification_v12.tsv          .ubulk class census (4,745)
tools/uadump/              Rust full-dump tool (source + rebuilt exe)
tools/vendor/unreal_asset/ vendored parser (FName-Debug, length-clamp,
                           FrameNumber reader, float-channel gate patches)
tools/ghidra_scripts/      DisableAnalyzers / SkipAnalysis / IonDecompile /
                           AllDecompile / Retry / OneFunc
tools/header_dump.py       stdlib UE4.20 header parser (validated)
tools/resolve_dump.py      inlines name/import/export refs in dumps
tools/uadump_timeout.py    per-file-timeout runner for uadump (Maps batch)
tools/probe_header.py, exe_analysis.py, exe_classes.py, summaries.py
tools/install_audit.py     v1.2: 156-file inventory/audit + CEF pak parser
tools/pe_strings.py        v1.2: PE header + strings inventories
tools/build_release_v12.py v1.2: release-zip builder (mirrors v1.1 layout)
```
