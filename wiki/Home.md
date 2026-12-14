# SigmaOS Wireless AP Component — Wiki

Welcome to the wiki for the SigmaOS wireless AP management component.

## Pages

- [Architecture](Architecture.md) — crate layout, module responsibilities, data flow
- [Config Reference](Config-Reference.md) — every parsed key, its type, and validation rules
- [Development](Development.md) — how to build, test, and contribute
- [Security](Security.md) — credential handling, logging policy, attack surface
- [Changelog](Changelog.md) — version history

## Quick Start

```sh
# Validate a configuration file
sigmaos-hostapd validate /etc/sigma/ap.conf

# Show a human-readable summary
sigmaos-hostapd show /etc/sigma/ap.conf

# Show as JSON (pipe-friendly)
sigmaos-hostapd show --json /etc/sigma/ap.conf

# Start the AP backend
sigmaos-hostapd start /etc/sigma/ap.conf

# Stop the AP backend
sigmaos-hostapd stop
```

## Component Identity

| Field | Value |
|---|---|
| Name | `sigmaos-hostapd` |
| Tier | 2 |
| Language | Rust |
| Version | 0.2.0 |
| Stability | Beta |
