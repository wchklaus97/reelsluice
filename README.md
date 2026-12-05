# ReelSluice

English · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md)

ReelSluice is a local command-line tool for saving authorized HLS streams (`.m3u8`) as MP4 and creating JSON manifests for local media. It includes a Rust library, a loopback proxy and an MCP server. The documentation website is static. Capture runs on your computer.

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

The last command writes `downloads/video.content-manifest.json` beside the video. It records information such as the local path, file size and provenance. Inspect the manifest before sharing it because it can include local paths and source URLs. If Captae or another browser tool has already saved the file, start with `ingest` and point it to that file.

Use `--referer` when an authorized source requires its page URL. To use the built-in loopback proxy during capture, add `--via-proxy`. To start a standalone proxy, run `reelsluice proxy --bind 127.0.0.1:3033`. Keep the proxy on loopback and avoid putting credentials or signed URLs in shared logs or shell history.

## Connect an MCP client

Configure a stdio MCP server with the absolute path to `reelsluice` (or `reelsluice.exe`) as the command and `["mcp", "--stdio"]` as the arguments. The tools are `capture_hls`, `proxy_status` and `get_manifest`.

`get_manifest` can read an existing catalog's `meta/manifest.jsonl` by ID. For a standalone ContentManifest, store the file as `<content_id>.content-manifest.json` inside the directory passed as `catalog_root` and pass the ID emitted by `ingest`.

See the [local walkthrough](docs/quickstart.md) for a capture using a test clip generated on your machine. See [LICENSE](LICENSE) for the source license. FFmpeg is installed separately.
