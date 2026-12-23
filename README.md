# SigmaOS-hostapd

Wireless AP management component for SigmaOS. Parses and validates AP
configuration files, manages the AP backend process, and exposes a small CLI
for scripting and system integration.

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```

Set `SIGMAOS_HOSTAPD_BIN` to point tests at a mock binary:

```sh
SIGMAOS_HOSTAPD_BIN=tests/mock_hostapd.sh cargo test
```

## CLI Reference

```
sigmaos-hostapd <subcommand> [args]
```

| Subcommand | Arguments | Description |
|---|---|---|
| `validate` | `<config-file>` | Parse and validate the config. Prints `[ISSUE_TYPE] …` for each finding; exits 0 when clean, 1 when issues are found. |
| `show` | `<config-file>` | Print a human-readable config summary. |
| `show --json` | `<config-file>` | Print the same summary as pretty-printed JSON. |
| `start` | `<config-file>` | Start the AP backend in daemon mode (`-B`). |
| `stop` | _(none)_ | Stop the running AP backend (`-k`). |

Unknown subcommands print usage to stderr and exit 2.

## Environment Variables

| Variable | Default | Description |
|---|---|---|
| `SIGMAOS_LOG` | `warn` | Log level: `trace`, `debug`, `info`, `warn`, or `error`. Structured logs go to stderr via `tracing`. |
| `SIGMAOS_HOSTAPD_BIN` | _(PATH lookup)_ | Absolute path to the AP backend binary. When set, the standard PATH / sbin search is skipped. |

## Security

**No credentials are ever logged.** The fields `wpa_passphrase` and `wpa_psk`
are present in the parsed config struct but are explicitly excluded from all
`tracing` calls at every log level. This is a hard requirement enforced by code
review; do not add log statements that reference these fields.

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO)
- [SigmaOS-config-system](https://github.com/AaryanSinghChauhan09/SigmaOS-config-system) — SigmaOS declarative configuration system
