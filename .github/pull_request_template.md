## Summary

<!-- Briefly describe what this PR changes and why. Link related issues (e.g. Closes #12). -->

## Component(s)

- [ ] CLI (`src/main.rs`)
- [ ] MCP server (`src/mcp.rs`)
- [ ] Core library (`crates/reelsluice-core/`)
- [ ] Desktop app (`desktop/`)
- [ ] Documentation / community files

## Verification

<!-- Describe the commands or manual checks you ran. -->

- [ ] `cargo test --workspace --locked`
- [ ] `cargo build --workspace --locked`
- [ ] Desktop checks (if `desktop/` changed): `npm exec -- tsc --noEmit`, `npm run build`, and `cargo check --manifest-path desktop/src-tauri/Cargo.toml --locked`

## Checklist

- [ ] Builds cleanly with zero compiler warnings
- [ ] `README.md`, `README.zh-Hans.md`, and `README.zh-Hant.md` are updated in sync (if user-facing behavior changed)
- [ ] `CHANGELOG.md` updated under `[Unreleased]` (for notable user-facing changes)
- [ ] Respects the authorized-streams-only policy and includes no private cookies, signed URLs, credentials, or local account paths
