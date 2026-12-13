# Architecture

## Crate Layout

```
sigmaos-hostapd/
├── src/
│   ├── lib.rs        — public library: BackendError, find_backend, run_backend
│   └── hostapd.rs    — HostapdConf parser, validator, ShowOutput
│   └── main.rs       — CLI binary (validate / show / start / stop)
├── tests/
│   ├── integration.rs     — integration tests (6.1–6.5)
│   ├── prop_tests.rs      — property-based tests (P1–P3)
│   ├── mock_hostapd.sh    — mock backend for tests
│   └── integration_test.rs — legacy link test
└── wiki/
```

## Module Responsibilities

### `src/lib.rs`

Provides `find_backend` and `run_backend`. `find_backend` searches
`SIGMAOS_HOSTAPD_BIN` (if set and exists), then PATH and common sbin
directories. `run_backend` maps exit codes to typed errors via `BackendError`.

### `src/hostapd.rs`

`parse(text)` turns raw config text into a `HostapdConf` key-value map.
`validate(conf)` checks for missing required fields, invalid channels, bad
passphrases, and security mismatches. `ShowOutput::from_conf` builds a
serialisable summary suitable for CLI output or JSON export.

### `src/main.rs`

Dispatches CLI subcommands. Initialises structured logging from `SIGMAOS_LOG`
before any work starts. Never passes credential fields to any log call.

## Data Flow

```
config file
    │
    ▼
 parse()          ──► HostapdConf
    │
    ├─► validate()   ──► Vec<HostapdIssue>   ──► CLI exit code
    └─► ShowOutput::from_conf()  ──► stdout (text or JSON)

SIGMAOS_HOSTAPD_BIN or PATH
    │
    ▼
run_backend()   ──► Ok(()) or BackendError
```

## Error Model

`BackendError` has three variants:

| Variant | Meaning |
|---|---|
| `NotFound(String)` | Binary could not be located |
| `Io(io::Error)` | OS error while spawning or waiting |
| `Failed { code: i32 }` | Process exited with non-zero code |
