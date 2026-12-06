---
layout: default
title: ReelSluice Architecture
---

# ReelSluice Architecture

[ReelSluice home](https://wchklaus97.github.io/reelsluice/) · [ContentManifest schema](content-manifest.md) · [Desktop guide](desktop.md) · [Local walkthrough](quickstart.md)

ReelSluice runs entirely on your local machine. Its Rust core library (`reelsluice-core`) powers both the `reelsluice` CLI (including its stdio MCP server and loopback HTTP proxy) and the Tauri v2 desktop application.

## System overview

```text
                       Authorized Stream Source
               (watch page HTML or direct .m3u8 playlist)
                                   │
                                   ▼
 ┌───────────────────────────────────────────────────────────────────┐
 │                       reelsluice-core                             │
 │                                                                   │
 │  hls::resolve     ──► extracts .m3u8 URL from watch-page HTML     │
 │  hls::ffmpeg      ──► invokes local FFmpeg (-c copy) to write MP4 │
 │  proxy (Axum)     ──► 127.0.0.1 header-rewriting HLS proxy        │
 │  ingest           ──► stats local file -> ContentManifest         │
 │  content_manifest ──► ContentManifest schema & JSON read/write    │
 │  page / fetch     ──► async page discovery & HTTP header helpers  │
 └──────────────┬──────────────────────────┬─────────────────────────┘
                │                          │
      ┌─────────▼─────────┐      ┌─────────▼──────────────┐
      │   reelsluice CLI  │      │   ReelSluice Desktop   │
      │      (src/)       │      │       (desktop/)       │
      │                   │      │                        │
      │ • hls             │      │  Tauri v2 Rust backend │
      │ • proxy           │      │  + React/TS frontend   │
      │ • ingest          │      │                        │
      │ • mcp --stdio ◄───┼──┐   │  Downloads · Library   │
      └─────────┬─────────┘  │   │  Proxy · Agents        │
                │            │   │  Settings              │
                ▼            │   └─────────┬──────────────┘
       Local Disk Outputs    │             │
   • MP4 video files         │             │
   • *.content-manifest.json │             ▼
   • meta/manifest.jsonl     │   Spawns bundled `reelsluice proxy`
                             │   & exposes CLI path for MCP clients
                             │
                    ┌────────┴────────┐
                    │   MCP Clients   │
                    │ (Cursor, etc.)  │
                    │                 │
                    │ • capture_hls   │
                    │ • proxy_status  │
                    │ • get_manifest  │
                    └─────────────────┘
```

## Components

### 1. Core library (`crates/reelsluice-core/`)

`reelsluice-core` is a reusable Rust library organized into six modules:

| Module | Responsibility |
| --- | --- |
| `hls` (`hls/resolve.rs`, `hls/ffmpeg.rs`) | Detects direct `.m3u8` URLs vs. watch pages, extracts `.m3u8` links from HTML, locates `ffmpeg` (via `FFMPEG` env var or `PATH`), and runs FFmpeg stream copy (`-c copy -bsf:a aac_adtstoasc`) with progress, cancellation, stall/timeout watchdogs, and staging for external `/Volumes/` paths. |
| `proxy` (`proxy.rs`) | Axum HTTP server bound to loopback (`127.0.0.1` by default). Fetches upstream playlists and segments with configured `User-Agent`, `Referer`, and `Cookie` headers, parses playlists with `m3u8-rs`, and rewrites variant and segment URLs so downstream clients talk only to localhost. |
| `ingest` (`ingest.rs`) | Builds a `ContentManifest` from an existing local video file (`ingest_from_file`) and resolves manifest lookups across JSONL catalogs or standalone manifest files (`find_manifest_entry`). |
| `content_manifest` (`content_manifest.rs`) | Defines the `ContentManifest` data model (`ContentSource`, `ContentAssets`, `VideoAsset`, `ImageAssetRef`, `ContentProvenance`, `ContentSeries`, `ContentPolicy`) and handles JSON serialization/deserialization. |
| `page` (`page.rs`) | Async HTML playlist discovery (`discover_m3u8_from_page`), including inline `data:application/x-mpegURL` base64 manifest decoding (`manifest_from_data_uri`). |
| `fetch` (`fetch.rs`) | Async `reqwest` HTTP helper (`FetchContext`) that constructs `User-Agent`, `Referer`, and `Origin` headers for upstream requests. |

### 2. CLI binary (`src/main.rs`)

The `reelsluice` binary wraps `reelsluice-core` into four subcommands:

- **`reelsluice hls`**: Resolves a watch page or direct `.m3u8` URL and downloads it to MP4 using FFmpeg. When given a watch page and no `--referer`, it automatically uses the page URL as `Referer` (and derives `Origin`). Supports `--resolve-only` to print the playlist URL without downloading, and `--via-proxy` to route FFmpeg through an ephemeral loopback proxy.
- **`reelsluice proxy`**: Starts a standalone loopback HLS reverse proxy (`http://127.0.0.1:3033` by default) with optional `--referer` and `--cookie` headers.
- **`reelsluice ingest`**: Indexes any local video file (captured by ReelSluice or saved by another authorized tool) into a structured `ContentManifest` JSON sidecar and prints the generated `content_id` and JSON to stdout.
- **`reelsluice mcp --stdio`**: Starts the local JSON-RPC 2.0 MCP server over standard input and output.

### 3. Loopback header-rewriting proxy

Some authorized HLS hosts enforce strict `Referer`, `Origin`, or `Cookie` checks on every variant playlist and media segment, or reject FFmpeg's header forwarding across redirects. ReelSluice's loopback proxy solves this by splitting transport responsibilities:

```text
FFmpeg / Local Player
   │
   │  GET http://127.0.0.1:3033/playlist.m3u8?url=<encoded-origin-m3u8>
   ▼
ReelSluice Proxy (127.0.0.1:3033)
   │  1. Fetches upstream .m3u8 with User-Agent, Referer, Cookie
   │  2. Rewrites master variants -> /playlist.m3u8?url=<encoded-variant>
   │  3. Rewrites media segments  -> /seg/s.<ext>?u=<encoded-segment>
   ▼
FFmpeg fetches rewritten segments from http://127.0.0.1:3033/seg/s.ts?u=...
   │
   ▼
ReelSluice Proxy fetches upstream segment bytes with headers and streams back
```

Key design details:
- **Loopback by default**: Both `reelsluice proxy` and `reelsluice hls --via-proxy` default to `127.0.0.1:3033`. The desktop app enforces loopback-only addresses (`127.0.0.1` / `::1`) before starting the proxy.
- **No credential forwarding to FFmpeg**: When running `reelsluice hls --via-proxy`, headers are attached server-side by the proxy while FFmpeg receives an empty header context and connects only to localhost.
- **Extension preservation**: Segment proxy URLs preserve known extensions (`ts`, `m4s`, `mp4`, `aac`, `m3u8`, `key`, falling back to `ts`) so FFmpeg's demuxer recognizes segment formats reliably.

### 4. `ContentManifest` catalogs

Instead of passing large video binaries between tools or AI prompts, ReelSluice writes compact JSON metadata files (`ContentManifest`).

- **Standalone sidecars**: `reelsluice ingest --from-file downloads/video.mp4` writes `downloads/video.content-manifest.json` alongside the video by default (or to `-o <path>`).
- **Catalog lookup**: `find_manifest_entry` checks `<catalog_root>/meta/manifest.jsonl` first (matching `content_id` or `asset_id`), and otherwise looks for `<catalog_root>/<content_id>.content-manifest.json` or `<catalog_root>/<content_id>.json`.

See the [ContentManifest schema reference](content-manifest.md) for every field and lookup rule.

### 5. MCP stdio server (`src/mcp.rs`)

`reelsluice mcp --stdio` implements a line-delimited JSON-RPC 2.0 Model Context Protocol server (`protocolVersion: "2024-11-05"`) exposing three tools:

- **`capture_hls`**: Resolves a watch page or `.m3u8` URL and optionally downloads it to MP4 via `reelsluice_core::hls`.
- **`proxy_status`**: Checks TCP reachability (800 ms timeout) on the local proxy bind address (default `127.0.0.1:3033`).
- **`get_manifest`**: Queries `reelsluice_core::ingest::find_manifest_entry` against a `catalog_root` directory and returns the formatted JSON entry.

Because the server runs over stdio as a child process of the MCP client (such as Cursor), no network port is opened for MCP itself, and AI agents receive concise JSON metadata instead of binary media.

### 6. Tauri v2 desktop app (`desktop/`)

ReelSluice Desktop combines a React + TypeScript UI (`desktop/ui/`) with a Tauri v2 Rust backend (`desktop/src-tauri/`):

- **Downloads**: Runs `reelsluice_core::hls::resolve_playlist_url` and `hls_to_mp4_with_progress` directly in Rust background tasks via `DownloadJobManager`, streaming `download-jobs` progress events to the UI and supporting cancellation. When automatic manifest generation is enabled, completed downloads call `reelsluice_core::ingest::ingest_from_file` with `capture_method: "hls"`.
- **Library**: Scans the configured manifest directory (and one level of subdirectories) for `.json` files and restricts file reads to canonical paths inside the configured manifest or download directories.
- **Proxy**: Manages a child `reelsluice proxy` subprocess bound strictly to a loopback address.
- **Agents**: Surfaces the bundled `reelsluice` CLI path so users can paste ready-to-use stdio MCP configuration into their AI client.
- **Settings**: Stores download directory, manifest scan directory, auto-ingest toggle, interface language, and theme. On macOS startup, the app automatically checks `/opt/homebrew/bin/ffmpeg` and `/usr/local/bin/ffmpeg` if `FFMPEG` is not already set.

For desktop build and development details, see the [Desktop guide](desktop.md) and [desktop/README.md](https://github.com/wchklaus97/reelsluice/blob/main/desktop/README.md).
