---
layout: default
title: Local HLS walkthrough
---

# Local HLS walkthrough / 本地演练 / 本機示範

[English](https://wchklaus97.github.io/reelsluice/) · [简体中文](../README.zh-Hans.md) · [繁體中文](../README.zh-Hant.md) · [Architecture](architecture.md) · [ContentManifest schema](content-manifest.md)

Generate a two-second HLS test clip with FFmpeg. In the first terminal, start a local server. Requires Python 3 in addition to the tools in the installation guide.

用 FFmpeg 生成两秒测试视频，在第一个终端启动本机服务。除了安装指南中的工具，此示例还需要 Python 3。

用 FFmpeg 產生兩秒測試影片，在第一個終端機啟動本機伺服器。除安裝指南列出的工具外，這個示範也需要 Python 3。

```sh
mkdir -p downloads/fixture
ffmpeg -hide_banner -loglevel error -f lavfi -i testsrc2=size=320x180:rate=24 -t 2 \
  -c:v libx264 -pix_fmt yuv420p -f hls -hls_list_size 0 downloads/fixture/test.m3u8
python3 -m http.server 8765 --bind 127.0.0.1 --directory downloads/fixture
```

In a second terminal, capture the stream and write its local manifest. Stop the server with Ctrl+C when finished.

在第二个终端捕获视频并写入清单。完成后按 Ctrl+C 停止服务。

在第二個終端機擷取影片並寫入清單。完成後按 Ctrl+C 停止伺服器。

```sh
reelsluice hls http://127.0.0.1:8765/test.m3u8 -o downloads/test.mp4
reelsluice hls http://127.0.0.1:8765/test.m3u8 --via-proxy -o downloads/test-proxy.mp4
reelsluice ingest --from-file downloads/test.mp4
ffprobe -v error -show_entries format=duration -of default=nw=1 downloads/test.mp4
```

## Recorded output / 实测输出 / 實測輸出

This run used a generated clip and a temporary local port.
本次实测使用生成的测试影片和临时本机端口。
本次實測使用產生的測試影片及臨時本機連接埠。

```text
playlist: http://127.0.0.1:49329/test.m3u8
saved: test.mp4
Direct and proxy MP4 duration: 2.000000 seconds each
Manifest and MCP round trip passed; tools: capture_hls, proxy_status, get_manifest
```
