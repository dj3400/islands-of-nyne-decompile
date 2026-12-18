//! Offline launcher support for the stock Islands of Nyne (UE4.20) client.
//!
//! What we learned from running the unmodified Steam install:
//! * The client boots to the main menu without Steam or a backend.
//! * The TRAINING button calls `IONStatics::OpenShootingRange` and enters the
//!   ShootingRange map locally (it prints "TEST SERVER" in the HUD).
//! * Passing a map path on the command line is ignored by the game's startup
//!   flow, but overriding `GameDefaultMap` in the per-user
//!   `Engine.ini` loads Island01 directly, running the Battle Royale game mode
//!   as a local test server.
//!
//! This crate implements install discovery plus a safe, reversible marker block
//! in the per-user `Engine.ini` so the launcher can choose Island01, Training,
//! or the stock main menu without touching any packaged game files.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const GAME_DIR_NAME: &str = "Islands of Nyne Battle Royale";
pub const EXE_REL_PATH: &str = "IONBranch/Binaries/Win64/IONBranch.exe";
pub const PAK_REL_PATH: &str = "IONBranch/Content/Paks/Content.pak";

pub const OVERRIDE_BEGIN: &str = "; >>> ion-revival override begin >>>";
pub const OVERRIDE_END: &str = "; <<< ion-revival override end <<<";

pub const MAP_ISLAND: &str = "/Game/ION/Maps/Island01/Mlv_Island01.Mlv_Island01";
pub const MAP_TRAINING: &str = "/Game/ION/Maps/ShootingRange/Mlv_ShootingRange02.Mlv_ShootingRange02";
pub const MAP_MENU: &str = "/Game/ION/Maps/MainMenu/Mlv_MainMenu.Mlv_MainMenu";

/// Which startup map the launcher should force.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapMode {
    /// Island01 with the Battle Royale game mode (the default game mode).
    Island,
    /// ShootingRange with the ShootingRange game mode.
    Training,
    /// Stock behavior: remove our override and let the game boot to its menu.
    Menu,
}

impl MapMode {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "island" | "island01" | "br" => Some(Self::Island),
            "training" | "shootingrange" | "shooting-range" | "range" => Some(Self::Training),
            "menu" | "mainmenu" | "main-menu" | "stock" => Some(Self::Menu),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Island => "island",
            Self::Training => "training",
            Self::Menu => "menu",
        }
    }

    /// The map that should be written into `GameDefaultMap`, or `None` for the
    /// stock menu (which is achieved by removing the override).
    pub fn map_path(self) -> Option<&'static str> {
        match self {
            Self::Island => Some(MAP_ISLAND),
            Self::Training => Some(MAP_TRAINING),
            Self::Menu => None,
        }
    }

    /// Marker block to append to the per-user `Engine.ini`.
    pub fn override_block(self) -> Option<String> {
        let map = self.map_path()?;
        Some(format!(
            "{begin}\n[/Script/EngineSettings.GameMapsSettings]\nGameDefaultMap={map}\nEditorStartupMap={map}\nServerDefaultMap={map}\n{end}",
            begin = OVERRIDE_BEGIN,
            end = OVERRIDE_END,
            map = map
        ))
    }
}

/// Result of preparing and (unless dry-run) launching the client.
#[derive(Debug, Clone)]
pub struct LaunchPlan {
    pub mode: MapMode,
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub config_path: PathBuf,
    pub config_changed: bool,
    pub pid: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct LaunchOptions {
    pub mode: MapMode,
    pub install_dir: Option<PathBuf>,
    pub config_path: Option<PathBuf>,
    pub windowed: bool,
    pub resolution: Option<(u32, u32)>,
    pub dry_run: bool,
    pub extra_args: Vec<String>,
}

const GAME_MAPS_SECTION: &str = "[/Script/EngineSettings.GameMapsSettings]";
const MANAGED_MAP_KEYS: [&str; 3] = ["GameDefaultMap=", "EditorStartupMap=", "ServerDefaultMap="];

/// Remove our override from `existing`, then append `block` if provided.
///
/// The UE4 client rewrites `Saved/Config/WindowsClient/Engine.ini` on startup,
/// which strips comment lines. Therefore we cannot rely on the begin/end
/// markers surviving: we also remove every managed map key and drop an empty
/// `GameMapsSettings` section. Everything else in the user's file is kept.
pub fn apply_override(existing: &str, block: Option<&str>) -> String {
    let mut cleaned: Vec<String> = Vec::new();
    let mut inside_marker = false;
    for line in existing.lines() {
        let trimmed = line.trim();
        if trimmed == OVERRIDE_BEGIN {
            inside_marker = true;
            continue;
        }
        if inside_marker {
            if trimmed == OVERRIDE_END {
                inside_marker = false;
            }
            continue;
        }
        if MANAGED_MAP_KEYS
            .iter()
            .any(|key| trimmed.starts_with(key))
        {
            continue;
        }
        cleaned.push(line.to_string());
    }

    // Drop `GameMapsSettings` section headers that no longer contain anything.
    let mut kept: Vec<String> = Vec::new();
    let mut i = 0;
    while i < cleaned.len() {
        let line = &cleaned[i];
        if line.trim() == GAME_MAPS_SECTION {
            let mut j = i + 1;
            let mut has_content = false;
            while j < cleaned.len() {
                let t = cleaned[j].trim();
                if t.starts_with('[') && t.ends_with(']') {
                    break;
                }
                if !t.is_empty() {
                    has_content = true;
                    break;
                }
                j += 1;
            }
            if !has_content {
                i += 1;
                continue;
            }
        }
        kept.push(line.clone());
        i += 1;
    }

    // Drop trailing blank lines that were only separators for an old block.
    while kept.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
        kept.pop();
    }

    let mut out = String::new();
    if !kept.is_empty() {
        out.push_str(&kept.join("\n"));
        out.push('\n');
    }
    if let Some(block) = block {
        if !out.is_empty() && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str(block.trim_end());
        out.push('\n');
    }
    out
}

/// Update the per-user `Engine.ini` for `mode`. Returns whether bytes changed.
pub fn write_override(config_path: &Path, mode: MapMode) -> io::Result<bool> {
    let original = match fs::read_to_string(config_path) {
        Ok(s) => s,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => return Err(e),
    };
    let updated = apply_override(&original, mode.override_block().as_deref());
    if updated == original {
        return Ok(false);
    }
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(config_path, updated)?;
    Ok(true)
}

pub fn is_valid_install(dir: &Path) -> bool {
    dir.join(EXE_REL_PATH).is_file() && dir.join(PAK_REL_PATH).is_file()
}

fn looks_like_path(token: &str) -> bool {
    token.starts_with('/')
        || (token.len() >= 3
            && token.as_bytes()[1] == b':'
            && (token.as_bytes()[2] == b'\\' || token.as_bytes()[2] == b'/'))
}

fn unescape_vdf_path(token: &str) -> String {
    token.replace("\\\\", "\\").replace("\\\"", "\"")
}

/// Extract candidate library paths from Steam's `libraryfolders.vdf`.
/// Handles both the modern `"path" "D:\\SteamLibrary"` format and the old
/// `"1" "D:\\Games\\Steam"` format.
pub fn parse_library_folders(vdf: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in vdf.lines() {
        let mut tokens = Vec::new();
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            if c != '"' {
                continue;
            }
            let mut value = String::new();
            let mut escaped = false;
            for ch in chars.by_ref() {
                if escaped {
                    value.push('\\');
                    value.push(ch);
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    break;
                } else {
                    value.push(ch);
                }
            }
            if escaped {
                value.push('\\');
            }
            tokens.push(value);
        }
        if tokens.len() >= 2 && looks_like_path(&tokens[1]) {
            let candidate = unescape_vdf_path(&tokens[1]);
            if !out.contains(&candidate) {
                out.push(candidate);
            }
        }
    }
    out
}

fn steam_root_candidates() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(v) = env::var_os("STEAM_DIR") {
        roots.push(PathBuf::from(v));
    }
    if let Some(v) = env::var_os("ProgramFiles(x86)") {
        roots.push(PathBuf::from(v).join("Steam"));
    }
    if let Some(v) = env::var_os("ProgramFiles") {
        roots.push(PathBuf::from(v).join("Steam"));
    }
    roots
}

/// Locate the game install. Resolution order:
/// 1. `ION_INSTALL_DIR`
/// 2. Steam library folders (including the default Steam root)
pub fn find_install() -> Result<PathBuf, String> {
    if let Some(v) = env::var_os("ION_INSTALL_DIR") {
        let p = PathBuf::from(v);
        if is_valid_install(&p) {
            return Ok(p);
        }
        return Err(format!(
            "ION_INSTALL_DIR does not look like an Islands of Nyne install: {}",
            p.display()
        ));
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    for root in steam_root_candidates() {
        let default_game = root
            .join("steamapps")
            .join("common")
            .join(GAME_DIR_NAME);
        if !candidates.contains(&default_game) {
            candidates.push(default_game);
        }
        let vdf_path = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(vdf) = fs::read_to_string(&vdf_path) {
            for lib in parse_library_folders(&vdf) {
                let lib = PathBuf::from(lib);
                let game = lib
                    .join("steamapps")
                    .join("common")
                    .join(GAME_DIR_NAME);
                if !candidates.contains(&game) {
                    candidates.push(game);
                }
            }
        }
    }

    for candidate in &candidates {
        if is_valid_install(candidate) {
            return Ok(candidate.clone());
        }
    }

    Err(format!(
        "Could not find '{GAME_DIR_NAME}'. Set ION_INSTALL_DIR to the install folder. Checked:\n  {}",
        candidates
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join("\n  ")
    ))
}

/// Per-user Engine.ini that the packaged UE4 client reads from
/// `%LOCALAPPDATA%\\IONBranch\\Saved\\Config\\WindowsClient\\Engine.ini`.
/// `ION_ENGINE_INI` overrides this path (used by tests and custom setups).
pub fn user_config_path() -> Result<PathBuf, String> {
    if let Some(v) = env::var_os("ION_ENGINE_INI") {
        return Ok(PathBuf::from(v));
    }
    let local = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("USERPROFILE").map(|p| {
                PathBuf::from(p)
                    .join("AppData")
                    .join("Local")
            })
        })
        .ok_or_else(|| "LOCALAPPDATA is not set; set ION_ENGINE_INI to the Engine.ini path".to_string())?;
    Ok(local
        .join("IONBranch")
        .join("Saved")
        .join("Config")
        .join("WindowsClient")
        .join("Engine.ini"))
}

/// Build and optionally spawn the client process.
pub fn launch(opts: &LaunchOptions) -> Result<LaunchPlan, String> {
    let install_dir = match &opts.install_dir {
        Some(dir) => {
            if !is_valid_install(dir) {
                return Err(format!(
                    "Not a valid install directory: {} (expected {} and {})",
                    dir.display(),
                    EXE_REL_PATH,
                    PAK_REL_PATH
                ));
            }
            dir.clone()
        }
        None => find_install()?,
    };
    let exe = install_dir.join(EXE_REL_PATH);
    let config_path = match &opts.config_path {
        Some(p) => p.clone(),
        None => user_config_path()?,
    };
    let config_changed = write_override(&config_path, opts.mode)
        .map_err(|e| format!("failed to update {}: {e}", config_path.display()))?;

    let mut args = Vec::new();
    if opts.windowed {
        args.push("-windowed".to_string());
    }
    if let Some((w, h)) = opts.resolution {
        args.push(format!("-ResX={w}"));
        args.push(format!("-ResY={h}"));
    }
    args.extend(opts.extra_args.iter().cloned());

    let pid = if opts.dry_run {
        None
    } else {
        let child = Command::new(&exe)
            .args(&args)
            .current_dir(exe.parent().unwrap_or(&install_dir))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("failed to launch {}: {e}", exe.display()))?;
        Some(child.id())
    };

    Ok(LaunchPlan {
        mode: opts.mode,
        exe,
        args,
        config_path,
        config_changed,
        pid,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_modes() {
        assert_eq!(MapMode::parse("island"), Some(MapMode::Island));
        assert_eq!(MapMode::parse("Training"), Some(MapMode::Training));
        assert_eq!(MapMode::parse("menu"), Some(MapMode::Menu));
        assert_eq!(MapMode::parse("nope"), None);
        assert!(MapMode::Menu.override_block().is_none());
    }

    #[test]
    fn override_is_idempotent() {
        let original = "[Core.System]\nPaths=../../../Engine/Content\n";
        let block = MapMode::Island.override_block().expect("island block");
        let once = apply_override(original, Some(&block));
        let twice = apply_override(&once, Some(&block));
        assert_eq!(once, twice);
        assert!(once.contains("GameDefaultMap=/Game/ION/Maps/Island01/Mlv_Island01.Mlv_Island01"));
        assert!(once.contains("Paths=../../../Engine/Content"));
    }

    #[test]
    fn override_replaces_previous_mode_and_restores() {
        let original = "[Core.System]\nPaths=../../../Engine/Content\n";
        let island = apply_override(
            original,
            MapMode::Island.override_block().as_deref(),
        );
        let training = apply_override(
            &island,
            MapMode::Training.override_block().as_deref(),
        );
        assert!(!training.contains("Mlv_Island01"));
        assert!(training.contains("Mlv_ShootingRange02"));

        let restored = apply_override(&training, None);
        assert_eq!(restored, original);
        assert!(!restored.contains("ion-revival"));
    }

    #[test]
    fn parses_steam_libraryfolders() {
        let vdf = r#"
"libraryfolders"
{
	"0"
	{
		"path"		"C:\\Program Files (x86)\\Steam"
	}
	"1"
	{
		"path"		"D:\\SteamLibrary"
	}
	"2"
	{
		"path"		"E:\\Games\\Steam"
	}
}
"#;
        let libs = parse_library_folders(vdf);
        assert_eq!(
            libs,
            vec![
                "C:\\Program Files (x86)\\Steam".to_string(),
                "D:\\SteamLibrary".to_string(),
                "E:\\Games\\Steam".to_string()
            ]
        );
    }

    #[test]
    fn cleans_game_rewritten_config_without_markers() {
        // This is what the client left behind after it rewrote Engine.ini and
        // stripped our comment markers, merging two duplicate key sets.
        let rewritten = "[Core.System]\nPaths=../../../Engine/Content\n\n\
[/Script/EngineSettings.GameMapsSettings]\n\
GameDefaultMap=/Game/ION/Maps/Island01/Mlv_Island01.Mlv_Island01\n\
GameDefaultMap=/Game/ION/Maps/ShootingRange/Mlv_ShootingRange02.Mlv_ShootingRange02\n\
EditorStartupMap=/Game/ION/Maps/Island01/Mlv_Island01.Mlv_Island01\n\
EditorStartupMap=/Game/ION/Maps/ShootingRange/Mlv_ShootingRange02.Mlv_ShootingRange02\n\
ServerDefaultMap=/Game/ION/Maps/ShootingRange/Mlv_ShootingRange02.Mlv_ShootingRange02\n";
        let island = apply_override(
            rewritten,
            MapMode::Island.override_block().as_deref(),
        );
        assert_eq!(island.matches("GameDefaultMap=").count(), 1);
        assert!(island.contains("GameDefaultMap=/Game/ION/Maps/Island01/Mlv_Island01.Mlv_Island01"));
        assert!(!island.contains("ShootingRange"));

        let restored = apply_override(rewritten, None);
        assert_eq!(restored, "[Core.System]\nPaths=../../../Engine/Content\n");
    }

    #[test]
    fn preserves_other_keys_in_map_section() {
        let existing = "[/Script/EngineSettings.GameMapsSettings]\nGameDefaultMap=/old\nTransitionMap=/keep\n";
        let island = apply_override(existing, MapMode::Island.override_block().as_deref());
        assert!(island.contains("TransitionMap=/keep"));
        assert!(!island.contains("/old"));
        // `restore` removes all managed map keys (including a pre-existing
        // GameDefaultMap), but keeps unrelated keys in the same section.
        let restored = apply_override(&island, None);
        assert_eq!(
            restored,
            "[/Script/EngineSettings.GameMapsSettings]\nTransitionMap=/keep\n"
        );
    }

    #[test]
    fn parses_old_libraryfolders_format() {
        let vdf = "\"LibraryFolders\"\n{\n\t\"TimeNextStatsReport\"\t\"123\"\n\t\"1\"\t\"D:\\\\OldLibrary\"\n}\n";
        let libs = parse_library_folders(vdf);
        assert_eq!(libs, vec!["D:\\OldLibrary".to_string()]);
    }
}
