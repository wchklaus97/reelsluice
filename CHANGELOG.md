# Changelog

All notable changes to ReelSluice are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- End-to-end platform compatibility guide ([docs/compatibility.md](docs/compatibility.md)) and recorded workflow demos ([docs/demos.md](docs/demos.md)) covering desktop capture, MCP `get_manifest` lookup, Apple Developer HLS, and Mux-hosted `hls.js` streams.
- Architecture and `ContentManifest` schema documentation (`docs/architecture.md`, `docs/content-manifest.md`).
- Open-source project governance and contributor documentation: [CONTRIBUTING.md](CONTRIBUTING.md), [SECURITY.md](SECURITY.md), [CHANGELOG.md](CHANGELOG.md), [desktop/README.md](desktop/README.md), GitHub issue templates, and pull request template.
- Offline unit tests for `reelsluice-core` and the stdio MCP server.

### Changed

- Clarified project value proposition, CLI command reference, `ContentManifest` example and schema details, MCP configuration, troubleshooting/FAQ, and macOS Gatekeeper launch steps across [README.md](README.md), [README.zh-Hans.md](README.zh-Hans.md), [README.zh-Hant.md](README.zh-Hant.md), and [docs/desktop.md](docs/desktop.md).
- Updated `desktop/build-macos.sh` to remap Rust build paths and verify that local account and checkout paths are excluded from release binaries.
- Enriched Cargo package metadata and cleaned up CLI help strings and compiler warnings across the Rust workspace.

## [desktop-v0.1.0] - 2026-12-06

### Added

- Open-sourced the ReelSluice Desktop application (`desktop/`, `reelsluice-desktop` `0.1.0`) built with Tauri v2, React, TypeScript, and Vite:
  - **Downloads** queue for authorized HLS playlist and page captures.
  - **Library** view for browsing generated `ContentManifest` JSON files.
  - **Proxy** view for starting and stopping the local loopback HLS proxy.
  - **Agents** view for copying bundled CLI configuration for stdio MCP clients.
  - **Settings** view for download/manifest directories, automatic manifest generation, theme, and interface language (`en`, `zh-Hans`, `yue-HK`).
- Added macOS app bundle build script (`desktop/build-macos.sh`) and desktop usage guide ([docs/desktop.md](docs/desktop.md)).

## [0.1.1] - 2026-12-06

### Added

- Initial open-source release (originally initialized as Open HLS and renamed to ReelSluice):
  - `reelsluice-core` Rust library (`hls`, `proxy`, `ingest`, `content_manifest`, `page`, `fetch`).
  - `reelsluice` CLI with `hls`, `proxy`, `ingest`, and `mcp --stdio` subcommands.
  - Page-to-`.m3u8` URL extraction and FFmpeg-backed HLS-to-MP4 download, with optional loopback header-rewriting reverse proxy (`--via-proxy`).
  - `ContentManifest` JSON generation from local media files (`ingest`) and catalog lookup (`get_manifest`).
  - Stdio MCP server exposing `capture_hls`, `proxy_status`, and `get_manifest`.
  - Cross-platform Rust CI workflow (Ubuntu, macOS, Windows), trilingual READMEs, and local quickstart walkthrough ([docs/quickstart.md](docs/quickstart.md)).

### Fixed

- Fixed hosted GitHub Pages guide navigation links and refreshed a yanked dependency in `Cargo.lock`.

[Unreleased]: https://github.com/wchklaus97/reelsluice/compare/desktop-v0.1.0...HEAD
[desktop-v0.1.0]: https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0
[0.1.1]: https://github.com/wchklaus97/reelsluice/commits/83dcab1
