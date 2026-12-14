#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::process;

use hostapd::{
    find_backend,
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
    eprintln!("  SIGMAOS_LOG            Log level (trace/debug/info/warn/error; default warn)");
    eprintln!("  SIGMAOS_HOSTAPD_BIN    Override path to the AP backend binary");
}

fn read_conf(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("sigmaos-hostapd: cannot read {path}: {e}");
        process::exit(1);
    })
}

fn cmd_validate(config_path: &str) -> ! {
    let text = read_conf(config_path);
    let conf = parse(&text);
    let issues = validate(&conf);
    if issues.is_empty() {
        tracing::info!(count = 0, "validated config");
        process::exit(0);
    }
    for issue in &issues {
        tracing::debug!(issue = ?issue, "validation issue");
        let s = format!("{issue:?}");
        // Extract variant name (up to first '{' or '(' or end-of-string).
        let variant = s.find(['{', '(']).map(|i| &s[..i]).unwrap_or(&s).trim();
        println!("[{variant}] {s}");
    }
    tracing::info!(count = issues.len(), "validated config");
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
        println!(
            "Interface:     {}",
            out.interface.as_deref().unwrap_or("<none>")
        );
        println!("SSID:          {}", out.ssid.as_deref().unwrap_or("<none>"));
        println!(
            "PHY mode:      {}",
            out.hw_mode.as_deref().unwrap_or("<none>")
        );
        println!(
            "Channel:       {}{}",
            out.channel
                .map(|c| c.to_string())
                .as_deref()
                .unwrap_or("<none>"),
            if out.is_dfs { " (DFS)" } else { "" }
        );
        println!("Security mode: {}", out.security_mode);
        println!(
            "PMF:           {}",
            out.pmf
                .map(|p| p.to_string())
                .as_deref()
                .unwrap_or("<none>")
        );
        println!(
            "Country:       {}",
            out.country_code.as_deref().unwrap_or("<none>")
        );
        println!(
            "Max stations:  {}",
            out.max_num_sta
                .map(|m| m.to_string())
                .as_deref()
                .unwrap_or("<none>")
        );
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
    if let Some(bin) = find_backend("hostapd") {
        tracing::info!(backend = %bin, config = %config_path, "starting AP backend");
    } else {
        tracing::warn!("AP backend binary not located; dispatch will report failure");
    }
    let args: Vec<OsString> = vec!["-B".into(), config_path.into()];
    match run_backend("hostapd", &args) {
        Ok(()) => {
            tracing::info!("AP backend started");
            process::exit(0);
        }
        Err(BackendError::NotFound(_)) => {
            tracing::error!("access-point backend not found");
            eprintln!("sigmaos-hostapd: access-point backend not found");
            process::exit(1);
        }
        Err(BackendError::Failed { code }) => {
            tracing::error!("access-point backend exited with code {code}");
            eprintln!("sigmaos-hostapd: access-point backend exited with code {code}");
            process::exit(1);
        }
        Err(BackendError::Io(e)) => {
            tracing::error!("I/O error launching access-point backend: {e}");
            eprintln!("sigmaos-hostapd: {e}");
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
        Err(BackendError::NotFound(_)) => {
            tracing::error!("access-point backend not found");
            eprintln!("sigmaos-hostapd: access-point backend not found");
            process::exit(1);
        }
        Err(BackendError::Failed { code }) => {
            tracing::error!("access-point backend exited with code {code}");
            eprintln!("sigmaos-hostapd: access-point backend exited with code {code}");
            process::exit(1);
        }
        Err(BackendError::Io(e)) => {
            tracing::error!("I/O error launching access-point backend: {e}");
            eprintln!("sigmaos-hostapd: {e}");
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
                eprintln!("sigmaos-hostapd: validate requires a config file argument");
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
                    eprintln!("sigmaos-hostapd: show requires a config file argument");
                    usage();
                    process::exit(2);
                }
            }
        }
        Some("start") => {
            let config = args.get(2).copied().unwrap_or_else(|| {
                eprintln!("sigmaos-hostapd: start requires a config file argument");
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
