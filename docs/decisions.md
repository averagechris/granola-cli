# Decisions

- **Repository shape:** start as a fresh Rust binary crate, not a fork.
- **Executable name:** publish `granola`; keep Cargo package `granola-cli`.
- **Development shell:** use Nix flakes plus direnv. All contributors should be able to run checks from `nix develop`.
- **HTTP client:** use `reqwest` with rustls native roots and system proxy support.
- **Credential storage:** keyring-only persistence. Support a process-local `--api-key` override for one-off use; do not persist secrets in config files.
- **Linux keyring:** Keep Secret Service. Its store still needs zbus 5. When it adopts zbus 6, remove the three standalone-crate maintenance notices from both `deny.toml` and `.cargo/audit.toml` ([migration](https://github.com/z-galaxy/zbus/issues/2043)).
- **OAuth:** do not promise browser OAuth initially. Granola's public API docs only document API keys; the Granola MCP uses browser OAuth but that is not the same as a documented public CLI OAuth flow.
- **Output contract:** table for humans, JSON for agents/scripts. JSON output should be stable and compactable.
- **Pagination:** default to one page unless `--all` is passed; expose `--page-size` and `--cursor` for precise control.
- **Rate limiting:** add client-side retry/backoff for 429 responses and keep default concurrency conservative.
- **Generated API types:** start with hand-written serde models from the small OpenAPI surface; revisit generated types only if the API grows materially.
- **Config:** keep non-secret metadata in a config file; keep secrets in the OS keyring.

## December 2026 dependency review

Refresh the existing cargo-vet imports before accepting any missing versions.
Mozilla covers quinn-udp and the serde_json deltas from 1.0.149; Bytecode
Alliance covers portable-atomic-util. The serde_json exemption is the start
of that audit chain, not the version shipped (1.0.157).

For the remaining updates, the exact-version exemptions record risk acceptance,
not independent source audits. Review checked crates.io checksums, yank status,
upstream release commits and build-script changes. In particular,
[async-executor 1.14.1](https://github.com/smol-rs/async-executor/issues/163)
replaces the 1.14.0 regression, [url and form_urlencoded](https://github.com/servo/rust-url/pull/1188)
share a release commit, and [rusqlite and libsqlite3-sys](https://github.com/rusqlite/rusqlite/pull/2015)
ship together. Jiff uses only its `std` feature. No publisher is trusted for
future releases; re-evaluate new versions against the imported audits.
