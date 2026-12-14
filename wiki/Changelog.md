# Changelog (Wiki Mirror)

This page mirrors the highlights from [CHANGELOG.md](../CHANGELOG.md).
See that file for the authoritative, machine-readable version.

This project uses a **rolling-release** model: changes land on `main` as soon
as CI is green; there are no release tags.

---

## 0.2.0 — Current

**New features**

- CLI binary with five subcommands: `validate`, `show`, `show --json`,
  `start`, `stop`.
- Structured logging (`tracing`), controlled by `SIGMAOS_LOG`.
- `BackendError` typed error enum replaces the previous untyped return.
- `SIGMAOS_HOSTAPD_BIN` environment variable for binary path override.
- `ShowOutput` struct with JSON serialisation, carrying the full summary
  field set (`interface`, `ssid`, `hw_mode`, `channel`, `is_dfs`,
  `wpa_version`, `security_mode` as `open`/`wpa2`/`wpa3`/`wpa2+wpa3`,
  `pmf`, `country_code`, `max_num_sta`, `issues`).
- Property-based tests (256 iterations) covering parse/validate stability and
  key round-trip correctness.
- Integration tests include CLI-level cases: `validate` exit codes 0/1 with the
  `Wpa3NoPmf` line, `show --json` field completeness, and exit 2 on unknown
  subcommands. Env-var mutations are serialised so the suite is deterministic.
- Wiki pages include `Config-Reference.md`; `Development.md` carries the
  AI-agent rules for this component's domain.
- CLI errors print `sigmaos-hostapd: <message>` on stderr; user-facing strings
  refer to the access-point backend in neutral language.
- Full CI pipeline on GitHub Actions.

**Breaking changes**

- `run_backend` signature changed: returns `Result<(), BackendError>` instead
  of `io::Result<Option<ExitStatus>>`. Callers must be updated.
- Package name changed from `SigmaOS-hostapd` to `sigmaos-hostapd`.

---

## 0.1.0 — Initial

Initial implementation: configuration parser, validator, and backend
dispatcher.
