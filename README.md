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
| Native exe | **5,775 ION-related functions** decompiled to C with Ghidra (selection: functions referencing ION strings, ±1 caller/callee level); all 114,136 functions indexed |

Documented exceptions (see REPORT.md §7): one 87 KB native function is included
as disassembly instead of C; one movie-scene curve subtree in two UMG widgets is
recorded as raw bytes; `.ubulk` texture/vertex payloads are extracted raw but not
transcoded to PNG/GLTF; stock UE4.20 engine functions are indexed but not
decompiled.

## Release asset

The release (`v1.0`) carries **`IslandsOfNyne-Decompile-v1.0.zip`** containing
the bulk output that does not belong in git:

- `decompiled/` — the 13,046 package dumps (838 MB of text)
- `native-decompiled/` — 5,775 Ghidra C files + function index + manifests
- `REPORT.md`, `notes.md`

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
