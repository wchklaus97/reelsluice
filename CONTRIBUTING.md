# Contributing to ReelSluice

Thank you for your interest in contributing to ReelSluice! This guide covers local development setup, testing expectations, and pull request guidelines.

## Scope & Authorized-Streams-Only Policy

ReelSluice is built for saving **authorized HLS streams (`.m3u8`)** and indexing **local media files** into `ContentManifest` catalogs.

- Pull requests, tests, documentation, and examples must **never** add DRM bypasses, paywall circumvention, credential scraping, or unauthorized third-party stream URLs.
- Use public test streams (such as the Apple Developer or Mux samples documented in [docs/compatibility.md](docs/compatibility.md)) or locally generated FFmpeg clips (see [docs/quickstart.md](docs/quickstart.md)) when testing or writing examples.
- Never commit private cookies, authentication headers, signed URLs, or local account paths.

## Prerequisites

- **Rust** (stable toolchain, 2021 edition; [rustup.rs](https://rustup.rs/)). Note that `desktop/src-tauri` specifies a minimum Rust version of `1.77`.
- **FFmpeg** on `PATH` (for end-to-end capture tests and local runs; e.g. `brew install ffmpeg` on macOS, or `ffmpeg.exe` on Windows). You can also point ReelSluice to a specific binary using the `FFMPEG` environment variable.
- **Desktop app only (`desktop/`)**:
  - Node.js and npm
  - Tauri v2 CLI: `cargo install tauri-cli --version "^2" --locked`
  - Platform Tauri prerequisites (on macOS: Xcode Command Line Tools via `xcode-select --install`)
  - See [desktop/README.md](desktop/README.md) for full desktop setup and build details.

## Repository Structure

- `crates/reelsluice-core/` — Shared Rust library (HLS resolution & FFmpeg capture, loopback reverse proxy, `ContentManifest` schema, file ingest)
- `src/` — CLI (`reelsluice hls | proxy | ingest | mcp`) and stdio MCP server
- `desktop/` — Separate Tauri v2 + React/TypeScript desktop application (`desktop/src-tauri/` is an independent Cargo workspace depending on `crates/reelsluice-core`)
- `docs/` — User guides, compatibility notes, architecture & schema docs, and recorded demos

## Building & Testing

### Rust CLI & Core Workspace

GitHub Actions CI (`.github/workflows/ci.yml`) runs on Ubuntu, macOS, and Windows with `--locked`. Run the same checks locally before opening a PR:

```sh
cargo test --workspace --locked
cargo build --workspace --locked
cargo check --workspace --all-targets --locked
```

If you intentionally add or update dependencies, commit the updated `Cargo.lock` so `--locked` continues to pass.

### Desktop App (`desktop/`)

Because `desktop/src-tauri` is a standalone Cargo workspace, validate desktop changes separately:

```sh
cd desktop
npm ci
npm exec -- tsc --noEmit
npm run build
cargo check --manifest-path src-tauri/Cargo.toml --locked
```

To build and verify the macOS `.app` bundle (which also strips local build paths), run from the repository root:

```sh
./desktop/build-macos.sh
```

## Code Style & Engineering Expectations

- Format Rust code with `cargo fmt` and address warnings from `cargo clippy --workspace --all-targets`. Keep workspace builds warning-free.
- Place reusable capture, proxy, manifest, and ingest logic in `crates/reelsluice-core` so the CLI, MCP server, and desktop app share one implementation.
- Write fast, deterministic, network-free unit tests for new core logic and MCP handlers. `cargo test --workspace --locked` must not require live external streams or internet access.
- Preserve security defaults: keep `proxy` bound to loopback (`127.0.0.1`) by default and avoid logging cookies or signed URLs.
- Keep TypeScript strictly typed (`tsc --noEmit` enforces `strict`, `noUnusedLocals`, and `noUnusedParameters`).

## Documentation & Trilingual Parity

- Keep `README.md`, `README.zh-Hans.md`, and `README.zh-Hant.md` in sync whenever user-facing CLI flags, MCP tools, install steps, or workflows change.
- Note that `index.md` embeds `README.md` for GitHub Pages via Jekyll — avoid introducing raw Jekyll Liquid syntax in `README.md`, and verify relative links work both on GitHub and on the hosted documentation site.
- Add a concise entry under `[Unreleased]` in [CHANGELOG.md](CHANGELOG.md) for notable user-facing changes.

## Pull Request Checklist

Before requesting review, please confirm:

1. `cargo test --workspace --locked` and `cargo build --workspace --locked` pass with zero compiler warnings.
2. Desktop changes pass `npm exec -- tsc --noEmit`, `npm run build`, and `cargo check --manifest-path desktop/src-tauri/Cargo.toml --locked`.
3. `README.md`, `README.zh-Hans.md`, and `README.zh-Hant.md` are updated together if user-facing behavior changed.
4. No unauthorized stream URLs, private cookies, signed URLs, or personal file paths are included in code, tests, or screenshots.
5. Your contribution is your own work and can be licensed under the project's [MIT License](LICENSE).

## Reporting Issues & Security

- Use the [GitHub issue templates](https://github.com/wchklaus97/reelsluice/issues/new/choose) for bug reports and feature requests.
- For security vulnerabilities, **do not** open a public issue — follow [SECURITY.md](SECURITY.md) to submit a private report.
