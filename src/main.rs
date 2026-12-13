#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::process;

use hostapd::{
    hostapd::{parse, validate, ShowOutput},
    run_backend, BackendError,
};

fn usage() {
    eprintln!("Usage: sigmaos-hostapd <subcommand> [args]");
    eprintln!();
    eprintln!("Subcommands:");
    eprintln!("  validate <config-file>       Validate config; exit 0 (ok) or 1 (issues)");
    eprintln!("  show [--json] <config-file>  Show config summary");
    eprintln!("  start <config-file>          Start the wireless AP backend");
    eprintln!("  stop                         Stop the wireless AP backend");
    eprintln!();
    eprintln!("Environment variables:");
    eprintln!("  SIGMAOS_LOG            Log level (trace/debug/info/warn/error)");
    eprintln!("  SIGMAOS_HOSTAPD_BIN    Override path to the AP backend binary");
}

fn read_conf(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("error: cannot read {path}: {e}");
        process::exit(1);
    })
}

fn cmd_validate(config_path: &str) -> ! {
    let text = read_conf(config_path);
    let conf = parse(&text);
    let issues = validate(&conf);
    if issues.is_empty() {
        process::exit(0);
    }
    for issue in &issues {
        let s = format!("{issue:?}");
        // Extract variant name (up to first '{' or '(' or end-of-string).
        let variant = s.find(['{', '(']).map(|i| &s[..i]).unwrap_or(&s).trim();
        println!("[{variant}] {s}");
    }
    process::exit(1);
}

fn cmd_show(config_path: &str, json: bool) -> ! {
    let text = read_conf(config_path);
    let conf = parse(&text);
    let out = ShowOutput::from_conf(&conf);
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&out).expect("serialisation failed")
        );
    } else {
        println!("SSID:          {}", out.ssid.as_deref().unwrap_or("<none>"));
        println!(
            "Channel:       {}",
            out.channel
                .map(|c| c.to_string())
                .as_deref()
                .unwrap_or("<none>")
        );
        println!("Security mode: {}", out.security_mode);
        if out.issues.is_empty() {
            println!("Issues:        none");
        } else {
            println!("Issues:");
            for issue in &out.issues {
                println!("  - {issue}");
            }
        }
    }
    process::exit(0);
}

fn cmd_start(config_path: &str) -> ! {
    tracing::info!("starting AP backend with config {config_path}");
    let args: Vec<OsString> = vec!["-B".into(), config_path.into()];
    match run_backend("hostapd", &args) {
        Ok(()) => {
            tracing::info!("AP backend started");
            process::exit(0);
        }
        Err(BackendError::NotFound(name)) => {
            tracing::error!("backend not found: {name}");
            eprintln!("error: backend binary '{name}' not found");
            process::exit(1);
        }
        Err(BackendError::Failed { code }) => {
            tracing::error!("backend exited with code {code}");
            eprintln!("error: backend exited with code {code}");
            process::exit(code);
        }
        Err(BackendError::Io(e)) => {
            tracing::error!("I/O error launching backend: {e}");
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}

fn cmd_stop() -> ! {
    tracing::info!("stopping AP backend");
    let args: Vec<OsString> = vec!["-k".into()];
    match run_backend("hostapd", &args) {
        Ok(()) => {
            tracing::info!("AP backend stopped");
            process::exit(0);
        }
        Err(BackendError::NotFound(name)) => {
            tracing::error!("backend not found: {name}");
            eprintln!("error: backend binary '{name}' not found");
            process::exit(1);
        }
        Err(BackendError::Failed { code }) => {
            tracing::error!("backend exited with code {code}");
            eprintln!("error: backend exited with code {code}");
            process::exit(code);
        }
        Err(BackendError::Io(e)) => {
            tracing::error!("I/O error launching backend: {e}");
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}

fn main() {
    // Initialise tracing filtered by SIGMAOS_LOG.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_env("SIGMAOS_LOG"))
        .init();

    let raw: Vec<String> = std::env::args().collect();
    let args: Vec<&str> = raw.iter().map(String::as_str).collect();

    match args.get(1).copied() {
        Some("validate") => {
            let config = args.get(2).copied().unwrap_or_else(|| {
                eprintln!("error: validate requires a config file argument");
                usage();
                process::exit(2);
            });
            cmd_validate(config);
        }
        Some("show") => {
            // show [--json] <config-file>
            match (args.get(2).copied(), args.get(3).copied()) {
                (Some("--json"), Some(cfg)) => cmd_show(cfg, true),
                (Some(cfg), None) if cfg != "--json" => cmd_show(cfg, false),
                _ => {
                    eprintln!("error: show requires a config file argument");
                    usage();
                    process::exit(2);
                }
            }
        }
        Some("start") => {
            let config = args.get(2).copied().unwrap_or_else(|| {
                eprintln!("error: start requires a config file argument");
                usage();
                process::exit(2);
            });
            cmd_start(config);
        }
        Some("stop") => cmd_stop(),
        _ => {
            usage();
            process::exit(2);
        }
    }
}
