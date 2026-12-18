use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use ion_launcher::{
    find_install, is_valid_install, launch, user_config_path, write_override, LaunchOptions,
    MapMode, EXE_REL_PATH,
};

fn usage() -> ! {
    eprintln!(
        "\
ion-launcher {version} - offline launcher for Islands of Nyne (stock UE4.20 client)

USAGE:
  ion-launcher info
  ion-launcher launch [OPTIONS] [-- EXTRA_CLIENT_ARGS...]
  ion-launcher play [OPTIONS]        (same as: launch --map island)
  ion-launcher training [OPTIONS]    (same as: launch --map training)
  ion-launcher menu [OPTIONS]        (same as: launch --map menu)
  ion-launcher restore               (remove our Engine.ini override block)

OPTIONS:
  --map <island|training|menu>   Startup map (default: island)
  --install <DIR>                Game install folder (default: auto-detect)
  --config <FILE>                Per-user Engine.ini path (default: %LOCALAPPDATA%\\IONBranch\\Saved\\Config\\WindowsClient\\Engine.ini)
  --windowed                     Pass -windowed to the client
  --res <WxH>                    Pass -ResX/-ResY to the client (e.g. 1280x720)
  --dry-run                      Update config and print the command, do not launch
  -h, --help                     Show this help

NOTES:
  * No game files are modified: only a marked block in the per-user Engine.ini is
    added/removed. Use 'restore' to return to stock behavior.
  * The stock client boots to the main menu, and its TRAINING button enters the
    ShootingRange locally without any backend. The launcher shortcut loads
    Island01 directly with the Battle Royale game mode.
  * Environment overrides: ION_INSTALL_DIR, ION_ENGINE_INI, STEAM_DIR.
",
        version = env!("CARGO_PKG_VERSION")
    );
    std::process::exit(2);
}

fn print_info() -> Result<(), String> {
    println!("ion-launcher {}", env!("CARGO_PKG_VERSION"));
    match find_install() {
        Ok(dir) => {
            println!("install:     {}", dir.display());
            println!("exe:         {}", dir.join(EXE_REL_PATH).display());
            println!("valid:       {}", is_valid_install(&dir));
        }
        Err(e) => println!("install:     NOT FOUND ({e})"),
    }
    match user_config_path() {
        Ok(p) => println!("config:      {}", p.display()),
        Err(e) => println!("config:      ERROR ({e})"),
    }
    Ok(())
}

fn parse_launch_args(args: &[String], default_mode: MapMode) -> Result<LaunchOptions, String> {
    let mut opts = LaunchOptions {
        mode: default_mode,
        install_dir: None,
        config_path: None,
        windowed: false,
        resolution: None,
        dry_run: false,
        extra_args: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        match arg.as_str() {
            "--map" => {
                i += 1;
                let v = args.get(i).ok_or("--map requires a value")?;
                opts.mode = MapMode::parse(v)
                    .ok_or_else(|| format!("unknown map mode '{v}' (use island, training, or menu)"))?;
            }
            "--install" => {
                i += 1;
                let v = args.get(i).ok_or("--install requires a directory")?;
                opts.install_dir = Some(PathBuf::from(v));
            }
            "--config" => {
                i += 1;
                let v = args.get(i).ok_or("--config requires a file")?;
                opts.config_path = Some(PathBuf::from(v));
            }
            "--windowed" => opts.windowed = true,
            "--res" => {
                i += 1;
                let v = args.get(i).ok_or("--res requires WxH")?;
                let (w, h) = v
                    .split_once('x')
                    .or_else(|| v.split_once('X'))
                    .ok_or_else(|| format!("invalid resolution '{v}', expected WxH"))?;
                let w: u32 = w.parse().map_err(|_| format!("invalid width in '{v}'"))?;
                let h: u32 = h.parse().map_err(|_| format!("invalid height in '{v}'"))?;
                opts.resolution = Some((w, h));
            }
            "--dry-run" => opts.dry_run = true,
            "--" => {
                opts.extra_args.extend(args[i + 1..].iter().cloned());
                break;
            }
            other => {
                if other.starts_with('-') {
                    return Err(format!("unknown option '{other}'"));
                }
                return Err(format!("unexpected argument '{other}'"));
            }
        }
        i += 1;
    }
    Ok(opts)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let cmd = args[0].as_str();
    match cmd {
        "-h" | "--help" | "help" => usage(),
        "info" => print_info(),
        "restore" => {
            let path = user_config_path()?;
            let changed = write_override(&path, MapMode::Menu)
                .map_err(|e| format!("failed to update {}: {e}", path.display()))?;
            if changed {
                println!("Removed ion-revival override from {}", path.display());
            } else {
                println!("No ion-revival override present in {}", path.display());
            }
            Ok(())
        }
        "launch" | "play" | "training" | "menu" => {
            let default_mode = match cmd {
                "training" => MapMode::Training,
                "menu" => MapMode::Menu,
                _ => MapMode::Island,
            };
            let opts = parse_launch_args(&args[1..], default_mode)?;
            let plan = launch(&opts)?;
            println!("mode:        {}", plan.mode.name());
            println!("config:      {}", plan.config_path.display());
            println!(
                "config:      {}",
                if plan.config_changed {
                    "updated (marked ion-revival block)"
                } else {
                    "unchanged"
                }
            );
            println!(
                "command:     {} {}",
                plan.exe.display(),
                plan.args.join(" ")
            );
            match plan.pid {
                Some(pid) => println!("launched:    pid {pid}"),
                None => println!("launched:    (dry-run, not started)"),
            }
            Ok(())
        }
        other => Err(format!("unknown command '{other}' (try --help)")),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}
