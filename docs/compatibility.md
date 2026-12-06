---
layout: default
title: ReelSluice compatibility
---

# ReelSluice compatibility

[Watch the individual platform recordings](https://wchklaus97.github.io/reelsluice/docs/demos.html#platform-demo) · [Desktop guide](desktop.md) · [Architecture](architecture.md) · [ContentManifest schema](content-manifest.md)

## Streaming sources

**2 public streaming sources completed desktop capture to MP4 and ContentManifest.**

| Source | What was verified | How to use it |
| --- | --- | --- |
| Apple Developer HLS examples | Saved the public 16:9 Bip Bop test rendition in ReelSluice Desktop. [Recording](https://wchklaus97.github.io/reelsluice/docs/demos.html#apple-demo) | Paste the direct HLS rendition URL into Downloads. [Apple sample streams](https://developer.apple.com/streaming/examples/) |
| Mux-hosted hls.js test stream | Saved the public Big Buck Bunny low-bitrate rendition in ReelSluice Desktop and via the CLI. [Desktop recording](https://wchklaus97.github.io/reelsluice/docs/demos.html#mux-demo) | Run `reelsluice hls "<playlist-url>" -o downloads/mux-test.mp4`. [hls.js basic usage sample](https://github.com/video-dev/hls.js/blob/master/demo/basic-usage.html) |
| Google Cloud Storage | Earlier playlist check passed on one public HLS fixture | Provide the direct HLS playlist for media you may save. |
| Google Dynamic Ad Insertion | Earlier playlist check passed on a documented HLS sample | Treat this as a playlist-level result. |
| Akamai CDN | Earlier playlist checks passed on selected public HLS endpoints | Treat this as endpoint-level evidence. |
| Dailymotion | Earlier playlist check passed on one public linear HLS endpoint | Treat this as endpoint-level evidence. |
| Your own HLS server | Saved a generated local stream in the desktop app and read its manifest over MCP | Follow the [local walkthrough](quickstart.md). |
| Browser extensions and other downloaders | Tested the local-file ingest workflow | Save the file in the browser tool, then run `reelsluice ingest --from-file <path>`. |

The historical extended catalog recorded **2,280 successful playlist checks across 2,997 entries**. Entries can contain several samples from the same service. The named results here describe the specific tested samples. Dedicated extraction for YouTube, Vimeo, TikTok, Instagram, and Twitch is unverified in this release.

## Operating systems

| Operating system | Public release |
| --- | --- |
| macOS on Apple silicon | [Desktop preview download](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0) and CLI source |
| macOS on Intel | CLI source build |
| Linux | CLI source build |
| Windows | CLI source build |

The CLI builds in GitHub Actions on macOS, Linux, and Windows. See the [installation guide](https://wchklaus97.github.io/reelsluice/#install) for Rust and FFmpeg setup.

## 简体中文

已完成实际视频保存的公开平台样本有 Apple Developer 的 Bip Bop 和 Mux 托管的 hls.js 测试流。Google Cloud Storage、Google DAI、Akamai 和 Dailymotion 的结果来自较早的播放列表检查，适用于当时检查的具体样本。

Apple 芯片 Mac 提供桌面预览版。macOS、Linux 和 Windows 可从源代码构建命令行工具。

## 繁體中文

已完成實際影片儲存的公開平台樣本有 Apple Developer 的 Bip Bop 及 Mux 託管的 hls.js 測試串流。Google Cloud Storage、Google DAI、Akamai 及 Dailymotion 的結果來自較早的播放清單檢查，適用於當時檢查的個別樣本。

Apple 晶片 Mac 提供桌面預覽版。macOS、Linux 及 Windows 可從原始碼建置命令列工具。
