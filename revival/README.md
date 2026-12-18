# ion-revival — Path A: offline Islands of Nyne (stock UE4.20 client)

**Status: spike complete; launcher and backend stub working (2026-12-18).**
The goal is to keep the original UE4.20 client/assets and rebuild the pieces
around it in Rust — the same model as H1Z1 restoration projects — instead of
rewriting the game client.

Everything here is verified against the user's own Steam install of **Islands of
Nyne 1.9.3 "Twilight"** (app 728540). No game binaries or copyrighted assets are
stored in this repo, and no packaged game files are modified.

## What works right now

| Mode | How | Observed result |
|---|---|---|
| **Stock menu** | launch `IONBranch.exe` (no Steam, no backend) | Main menu loads offline: HOME / CUSTOMIZE / TRAINING tabs, character, PLAY MATCH button. No TCP connections. |
| **Training range** | click **TRAINING** in the menu, or `ion-launcher training` | Enters `ShootingRange` directly and runs locally as `TEST SERVER` (targets at 10m/20m/..., movement + mouse look work). The Blueprint `WBP_MainMenu` calls `IONStatics::OpenShootingRange` for this button. |
| **Island01 (BR map)** | `ion-launcher launch --map island` | Loads `Mlv_Island01` directly (~2.1 GB RAM) with the default Battle Royale game mode. Local `TEST SERVER` HUD, 100% health, player controls work, `Esc` opens the in-game pause menu (Return to Game / Settings / Quit to Menu / Quit to Desktop). |
| **Restore stock** | `ion-launcher restore` | Removes the marked override keys from the per-user `Engine.ini`; no game install files are touched. |

Screenshots:

- [Main menu offline](docs/spike0-main-menu.png)
- [Training range (`TEST SERVER`)](docs/spike0-training-range.png)
- [Island01 loaded via the Rust launcher](docs/spike1-island01.png)
- [Island01 in-game pause menu](docs/spike1-pause-menu.png)

### Not yet solved / not yet verified

- **PLAY MATCH** still requires the dead matchmaking service; the backend stub
  only logs requests so far.
- It is not yet verified whether a full solo BR match loop progresses on
  Island01 (safe-zone timers, loot, transit/start sequence, end-of-match), or
  whether any enemies/bots exist offline. No opponents were present in our
  brief tests.
- Multiplayer/LAN hosting is untested. `DefaultEngine.ini` has
  `GameDefaultMap=...Mlv_MainMenu.Mlv_MainMenu?listen` and
  `ServerDefaultMap=/Game/ION/Maps/Island01/Mlv_Island01`, so listen-server
  support may exist in this binary, but that needs a dedicated test.

## Key runtime findings

1. **The stock client is surprisingly self-sufficient.** With Steam not
   running and no backend reachable, it boots to the main menu. The TRAINING
   button calls `IONStatics::OpenShootingRange` and enters the local
   `ShootingRange` map with a `TEST SERVER` HUD.
2. **Command-line map selection is ignored**, but `GameDefaultMap` in the
   per-user config overrides the startup map:
   `%LOCALAPPDATA%\IONBranch\Saved\Config\WindowsClient\Engine.ini`
   (packaged config comes from the paks; the client creates this `Saved`
   directory on first launch).
3. **The client rewrites `Engine.ini` on startup**, stripping comment lines
   and normalizing keys. The launcher therefore does not depend on markers
   surviving: it removes all managed keys (`GameDefaultMap=`,
   `EditorStartupMap=`, `ServerDefaultMap=`) and any emptied
   `[/Script/EngineSettings.GameMapsSettings]` section before applying a mode
   or restoring.
4. **Dead service hosts found in the exe strings** (`captures/exe_urls.txt`):
   - `https://matchmaking.islandsofnyne.com` (login/matchmaking; HTTPS)
   - `http://master.islandsofnyne.com.s3.amazonaws.com/`
   - `http://skins.islandsofnyne.com.s3.amazonaws.com/steam_icons/`
   - Online subsystem: Steamworks (`SteamDevAppId=728540`), plus stock UE4
     online/session classes.
5. **Decompile leads for backend work:**
   - Native: `native/decompiled_all/14/` has 13 functions mentioning
     `IONMatchmaking`, including `1404f64e0` (logs
     `IONMatchmaking::ConnectPlayerSocket`), `14050a880`
     (`IONMatchmaking::InitializePlayer` + `SteamInternal_ContextInit`),
     `1404b45b0` (contains the skins S3 URL), `141da0300` (contains the master
     S3 URL). `matchmaking.islandsofnyne.com` is present in exe strings but
     has no direct C literal in the current Ghidra output (use a Ghidra string
     xref / inspect adjacent code).
   - Blueprint dumps: `WBP_MainMenu` imports `IONStatics::OpenShootingRange`,
     `LobbyFunctionLibrary::CancelMatchmaking`, and
     `MenuPlayerController::IsDeveloper`; `WBP_MatchMaking` /
     `WBP_ServerSelection` / `WBP_CustomServerSelection` describe the online
     server-selection UI.

## Rust workspace

```text
revival/
  Cargo.toml
  crates/ion-launcher/   offline launcher + per-user config management
  crates/ion-backend/    loopback HTTP stub + request logger for service discovery
  docs/                  selected spike screenshots
```

Build and test:

```powershell
cd revival
cargo test --workspace
cargo build --workspace --release
```

No external crates are required, so the build works offline.

### ion-launcher

```powershell
# Show detected install, exe, and per-user Engine.ini
.\target\release\ion-launcher.exe info

# Launch Island01 with the Battle Royale game mode
.\target\release\ion-launcher.exe play --windowed --res 1280x720

# Launch the ShootingRange map directly
.\target\release\ion-launcher.exe training --windowed --res 1280x720

# Remove the override block and return to stock startup behavior
.\target\release\ion-launcher.exe restore

# See all options
.\target\release\ion-launcher.exe --help
```

Install discovery checks `ION_INSTALL_DIR`, then Steam's default location and
`libraryfolders.vdf` entries. Environment overrides: `ION_INSTALL_DIR`,
`ION_ENGINE_INI`, `STEAM_DIR`.

Config management is a pure function with unit tests for idempotency, switching
between modes, cleaning configs rewritten by the client (markers stripped and
duplicate keys merged), and preserving unrelated keys/sections.

### ion-backend

```powershell
.\target\release\ion-backend.exe --bind 127.0.0.1:7777 --log ..\captures\ion_backend.log
```

Current behavior:

- `GET /health` → `{"ok":true,"service":"ion-backend","version":"0.1.0"}`
- `GET /` → service info
- every request is printed and optionally appended to the log file (method,
  path, headers, body preview)
- unknown paths currently return `404` JSON

This stub is the starting point for redirecting the dead service hosts to
localhost and capturing the real request/response shapes before implementing
them.

## Suggested next steps (in order)

1. **Service discovery:** redirect `matchmaking.islandsofnyne.com`,
   `master.islandsofnyne.com.s3.amazonaws.com`, and
   `skins.islandsofnyne.com.s3.amazonaws.com` to the local backend (hosts file
   and/or client patch) and click PLAY MATCH / open menus with the logger
   running. HTTPS for the matchmaking host will need either a locally trusted
   certificate or a client-side URL/TLS patch.
2. **Implement stub endpoints** in `ion-backend` from the captured traffic
   (auth/steam ticket, matchmaking queue, server assignment, master data,
   skin icon paths).
3. **Probe multiplayer:** test whether `?listen` lets one client host and a
   second connect on LAN, or whether this is a client-only build. That decision
   determines whether a Rust game-server emulator is practical or whether a
   UE4.20 server reconstruction is needed.
4. **Probe the offline BR loop:** verify spawn/transit, safe-zone phases, loot,
   match end, and whether bots/opponents can be spawned via existing test/admin
   hooks (`AdminStartMatch`, `ForceRestartMatch`, `IONGameMode` code).
5. **Only then** port the Python analysis helpers or build additional tooling in
   Rust as needed — the existing decompile tooling already works.

## Legal / safety notes

- The launcher only edits the per-user `Engine.ini` under
  `%LOCALAPPDATA%\IONBranch`; it never modifies the executable, paks, or other
  game install files.
- No game binaries, paks, raw assets, or extracted copyrighted data are stored
  in this repository. Users must own their own copy of the game.
