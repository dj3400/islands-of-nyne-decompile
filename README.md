# Islands of Nyne — Decompile

Full static decompilation of **Islands of Nyne: Battle Royale** v1.9.3 "Twilight"
(Define Human Studios), a UE 4.20 (pak V5) Steam title (app 728540), analysed
locally from a user's own installation. See [`REPORT.md`](REPORT.md) for the
complete report and `notes.md` for the lab notebook.

## Coverage (verified)

| Layer | Result |
|---|---|
| UE packages | **13,046 / 13,046** full text dumps — names, imports, exports, all properties incl. CDO defaults, and Kismet/Blueprint bytecode (263 files, 22,349 expressions) |
| Pak contents | **31,690 / 31,690 entries** catalogued and extracted locally (raw payloads are *not* in this repo — see below) |
| Native exe | **All 114,136 functions** have Ghidra output — 114,131 decompiled to C + 5 disassembly fallbacks for mega-functions; the 5,775 ION-related subset (string-referencing ± callers/callees) is also packaged separately in v1.0 |

Documented exceptions (see REPORT.md §7): five mega-functions (87–299 KB) are
included as disassembly listings instead of C (decompiler limits); movie-scene
channel data in two UMG widgets' section exports is preserved as hex rather
than decoded curve structs; `.ubulk` texture/vertex payloads are extracted raw
but not transcoded to PNG/GLTF. Property values are un-truncated (0 truncation
markers in the dumps).

## Release asset

Release `v1.1` carries two assets with the bulk output that does not belong
in git (v1.0 remains available with the first ION-only native set):

- **`IslandsOfNyne-Decompile-v1.1.zip`** — `decompiled/` (all 13,046 package
  dumps, un-truncated, 1.7 GB of text) + `captures/` + reports
- **`IslandsOfNyne-Native-v1.1.zip`** — `native-decompiled-all/` (all 114,136
  functions: Ghidra C + 5 disassembly fallbacks + manifests) +
  `native-decompiled/` (the 5,775-function ION subset + full function index)

## Repo contents

- `REPORT.md` / `notes.md` — report and lab notebook
- `captures/` — pak catalogues (all 60 paks), exe string/class inventories,
  BP hierarchy/function lists, run logs
- `tools/` — the tooling used: Rust UE4 package dumper (`uadump`, on a vendored
  `unreal_asset` with two local patches), stdlib header parser, dump resolver,
  per-file-timeout runner, Ghidra headless scripts (analyzer-disabling
  pre-scripts + ION selection/decompile post-scripts)

Raw extracted game assets (`extracted_all/`, `extracted_rest/`, `extracted_bulk/`
— 21 GB, still in the original paks) and the game executable itself are
**intentionally not included**: they remain copyrighted by Define Human Studios
and can be regenerated from a Steam install with `repak` using the catalogues in
`captures/` (instructions in REPORT.md §2–3, §7).

## Highlights

- Default mode `BP_BattleRoyale → IONGameMode`, Island01 server map, MainMenu
  entry map, PlasmaField zone tuning, 99-player Steam sessions.
- GunGame progression table (`BP_GunGameRuleset` CDO), per-weapon CDO stats
  (e.g. AK47: `FireMode=Auto`, SpreadHip 4.0, AimTime 0.22, recoil curves),
  149 native `ION*` classes from exe reflection strings.
- Main level `Mlv_Island01.umap`: 51,099 exports dumped with all placed-actor
  component properties.
