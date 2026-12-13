//! Integration tests for SigmaOS-hostapd (tasks 6.1–6.5).
#![forbid(unsafe_code)]

use std::ffi::OsString;

use hostapd::{
    hostapd::{parse, validate, ShowOutput},
    run_backend, BackendError,
};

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
    // Find the mock script relative to the manifest dir.
    let mock = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/mock_hostapd.sh");
    std::env::set_var("SIGMAOS_HOSTAPD_BIN", mock);
    let result = run_backend("hostapd", &[] as &[OsString]);
    std::env::remove_var("SIGMAOS_HOSTAPD_BIN");
    assert!(result.is_ok(), "expected Ok but got: {result:?}");
}

// ---- 6.5  run_backend with nonexistent path → NotFound ---------------------

#[test]
fn run_backend_nonexistent_is_not_found() {
    std::env::set_var("SIGMAOS_HOSTAPD_BIN", "/nonexistent-binary-xyz");
    let result = run_backend("hostapd", &[] as &[OsString]);
    std::env::remove_var("SIGMAOS_HOSTAPD_BIN");
    match result {
        Err(BackendError::NotFound(_)) => {}
        other => panic!("expected NotFound but got: {other:?}"),
    }
}
