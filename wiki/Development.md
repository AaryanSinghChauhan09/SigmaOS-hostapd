# Development Guide

## Prerequisites

- Rust stable (1.74 or later recommended)
- `cargo-audit` for the security audit step

## Build

```sh
cargo build
```

## Test

Run the full test suite (unit, integration, and property-based):

```sh
SIGMAOS_HOSTAPD_BIN=tests/mock_hostapd.sh cargo test
```

The mock backend script (`tests/mock_hostapd.sh`) accepts any arguments,
prints `mock-hostapd ok`, and exits 0. It is used by integration tests that
exercise `run_backend` without a real AP backend installed.

## Lint

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
```

## Security Audit

```sh
cargo audit
```

## CI

GitHub Actions runs `fmt → clippy → build → test → audit` on every push and
pull request to `main`. The `SIGMAOS_HOSTAPD_BIN` environment variable is set
to `tests/mock_hostapd.sh` during CI so integration tests can run without a
real binary present.

## Environment Variables

| Variable | Purpose |
|---|---|
| `SIGMAOS_LOG` | Structured log level (`trace`/`debug`/`info`/`warn`/`error`) |
| `SIGMAOS_HOSTAPD_BIN` | Override binary path; used in CI and tests |

## Coding Conventions

- `#![forbid(unsafe_code)]` at crate root — no unsafe anywhere.
- Use `tracing` macros (`info!`, `warn!`, `error!`) — never `println!` for
  diagnostic output.
- Never reference `wpa_passphrase` or `wpa_psk` in any `tracing` call.
- Match existing naming and formatting; run `cargo fmt` before committing.

## AI-Agent Rules

**Domain:** wireless access-point configuration management — parsing,
validating, and dispatching to the AP backend for SigmaOS. This component
is not a network stack, a supplicant, or an init system; do not import
patterns from those domains.

**Principles in effect**

- `#![forbid(unsafe_code)]` at every crate root.
- Every backend binary call resolves through `SIGMAOS_HOSTAPD_BIN`; tests
  inject `tests/mock_hostapd.sh`, never a real daemon.
- Backend failures surface as typed `BackendError` variants — callers match
  variants instead of parsing strings.
- User-facing output uses SigmaOS identity only; stderr messages are prefixed
  `sigmaos-hostapd: ` and refer to the "access-point backend" in neutral
  language rather than naming the upstream daemon.
- Credential fields (`wpa_passphrase`, `wpa_psk`) are never logged at any
  level and never appear in `show` output.
- Tests follow AAA and FIRST; property tests use `proptest` with 256 cases.
- `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`,
  and `cargo test` must pass before any push.

**Current status and test evidence**

- CLI binary `sigmaos-hostapd` with `validate`, `show [--json]`, `start`,
  `stop`; usage errors exit 2, operational errors exit 1 with a
  `sigmaos-hostapd: ` prefixed stderr line.
- 8 unit tests, 9 integration tests (including four CLI-level exit-code and
  JSON-output cases), 3 property tests at 256 iterations each.
- CI runs `fmt → clippy → build → test → audit` with
  `SIGMAOS_HOSTAPD_BIN=tests/mock_hostapd.sh`.

**Known gaps**

- No cryptographic verification of configuration provenance.
- Channel validation uses fixed band tables; no live regulatory database
  per country code.
- `start`/`stop` dispatch only daemon launch and kill; no runtime status
  polling, interface bring-up, or supervised restart.
- No configuration writer — the component parses and validates only.
- Multi-BSS (`bss=`) sections are not modelled.

**Future guidance for agents**

- When adding a parsed key, add its row to `Config-Reference.md` and a
  unit test; unknown keys already round-trip through `get()`.
- Any new subcommand must define its exit codes up front and emit structured
  `tracing` events rather than ad-hoc prints.
- Property tests are mandatory for new parser or serialisation behaviour.
