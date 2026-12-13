# Security

## Credential Handling

The parsed configuration may contain sensitive fields such as `wpa_passphrase`
and `wpa_psk`. These are **never** passed to any `tracing` call at any log
level — not even `trace`. This is a hard rule enforced during code review.

If you need to inspect a parsed credential value in a test, use a direct
assertion on the struct field inside a `#[cfg(test)]` block; do not add a log
call.

## No Unsafe Code

The crate uses `#![forbid(unsafe_code)]` at the root. All contributors must
keep this attribute in place and must not use `unsafe` blocks, even via
transitive proc-macro expansion.

## Attack Surface

This component:

- Reads a configuration file from the local filesystem (path supplied by the
  caller — validate the path at the calling layer).
- Spawns one external binary whose location is controlled by
  `SIGMAOS_HOSTAPD_BIN` or a PATH search. Ensure the binary at that path is
  trusted before starting the component.
- Does not open network sockets, serve HTTP, or accept remote input.
- Does not store secrets to disk or any persistent store.

## Dependency Audits

Run `cargo audit` to check for known vulnerabilities in transitive
dependencies. CI runs this step on every push.

## Reporting Vulnerabilities

Follow the process described in [SECURITY.md](../SECURITY.md) in the
repository root.
