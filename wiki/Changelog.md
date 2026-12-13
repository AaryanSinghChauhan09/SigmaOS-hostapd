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
- `ShowOutput` struct with JSON serialisation.
- Property-based tests (256 iterations) covering parse/validate stability and
  key round-trip correctness.
- Full CI pipeline on GitHub Actions.

**Breaking changes**

- `run_backend` signature changed: returns `Result<(), BackendError>` instead
  of `io::Result<Option<ExitStatus>>`. Callers must be updated.
- Package name changed from `SigmaOS-hostapd` to `sigmaos-hostapd`.

---

## 0.1.0 — Initial

Initial implementation: configuration parser, validator, and backend
dispatcher.
