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
  `ShowOutput::from_conf`.
- Full CLI binary (`sigmaos-hostapd`) with subcommands: `validate`, `show`,
  `show --json`, `start`, `stop`.
- Structured logging via `tracing`; log level controlled by `SIGMAOS_LOG`.
- Credential fields (`wpa_passphrase`, `wpa_psk`) are never logged at any level.
- 5 integration tests (tasks 6.1–6.5).
- 3 property-based tests via `proptest` (256 iterations each): parse/validate
  never panic, key round-trip holds.
- Mock backend script `tests/mock_hostapd.sh` for CI and integration tests.
- GitHub Actions CI pipeline: `fmt`, `clippy`, `build`, `test`, `audit`.
- `[cross_references]` and `[capabilities]` sections in `COMPONENT.toml`.
- Full wiki under `wiki/`: Home, Architecture, Development, Security, Changelog.

### Changed
- Package name corrected to lowercase kebab-case: `sigmaos-hostapd`.
- Version bumped from `0.1.0` to `0.2.0`.
- `README.md` rewritten with full subcommand reference and env-var table.

---

## [0.1.0] — Initial

- Initial implementation: `hostapd.conf` parser, validator, and backend
  dispatcher.
