//! Integration tests for SigmaOS-hostapd (tasks 6.1–6.5 plus CLI coverage).
#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use hostapd::{
    hostapd::{parse, validate, ShowOutput},
    run_backend, BackendError,
};

/// `SIGMAOS_HOSTAPD_BIN` is process-global; tests that mutate it must not
/// run concurrently or they race and flake.
fn env_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn sigmaos_hostapd_bin() -> &'static str {
    env!("CARGO_BIN_EXE_sigmaos-hostapd")
}

/// Write `text` to a uniquely named temp file and return its path.
fn temp_conf(tag: &str, text: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "sigmaos_hostapd_{}_{}_{}.conf",
        tag,
        std::process::id(),
        line!()
    ));
    std::fs::write(&path, text).expect("write temp config");
    path
}

fn run_cli(args: &[&str]) -> std::process::Output {
    Command::new(sigmaos_hostapd_bin())
        .args(args)
        .output()
        .expect("sigmaos-hostapd binary must run")
}

// ---- shared fixture --------------------------------------------------------

const VALID_CONF: &str = "\
interface=wlan0
ssid=SigmaOS-5G
hw_mode=a
channel=36
ieee80211ac=1
ieee80211n=1
wpa=2
wpa_key_mgmt=WPA-PSK SAE
wpa_pairwise=CCMP
rsn_pairwise=CCMP
wpa_passphrase=correct horse battery
beacon_int=100
dtim_period=2
country_code=US
ieee80211w=2
max_num_sta=64
";

// WPA3 without PMF — triggers Wpa3NoPmf.
const WPA3_NO_PMF: &str = "\
interface=wlan0
ssid=SigmaOS-5G
hw_mode=g
channel=6
wpa=2
wpa_key_mgmt=SAE
wpa_passphrase=12345678
";

// ---- 6.1  validate on valid config -----------------------------------------

#[test]
fn validate_valid_config_no_issues() {
    let conf = parse(VALID_CONF);
    let issues = validate(&conf);
    assert!(issues.is_empty(), "expected no issues but got: {issues:?}");
}

// ---- 6.2  validate on WPA3-no-PMF config -----------------------------------

#[test]
fn validate_wpa3_no_pmf_reports_issue() {
    let conf = parse(WPA3_NO_PMF);
    let issues = validate(&conf);
    let has_wpa3_no_pmf = issues
        .iter()
        .any(|i| format!("{i:?}").contains("Wpa3NoPmf"));
    assert!(
        has_wpa3_no_pmf,
        "expected Wpa3NoPmf in issues but got: {issues:?}"
    );
}

// ---- 6.3  show --json returns parseable JSON with correct ssid -------------

#[test]
fn show_json_valid_config() {
    let conf = parse(VALID_CONF);
    let out = ShowOutput::from_conf(&conf);
    let json = serde_json::to_string_pretty(&out).expect("serialise failed");
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("not valid JSON");
    assert_eq!(
        parsed["ssid"].as_str(),
        Some("SigmaOS-5G"),
        "ssid mismatch in JSON: {json}"
    );
}

// ---- 6.4  run_backend with mock script succeeds ----------------------------

#[test]
fn run_backend_with_mock_ok() {
    let mock = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/mock_hostapd.sh");
    let _guard = env_lock().lock().unwrap();
    std::env::set_var("SIGMAOS_HOSTAPD_BIN", mock);
    let result = run_backend("hostapd", &[] as &[OsString]);
    std::env::remove_var("SIGMAOS_HOSTAPD_BIN");
    drop(_guard);
    assert!(result.is_ok(), "expected Ok but got: {result:?}");
}

// ---- 6.5  run_backend with nonexistent path → NotFound ---------------------

#[test]
fn run_backend_nonexistent_is_not_found() {
    let _guard = env_lock().lock().unwrap();
    std::env::set_var("SIGMAOS_HOSTAPD_BIN", "/nonexistent-binary-xyz");
    let result = run_backend("hostapd", &[] as &[OsString]);
    std::env::remove_var("SIGMAOS_HOSTAPD_BIN");
    drop(_guard);
    match result {
        Err(BackendError::NotFound(_)) => {}
        other => panic!("expected NotFound but got: {other:?}"),
    }
}

// ---- CLI-level coverage (exit codes and output) -----------------------------

#[test]
fn cli_validate_clean_config_exits_zero() {
    // Arrange
    let path = temp_conf("clean", VALID_CONF);
    // Act
    let out = run_cli(&["validate", path.to_str().unwrap()]);
    // Assert
    assert!(
        out.status.success(),
        "expected exit 0, got {:?}; stderr: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.stdout.is_empty(), "clean validate should print nothing");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn cli_validate_wpa3_no_pmf_exits_one_with_issue_line() {
    // Arrange
    let path = temp_conf("wpa3nopmf", WPA3_NO_PMF);
    // Act
    let out = run_cli(&["validate", path.to_str().unwrap()]);
    // Assert
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("Wpa3NoPmf"),
        "expected Wpa3NoPmf in output: {stdout}"
    );
    let _ = std::fs::remove_file(&path);
}

#[test]
fn cli_show_json_outputs_required_fields() {
    // Arrange
    let path = temp_conf("showjson", VALID_CONF);
    // Act
    let out = run_cli(&["show", "--json", path.to_str().unwrap()]);
    // Assert
    assert!(
        out.status.success(),
        "show --json should exit 0; stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8(out.stdout).expect("stdout must be valid UTF-8");
    assert!(
        stdout.ends_with('\n'),
        "JSON output must end with a newline"
    );
    let v: serde_json::Value =
        serde_json::from_str(stdout.trim_end()).expect("show --json must print valid JSON");
    assert_eq!(v["ssid"].as_str(), Some("SigmaOS-5G"));
    assert_eq!(v["interface"].as_str(), Some("wlan0"));
    assert_eq!(v["channel"], 36);
    assert_eq!(v["security_mode"], "wpa2+wpa3");
    assert_eq!(v["pmf"], 2);
    assert_eq!(v["country_code"], "US");
    assert_eq!(v["max_num_sta"], 64);
    assert_eq!(v["issues"].as_array().map(Vec::len), Some(0));
    let _ = std::fs::remove_file(&path);
}

#[test]
fn cli_unknown_subcommand_exits_two() {
    // Arrange & Act
    let out = run_cli(&["frobnicate"]);
    // Assert
    assert_eq!(out.status.code(), Some(2));
    assert!(
        !String::from_utf8_lossy(&out.stderr).is_empty(),
        "usage must go to stderr"
    );
}
