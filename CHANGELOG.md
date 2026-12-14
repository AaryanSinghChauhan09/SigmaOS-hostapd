# Changelog

All notable changes to this project are documented in this file.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

This project uses a **rolling-release** model: changes land on `main` as soon
as CI is green; there are no release tags.

---

## [0.2.0] — Unreleased

### Added
- `BackendError` enum (`NotFound`, `Io`, `Failed`) via `thiserror`.
- `SIGMAOS_HOSTAPD_BIN` environment variable overrides the backend binary path.
- `run_backend` now returns `Result<(), BackendError>` instead of
  `io::Result<Option<ExitStatus>>`.
- `ShowOutput` struct with `serde::Serialize`; derived from a parsed config via
  `ShowOutput::from_conf`. Carries the full summary field set — `interface`,
  `ssid`, `hw_mode`, `channel`, `is_dfs`, `wpa_version`, `security_mode`
  (`open`/`wpa2`/`wpa3`/`wpa2+wpa3`), `pmf`, `country_code`, `max_num_sta`,
  and `issues`.
- Full CLI binary (`sigmaos-hostapd`) with subcommands: `validate`, `show`,
  `show --json`, `start`, `stop`. Operational errors print a
  `sigmaos-hostapd: <message>` line on stderr; usage errors exit 2.
  User-facing strings refer to the access-point backend in neutral language.
- Structured logging via `tracing`; log level controlled by `SIGMAOS_LOG`.
- Credential fields (`wpa_passphrase`, `wpa_psk`) are never logged at any level.
- 5 integration tests (tasks 6.1–6.5), plus four CLI-level cases asserting
  `validate` exit codes 0/1 with the `Wpa3NoPmf` line, `show --json` field
  completeness, and exit 2 on unknown subcommands.
- 3 property-based tests via `proptest` (256 iterations each): parse/validate
  never panic, key round-trip holds.
- Mock backend script `tests/mock_hostapd.sh` for CI and integration tests;
  env-var mutations in tests are serialised to keep the suite deterministic.
- GitHub Actions CI pipeline: `fmt`, `clippy`, `build`, `test`, `audit`.
- `[cross_references]` and `[capabilities]` sections in `COMPONENT.toml`.
- Full wiki under `wiki/`: Home, Architecture, Config-Reference, Development,
  Security, Changelog. Development carries the AI-agent rules for this
  component's domain.

### Changed
- Package name corrected to lowercase kebab-case: `sigmaos-hostapd`.
- Version bumped from `0.1.0` to `0.2.0`.
- `README.md` rewritten with full subcommand reference and env-var table.

---

## [0.1.0] — Initial

- Initial implementation: `hostapd.conf` parser, validator, and backend
  dispatcher.
