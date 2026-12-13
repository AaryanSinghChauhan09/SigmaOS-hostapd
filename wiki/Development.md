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
