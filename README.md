# ReelSluice

[![Rust CI](https://github.com/wchklaus97/reelsluice/actions/workflows/ci.yml/badge.svg)](https://github.com/wchklaus97/reelsluice/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Desktop Release](https://img.shields.io/badge/Desktop-v0.1.0-brightgreen.svg)](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0)

English · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

ReelSluice is a local command-line tool for saving authorized HLS streams (`.m3u8`) as MP4 and creating JSON manifests for local media. It includes a Rust library, a loopback proxy, a stdio MCP server, and a macOS desktop app. The documentation website is static. Capture runs on your computer.

## Why ReelSluice

Beyond running raw `ffmpeg`, ReelSluice packages the surrounding workflow:

- **Page-to-playlist resolution:** extracts `.m3u8` URLs from watch-page HTML or downloads direct playlists with FFmpeg.
- **Loopback header-rewriting proxy:** attaches `Referer` and `Cookie` headers on upstream playlist and segment requests while FFmpeg talks only to `127.0.0.1`.
- **Structured `ContentManifest` metadata:** writes JSON sidecars (`content_id`, source URL, file size, provenance, optional series/policy fields) for local media catalogs.
- **MCP server & desktop app:** lets AI agents (`capture_hls`, `proxy_status`, `get_manifest`) or the macOS desktop app run captures and read metadata without loading large video files into chat context.

See [Architecture](docs/architecture.md) for how the Rust core library, CLI, loopback proxy, MCP server, and desktop app fit together, and [ContentManifest Schema](docs/content-manifest.md) for the full JSON reference.

## Desktop app

[Download for Apple silicon](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0) · [Desktop guide](https://wchklaus97.github.io/reelsluice/docs/desktop.html) · [Desktop dev README](desktop/README.md) · [Desktop source](https://github.com/wchklaus97/reelsluice/tree/main/desktop)

## Verified streaming platforms

**2 public streaming sources verified end to end in ReelSluice Desktop.**

| Platform | Verified capture | Recording |
| --- | --- | --- |
| Apple Developer HLS | Bip Bop sample → MP4 + ContentManifest | [Watch Apple capture](https://wchklaus97.github.io/reelsluice/docs/demos.html#apple-demo) |
| Mux-hosted hls.js | Big Buck Bunny sample → MP4 + ContentManifest | [Watch Mux capture](https://wchklaus97.github.io/reelsluice/docs/demos.html#mux-demo) |

The count covers the public samples shown above. The [compatibility guide](https://wchklaus97.github.io/reelsluice/docs/compatibility.html) lists earlier playlist checks and operating system support.

## Watch the workflow demos

[![Play the desktop capture demo](docs/demos/desktop-poster.jpg)](https://wchklaus97.github.io/reelsluice/docs/demos.html#desktop-demo)

[Desktop demo](https://wchklaus97.github.io/reelsluice/docs/demos.html#desktop-demo) · Capture a local HLS stream and save an MP4 and its ContentManifest.

[![Play the MCP manifest lookup demo](docs/demos/mcp-poster.jpg)](https://wchklaus97.github.io/reelsluice/docs/demos.html#mcp-demo)

[MCP demo](https://wchklaus97.github.io/reelsluice/docs/demos.html#mcp-demo) · Use `get_manifest` to read the metadata from that same capture.

## Install

Install stable [Rust](https://www.rust-lang.org/tools/install) and [FFmpeg](https://ffmpeg.org/download.html). On macOS, Homebrew users can run `brew install ffmpeg`. On Windows, install the required Rust toolchain and make sure `ffmpeg.exe` is on PATH.

```sh
git clone https://github.com/wchklaus97/reelsluice.git
cd reelsluice
cargo install --locked --path .
reelsluice --help
ffmpeg -version
```

If your shell cannot find the executable, add Cargo's bin directory to PATH. It is usually `~/.cargo/bin` on macOS/Linux and `%USERPROFILE%\.cargo\bin` on Windows.

## CLI commands and key flags

| Command | Purpose | Key flags |
| --- | --- | --- |
| `reelsluice hls <url>` | Resolve a watch page or `.m3u8` URL and save MP4 | `-o, --output <path>` (default `downloads/open_hls.mp4`), `--referer <url>`, `--cookie <value>`, `--resolve-only`, `--via-proxy`, `--proxy-bind <addr>` (default `127.0.0.1:3033`) |
| `reelsluice proxy` | Run a standalone loopback HLS reverse proxy | `--bind <addr>` (default `127.0.0.1:3033`), `--referer <url>`, `--cookie <value>` |
| `reelsluice ingest` | Write a `ContentManifest` JSON from a local video file | `--from-file <path>` (required), `-o, --output <path>`, `--source-url <url>`, `--referer <url>`, `--capture-method <name>` (default `file_ingest`), `--title <text>`, `--series-id <id>`, `--episode-num <n>`, `--policy-license <license>` |
| `reelsluice mcp` | Start the JSON-RPC 2.0 MCP server over stdio | `--stdio` (required) |

## Capture and index media

Replace the example URL with an HLS playlist you have permission to save. You can also supply a page containing an HLS URL in its HTML.

```sh
reelsluice hls "https://example.com/master.m3u8" --resolve-only
reelsluice hls "https://example.com/master.m3u8" -o downloads/video.mp4
reelsluice ingest --from-file downloads/video.mp4
```

The last command writes `downloads/video.content-manifest.json` beside the video. It records information such as the local path, file size, and provenance. Inspect the manifest before sharing it because it can include local paths and source URLs. If a browser extension or another downloader has already saved the file, start with `ingest` and point it to that file.

### Example ContentManifest

```json
{
  "content_id": "ingest-550e8400-e29b-41d4-a716-446655440000",
  "created_at": "2026-12-05T12:00:00Z",
  "source": {
    "url": "https://example.com/watch/123",
    "capture_method": "file_ingest",
    "referer": "https://example.com/"
  },
  "assets": {
    "video": {
      "uri": "/path/to/downloads/video.mp4",
      "bytes": 12582912
    }
  },
  "provenance": {
    "worker_version": "reelsluice-core 0.1.1",
    "completed_at": "2026-12-05T12:00:00Z"
  }
}
```

Use `--referer` when an authorized source requires its page URL. To use the built-in loopback proxy during capture, add `--via-proxy`. To start a standalone proxy, run `reelsluice proxy --bind 127.0.0.1:3033`. Keep the proxy on loopback and avoid putting credentials or signed URLs in shared logs or shell history. See the full [ContentManifest schema](docs/content-manifest.md) for all fields and catalog lookup rules.

## Connect an MCP client

Configure a stdio MCP server with the absolute path to `reelsluice` (or `reelsluice.exe`) as the command and `["mcp", "--stdio"]` as the arguments:

```json
{
  "mcpServers": {
    "reelsluice": {
      "command": "/path/to/reelsluice",
      "args": ["mcp", "--stdio"]
    }
  }
}
```

| Tool | Arguments | Purpose |
| --- | --- | --- |
| `capture_hls` | `url` (required), `referer?`, `output?`, `resolve_only?` | Resolve an `.m3u8` URL or download an authorized HLS stream to MP4. |
| `proxy_status` | `bind?` (default `127.0.0.1:3033`) | Check whether the local HLS rewrite proxy is reachable. |
| `get_manifest` | `catalog_root` (required), `content_id?`, `asset_id?` | Read a matching row from `meta/manifest.jsonl` or `<content_id>.content-manifest.json`. |

`get_manifest` can read an existing catalog's `meta/manifest.jsonl` by ID. For a standalone ContentManifest, store the file as `<content_id>.content-manifest.json` inside the directory passed as `catalog_root` and pass the ID emitted by `ingest`.

## Troubleshooting & FAQ

- **FFmpeg not found on PATH:** Install FFmpeg (`brew install ffmpeg` on macOS, your distro package manager on Linux, or place `ffmpeg.exe` on `PATH` on Windows), or point ReelSluice to a specific binary with `FFMPEG=/path/to/ffmpeg`.
- **CDN returns HTTP 403 or drops headers:** Pass `--referer <page-url>` (and `--cookie` if an authorized session requires it). If the CDN rejects direct FFmpeg requests across redirects or segments, add `--via-proxy` so the local loopback proxy attaches headers on every upstream playlist and segment request.
- **macOS Gatekeeper blocks the desktop `.dmg` preview:** The `desktop-v0.1.0` Apple silicon build is ad-hoc signed without Apple notarization. After dragging `ReelSluice.app` to Applications, open **System Settings → Privacy & Security** and click **Open Anyway** (or right-click **ReelSluice.app** and choose **Open**).
- **`get_manifest` cannot find a standalone manifest:** By default, `reelsluice ingest --from-file downloads/video.mp4` writes `downloads/video.content-manifest.json` (using the video filename stem). Standalone `get_manifest` lookups look for `<catalog_root>/<content_id>.content-manifest.json` (or a matching row in `<catalog_root>/meta/manifest.jsonl`). Copy or save the sidecar with `-o` using the `content_id` printed by `ingest`.

## Repository layout

- `crates/reelsluice-core/` — Rust core library (`hls`, `proxy`, `ingest`, `content_manifest`, `page`, `fetch`)
- `src/` — CLI (`reelsluice hls|proxy|ingest|mcp`) and stdio MCP server
- `desktop/` — Tauri v2 + React/TypeScript desktop app (`Downloads`, `Library`, `Proxy`, `Agents`, `Settings`); see [desktop/README.md](desktop/README.md)
- `docs/` — [Architecture](docs/architecture.md), [ContentManifest schema](docs/content-manifest.md), [local walkthrough](docs/quickstart.md), [desktop guide](https://wchklaus97.github.io/reelsluice/docs/desktop.html), [compatibility notes](https://wchklaus97.github.io/reelsluice/docs/compatibility.html), and [recorded demos](https://wchklaus97.github.io/reelsluice/docs/demos.html)

## Documentation & community

- [Architecture](docs/architecture.md) · [ContentManifest Schema](docs/content-manifest.md) · [Local Walkthrough](docs/quickstart.md)
- [Contributing](CONTRIBUTING.md) · [Security Policy](SECURITY.md) · [Changelog](CHANGELOG.md) · [License (MIT)](LICENSE)

FFmpeg is installed separately.
