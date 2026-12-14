# Config Reference

Every `key=value` line in an AP configuration file is parsed into a
lowercased key map; unknown keys are preserved and retrievable through
`HostapdConf::get`. The table below lists the keys the model understands
explicitly, their types, and the validation rules applied to each.

## Parsed keys

| Key | Type | Accessor | Notes |
|---|---|---|---|
| `interface` | string | `interface()` | Required; `MissingInterface` when absent. |
| `ssid` | string | `ssid()` | Required; `MissingSsid` when absent; `SsidTooLong` when longer than 32 bytes. |
| `ssid2` | string | `ssid2()` | Virtual AP SSID; no validation. |
| `bridge` | string | `bridge()` | Bridged interface; no validation. |
| `hw_mode` | string | `hw_mode()` | Normalised lowercase; `MissingHwMode` when absent. |
| `channel` | u32 | `channel()` | Band-checked: 1–14 on 2.4 GHz (`b`/`g`), 36–165 on 5 GHz (`a`/`ad`); otherwise `BadChannel`. |
| `ieee80211n` / `ieee80211ac` / `ieee80211ax` | bool | `ieee80211n()` etc. | Truthy values: `1`, `yes`, `true`, `on`. |
| `vht_oper_chwidth` | u32 | `vht_oper_chwidth()` | VHT operating channel width. |
| `ht_capab` | list | `ht_capab()` | Whitespace-separated capability tokens. |
| `wpa` | u32 | `wpa()` | WPA version flags; `1` or `2` enables security checks. |
| `wpa_key_mgmt` | list | `wpa_key_mgmt()` | `SAE` implies WPA3-Personal; any `PSK` entry implies WPA2. |
| `wpa_pairwise` / `rsn_pairwise` | list | `wpa_pairwise()` / `rsn_pairwise()` | TKIP-only selections raise `TkipOnly`. |
| `wpa_passphrase` | string | `wpa_passphrase()` | Credential — never logged; length must be 8–63 (`BadPassphraseLen`). |
| `wpa_psk` | string | `wpa_psk()` | Credential — never logged; accepted as an alternative to a passphrase. |
| `ieee80211w` | u32 | `pmf()` | PMF mode 0/1/2; WPA3 (`SAE`) requires 1 or 2 (`Wpa3NoPmf`). |
| `country_code` | string | `country_code()` | Regulatory domain; surfaced by `show`. |
| `max_num_sta` | u32 | `max_num_sta()` | Station cap; surfaced by `show`. |
| `beacon_int` | u32 | `beacon_int()` | Beacon interval in TU. |
| `dtim_period` | u32 | `dtim_period()` | DTIM period. |
| `wps_state` | u32 | `wps_state()` | WPS enablement. |
| `vlan_bridge` | string | `vlan_bridge()` | VLAN bridge name. |
| `airtime_mode` | string | `airtime_mode()` | Airtime-fairness mode. |

## Validation rules

Validation runs over the parsed map and returns a `Vec<HostapdIssue>`:

1. `MissingInterface` — no `interface` key.
2. `MissingSsid` — no `ssid` key.
3. `SsidTooLong { len }` — SSID exceeds 32 bytes.
4. `MissingHwMode` — no `hw_mode` key.
5. `BadChannel { channel, band }` — channel outside the band's legal range.
6. DFS channels (5 GHz 52–144) are flagged by `is_dfs_channel()`; enabling
   one without regulatory support is an operator concern, not a parse error.
7. `WpaNoCredentials` — WPA/SAE key management enabled without a passphrase
   or PSK.
8. `BadPassphraseLen { len }` — passphrase outside 8–63 characters.
9. `Wpa3NoPmf` — `SAE` present without `ieee80211w=1|2`.
10. `TkipOnly` — pairwise suites contain TKIP and no stronger cipher.

## Credential policy

`wpa_passphrase` and `wpa_psk` are parsed and used for validation only.
They are never emitted to logs at any level and never appear in `show`
or `show --json` output.
