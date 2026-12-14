//! hostapd model — `hostapd.conf` parser: interface/SSID, PHY mode and
//! channel, WPA/WPA2/WPA3 security, RSN suites, WPS, VLAN, airtime.

use std::collections::BTreeMap;

/// Parsed `hostapd.conf` — `key=value` lines, `#` comments.
#[derive(Debug, Clone, Default)]
pub struct HostapdConf {
    /// Raw key→value map (keys lowercased, last wins).
    pub kv: BTreeMap<String, String>,
    /// Lines with unknown/extra keys preserved via kv anyway.
    pub line_of: BTreeMap<String, usize>,
}

/// Parse hostapd.conf text.
pub fn parse(text: &str) -> HostapdConf {
    let mut c = HostapdConf::default();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(eq) = line.find('=') {
            let k = line[..eq].trim().to_lowercase();
            let v = line[eq + 1..].trim().to_string();
            c.line_of.insert(k.clone(), i + 1);
            c.kv.insert(k, v);
        }
    }
    c
}

impl HostapdConf {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.kv.get(&key.to_lowercase()).map(String::as_str)
    }
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.get(key)
            .map(|v| matches!(v, "1" | "yes" | "true" | "on"))
    }
    pub fn get_u32(&self, key: &str) -> Option<u32> {
        self.get(key).and_then(|v| v.parse().ok())
    }

    // ---- interface / SSID ----

    pub fn interface(&self) -> Option<&str> {
        self.get("interface")
    }
    pub fn ssid(&self) -> Option<&str> {
        self.get("ssid")
    }
    /// `ssid2` virtual AP.
    pub fn ssid2(&self) -> Option<&str> {
        self.get("ssid2")
    }
    /// Bridge interface.
    pub fn bridge(&self) -> Option<&str> {
        self.get("bridge")
    }

    // ---- PHY / channel ----

    /// `hw_mode`: a/b/g/ad. Returns normalized lowercase.
    pub fn hw_mode(&self) -> Option<String> {
        self.get("hw_mode").map(|s| s.to_lowercase())
    }
    pub fn channel(&self) -> Option<u32> {
        self.get_u32("channel")
    }
    /// DFS required when channel is a DFS channel (52-140 for 5GHz).
    pub fn is_dfs_channel(&self) -> bool {
        matches!(self.channel(), Some(c) if (52..=140).contains(&c) || (100..=144).contains(&c))
    }
    pub fn ieee80211n(&self) -> bool {
        self.get_bool("ieee80211n").unwrap_or(false)
    }
    pub fn ieee80211ac(&self) -> bool {
        self.get_bool("ieee80211ac").unwrap_or(false)
    }
    pub fn ieee80211ax(&self) -> bool {
        self.get_bool("ieee80211ax").unwrap_or(false)
    }
    pub fn vht_oper_chwidth(&self) -> Option<u32> {
        self.get_u32("vht_oper_chwidth")
    }
    pub fn ht_capab(&self) -> Vec<String> {
        self.get("ht_capab")
            .map(|v| v.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default()
    }

    // ---- security ----

    /// WPA version flags.
    pub fn wpa(&self) -> Option<u32> {
        self.get_u32("wpa")
    }
    /// `wpa_key_mgmt`: WPA-PSK / WPA-EAP / SAE / OWE / FT-*.
    pub fn wpa_key_mgmt(&self) -> Vec<String> {
        self.get("wpa_key_mgmt")
            .map(|v| v.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default()
    }
    pub fn wpa_pairwise(&self) -> Vec<String> {
        self.get("wpa_pairwise")
            .map(|v| v.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default()
    }
    pub fn rsn_pairwise(&self) -> Vec<String> {
        self.get("rsn_pairwise")
            .map(|v| v.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default()
    }
    pub fn wpa_passphrase(&self) -> Option<&str> {
        self.get("wpa_passphrase")
    }
    /// `wpa_psk` raw 64-hex.
    pub fn wpa_psk(&self) -> Option<&str> {
        self.get("wpa_psk")
    }
    /// `wpa=2` + `wpa_key_mgmt=SAE` ⇒ WPA3-Personal transition or pure.
    pub fn is_wpa3_personal(&self) -> bool {
        self.wpa_key_mgmt().iter().any(|k| k == "SAE")
    }
    pub fn is_wpa2(&self) -> bool {
        matches!(self.wpa(), Some(2)) || self.wpa_key_mgmt().iter().any(|k| k.contains("PSK"))
    }
    pub fn is_open(&self) -> bool {
        self.wpa().is_none() && !self.is_wpa3_personal()
    }

    // ---- misc ----

    pub fn beacon_int(&self) -> Option<u32> {
        self.get_u32("beacon_int")
    }
    pub fn dtim_period(&self) -> Option<u32> {
        self.get_u32("dtim_period")
    }
    pub fn max_num_sta(&self) -> Option<u32> {
        self.get_u32("max_num_sta")
    }
    pub fn country_code(&self) -> Option<String> {
        self.get("country_code").map(|s| s.to_string())
    }
    /// `ieee80211w` PMF: 0/1/2.
    pub fn pmf(&self) -> Option<u32> {
        self.get_u32("ieee80211w")
    }
    /// WPS enabled.
    pub fn wps_state(&self) -> Option<u32> {
        self.get_u32("wps_state")
    }
    /// VLAN bridge.
    pub fn vlan_bridge(&self) -> Option<&str> {
        self.get("vlan_bridge")
    }
    /// Airtime fairness.
    pub fn airtime_mode(&self) -> Option<String> {
        self.get("airtime_mode").map(|s| s.to_string())
    }
}

/// Validation issues.
#[derive(Debug, Clone, PartialEq)]
pub enum HostapdIssue {
    MissingInterface,
    MissingSsid,
    /// WPA enabled without any key mgmt or passphrase/psk.
    WpaNoCredentials,
    /// WPA3 (SAE) requires PMF (`ieee80211w=1|2`).
    Wpa3NoPmf,
    /// WPA2-PSK requires `wpa_pairwise`/`rsn_pairwise` with CCMP ideally — warn on TKIP-only.
    TkipOnly,
    /// Channel out of regulatory range for band.
    BadChannel {
        channel: u32,
        band: String,
    },
    /// SSID too long (>32 bytes).
    SsidTooLong {
        len: usize,
    },
    /// Passphrase length invalid (8-63).
    BadPassphraseLen {
        len: usize,
    },
    /// hw_mode missing.
    MissingHwMode,
}

/// Validate a parsed config.
pub fn validate(c: &HostapdConf) -> Vec<HostapdIssue> {
    let mut issues = Vec::new();
    if c.interface().is_none() {
        issues.push(HostapdIssue::MissingInterface);
    }
    if c.ssid().is_none() {
        issues.push(HostapdIssue::MissingSsid);
    }
    if let Some(ssid) = c.ssid() {
        if ssid.len() > 32 {
            issues.push(HostapdIssue::SsidTooLong { len: ssid.len() });
        }
    }
    if c.hw_mode().is_none() {
        issues.push(HostapdIssue::MissingHwMode);
    }
    if let Some(ch) = c.channel() {
        let band = match c.hw_mode().as_deref() {
            Some("a") | Some("ad") => "5GHz",
            _ => "2.4GHz",
        };
        let ok = match band {
            "5GHz" => (36..=165).contains(&ch),
            _ => (1..=14).contains(&ch),
        };
        if !ok {
            issues.push(HostapdIssue::BadChannel {
                channel: ch,
                band: band.to_string(),
            });
        }
    }
    let wpa_on = matches!(c.wpa(), Some(1 | 2)) || c.is_wpa3_personal();
    if wpa_on {
        let has_cred = c.wpa_passphrase().is_some() || c.wpa_psk().is_some();
        if !has_cred
            && c.wpa_key_mgmt()
                .iter()
                .any(|k| k.contains("PSK") || k == "SAE")
        {
            issues.push(HostapdIssue::WpaNoCredentials);
        }
        if let Some(p) = c.wpa_passphrase() {
            if !(8..=63).contains(&p.len()) {
                issues.push(HostapdIssue::BadPassphraseLen { len: p.len() });
            }
        }
        if c.is_wpa3_personal() && !matches!(c.pmf(), Some(1 | 2)) {
            issues.push(HostapdIssue::Wpa3NoPmf);
        }
        let pairwise: Vec<String> = c
            .wpa_pairwise()
            .into_iter()
            .chain(c.rsn_pairwise())
            .collect();
        if !pairwise.is_empty() && pairwise.iter().all(|p| p.contains("TKIP")) {
            issues.push(HostapdIssue::TkipOnly);
        }
    }
    issues
}

/// Serialisable summary of a parsed config for `show` output.
#[derive(Debug, serde::Serialize)]
pub struct ShowOutput {
    pub interface: Option<String>,
    pub ssid: Option<String>,
    pub hw_mode: Option<String>,
    pub channel: Option<u32>,
    pub is_dfs: bool,
    pub wpa_version: Option<u32>,
    /// One of `open`, `wpa2`, `wpa3`, `wpa2+wpa3`.
    pub security_mode: String,
    /// Protected Management Frames (`ieee80211w`): 0/1/2.
    pub pmf: Option<u32>,
    pub country_code: Option<String>,
    pub max_num_sta: Option<u32>,
    pub issues: Vec<String>,
}

impl ShowOutput {
    pub fn from_conf(c: &HostapdConf) -> Self {
        let security_mode = if c.is_wpa3_personal() && c.is_wpa2() {
            "wpa2+wpa3"
        } else if c.is_wpa3_personal() {
            "wpa3"
        } else if c.is_wpa2() {
            "wpa2"
        } else {
            "open"
        };

        let issues = validate(c).into_iter().map(|i| format!("{i:?}")).collect();

        ShowOutput {
            interface: c.interface().map(str::to_string),
            ssid: c.ssid().map(str::to_string),
            hw_mode: c.hw_mode(),
            channel: c.channel(),
            is_dfs: c.is_dfs_channel(),
            wpa_version: c.wpa(),
            security_mode: security_mode.to_string(),
            pmf: c.pmf(),
            country_code: c.country_code(),
            max_num_sta: c.max_num_sta(),
            issues,
        }
    }
}

/// Effective cipher for a client assoc (CCMP > GCMP > TKIP).
pub fn best_pairwise(c: &HostapdConf) -> Option<String> {
    let suites = c.wpa_pairwise();
    for want in ["CCMP", "GCMP", "TKIP"] {
        if let Some(s) = suites.iter().find(|s| s.contains(want)) {
            return Some(s.clone());
        }
    }
    suites.first().cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONF: &str = "\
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

    #[test]
    fn parses_basic() {
        let c = parse(CONF);
        assert_eq!(c.interface(), Some("wlan0"));
        assert_eq!(c.ssid(), Some("SigmaOS-5G"));
        assert_eq!(c.hw_mode().as_deref(), Some("a"));
        assert_eq!(c.channel(), Some(36));
        assert!(c.ieee80211ac());
        assert_eq!(c.wpa(), Some(2));
        assert!(c.is_wpa2());
        assert!(c.is_wpa3_personal()); // SAE in key_mgmt
        assert!(!c.is_open());
        assert_eq!(c.beacon_int(), Some(100));
        assert_eq!(c.pmf(), Some(2));
    }

    #[test]
    fn wpa3_requires_pmf() {
        let bad = parse("interface=wlan0\nssid=x\nhw_mode=g\nchannel=6\nwpa=2\nwpa_key_mgmt=SAE\nwpa_passphrase=12345678\n");
        let issues = validate(&bad);
        assert!(issues.contains(&HostapdIssue::Wpa3NoPmf));
        let good = parse("interface=wlan0\nssid=x\nhw_mode=g\nchannel=6\nwpa=2\nwpa_key_mgmt=SAE\nieee80211w=1\nwpa_passphrase=12345678\n");
        assert!(!validate(&good).contains(&HostapdIssue::Wpa3NoPmf));
    }

    #[test]
    fn channel_band_check() {
        let c = parse("interface=wlan0\nssid=x\nhw_mode=g\nchannel=36\n");
        assert!(validate(&c).contains(&HostapdIssue::BadChannel {
            channel: 36,
            band: "2.4GHz".into()
        }));
        assert!(!c.is_dfs_channel()); // 36 is not a DFS channel
        let dfs = parse("interface=wlan0\nssid=x\nhw_mode=a\nchannel=52\n");
        assert!(dfs.is_dfs_channel());
    }

    #[test]
    fn open_network() {
        let c = parse("interface=wlan0\nssid=Free\nhw_mode=g\nchannel=1\n");
        assert!(c.is_open());
        assert!(!c.is_wpa2());
        assert!(validate(&c).is_empty());
    }

    #[test]
    fn passphrase_and_tkip() {
        let c = parse("interface=wlan0\nssid=x\nhw_mode=g\nchannel=6\nwpa=2\nwpa_key_mgmt=WPA-PSK\nwpa_pairwise=TKIP\nwpa_passphrase=short\n");
        let issues = validate(&c);
        assert!(issues.contains(&HostapdIssue::BadPassphraseLen { len: 5 }));
        assert!(issues.contains(&HostapdIssue::TkipOnly));
        assert_eq!(best_pairwise(&c).as_deref(), Some("TKIP"));
        let cc = parse("interface=wlan0\nssid=x\nhw_mode=g\nchannel=6\nwpa=2\nwpa_key_mgmt=WPA-PSK\nwpa_pairwise=TKIP CCMP\nwpa_passphrase=longenoughpass\n");
        assert_eq!(best_pairwise(&cc).as_deref(), Some("CCMP"));
    }

    #[test]
    fn missing_required() {
        let c = parse("ssid=x\n");
        let issues = validate(&c);
        assert!(issues.contains(&HostapdIssue::MissingInterface));
        assert!(issues.contains(&HostapdIssue::MissingHwMode));
    }

    #[test]
    fn show_output_from_conf() {
        let c = parse(CONF);
        let out = ShowOutput::from_conf(&c);
        assert_eq!(out.ssid.as_deref(), Some("SigmaOS-5G"));
        assert!(out.issues.is_empty(), "unexpected issues: {:?}", out.issues);
    }

    #[test]
    fn show_output_carries_all_summary_fields() {
        // Arrange & Act
        let out = ShowOutput::from_conf(&parse(CONF));
        // Assert
        assert_eq!(out.interface.as_deref(), Some("wlan0"));
        assert_eq!(out.hw_mode.as_deref(), Some("a"));
        assert_eq!(out.channel, Some(36));
        assert!(!out.is_dfs);
        assert_eq!(out.wpa_version, Some(2));
        assert_eq!(out.security_mode, "wpa2+wpa3");
        assert_eq!(out.pmf, Some(2));
        assert_eq!(out.country_code.as_deref(), Some("US"));
        assert_eq!(out.max_num_sta, Some(64));
        // Open network maps to the neutral vocabulary.
        let open =
            ShowOutput::from_conf(&parse("interface=wlan0\nssid=Free\nhw_mode=g\nchannel=1\n"));
        assert_eq!(open.security_mode, "open");
        assert_eq!(open.wpa_version, None);
    }
}
