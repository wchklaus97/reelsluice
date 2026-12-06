# ReelSluice

English · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

ReelSluice is a local command-line tool for saving authorized HLS streams (`.m3u8`) as MP4 and creating JSON manifests for local media. It includes a Rust library, a loopback proxy and an MCP server. The documentation website is static. Capture runs on your computer.

## Why ReelSluice

Beyond running raw `ffmpeg`, ReelSluice packages the surrounding workflow:

- **Page-to-playlist resolution:** extracts `.m3u8` URLs from watch-page HTML or downloads direct playlists with FFmpeg.
- **Loopback header-rewriting proxy:** attaches `Referer` and `Cookie` headers on upstream playlist and segment requests while FFmpeg talks only to `127.0.0.1`.
- **Structured `ContentManifest` metadata:** writes JSON sidecars (`content_id`, source URL, file size, provenance, optional series/policy fields) for local media catalogs.
- **MCP server & desktop app:** lets AI agents (`capture_hls`, `proxy_status`, `get_manifest`) or the macOS desktop app run captures and read metadata without loading large video files into chat context.

## Desktop app

[Download for Apple silicon](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0) · [Desktop guide](https://wchklaus97.github.io/reelsluice/docs/desktop.html) · [Desktop source](https://github.com/wchklaus97/reelsluice/tree/main/desktop)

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

## Capture and index media

Replace the example URL with an HLS playlist you have permission to save. You can also supply a page containing an HLS URL in its HTML.

```sh
reelsluice hls "https://example.com/master.m3u8" --resolve-only
reelsluice hls "https://example.com/master.m3u8" -o downloads/video.mp4
reelsluice ingest --from-file downloads/video.mp4
```

The last command writes `downloads/video.content-manifest.json` beside the video. It records information such as the local path, file size and provenance. Inspect the manifest before sharing it because it can include local paths and source URLs. If a browser extension or another downloader has already saved the file, start with `ingest` and point it to that file.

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

Use `--referer` when an authorized source requires its page URL. To use the built-in loopback proxy during capture, add `--via-proxy`. To start a standalone proxy, run `reelsluice proxy --bind 127.0.0.1:3033`. Keep the proxy on loopback and avoid putting credentials or signed URLs in shared logs or shell history.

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

## Repository layout

- `crates/reelsluice-core/` — Rust library (`hls`, `proxy`, `ingest`, `content_manifest`, `page`, `fetch`)
- `src/` — CLI (`reelsluice hls|proxy|ingest|mcp`) and stdio MCP server
- `desktop/` — Tauri v2 + React/TypeScript desktop app (`Downloads`, `Library`, `Proxy`, `Agents`, `Settings`)
- `docs/` — Desktop guide, compatibility notes, local walkthrough, and recorded demos

See the [local walkthrough](docs/quickstart.md) for a capture using a test clip generated on your machine. See [LICENSE](LICENSE) for the source license. FFmpeg is installed separately.
