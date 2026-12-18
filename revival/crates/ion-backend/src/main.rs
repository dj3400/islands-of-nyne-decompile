use std::env;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use ion_backend::{serve, RequestLog, SERVICE_NAME, VERSION};

fn usage() -> ! {
    eprintln!(
        "\
{SERVICE_NAME} {VERSION} - local stub for dead Islands of Nyne backend services

USAGE:
  ion-backend [OPTIONS]

OPTIONS:
  --bind <ADDR>    Address to listen on (default: 127.0.0.1:7777)
  --log <FILE>     Also append captured requests to FILE
  -h, --help       Show this help

ENDPOINTS (v0.1):
  GET /health      liveness JSON
  GET /            service info JSON
  *                logged, currently answered with 404 JSON

This stub exists so we can redirect the stock client's dead service hosts
(matchmaking.islandsofnyne.com, *.s3.amazonaws.com) to localhost and capture
the real request/response shapes before implementing them. It does not modify
the client and does not listen on public interfaces by default.
"
    );
    std::process::exit(2);
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut bind = "127.0.0.1:7777".to_string();
    let mut log_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => usage(),
            "--bind" => {
                i += 1;
                bind = args.get(i).ok_or("--bind requires an address")?.clone();
            }
            "--log" => {
                i += 1;
                log_path = Some(PathBuf::from(
                    args.get(i).ok_or("--log requires a file")?,
                ));
            }
            other => return Err(format!("unknown option '{other}' (try --help)")),
        }
        i += 1;
    }

    let log = RequestLog::new(log_path.as_deref())?;
    let listener = TcpListener::bind(&bind).map_err(|e| format!("failed to bind {bind}: {e}"))?;
    serve(listener, log, Arc::new(AtomicBool::new(false)))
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
