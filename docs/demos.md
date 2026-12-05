---
layout: default
title: ReelSluice demos
---

[ReelSluice home](https://wchklaus97.github.io/reelsluice/) · [Desktop guide](desktop.md)

# ReelSluice demos

## Apple and Mux capture {#platform-demo}

The desktop recording shows the Apple Developer Bip Bop sample going from a public HLS rendition URL to **Done** in the download queue. The CLI portion shows the verified result from saving the Mux-hosted hls.js test sample. To repeat the run, use the [Apple test rendition](https://devstreaming-cdn.apple.com/videos/streaming/examples/bipbop_16x9/gear1/prog_index.m3u8) in Downloads or pass the [Mux test rendition](https://test-streams.mux.dev/x36xhzz/url_2/193039199_mp4_h264_aac_ld_7.m3u8) to `reelsluice hls`.

<video controls playsinline preload="metadata" width="100%" poster="{{ '/docs/demos/platform-poster.jpg' | relative_url }}">
  <source src="{{ '/docs/demos/platform-demo.mp4' | relative_url }}" type="video/mp4">
</video>

[Open platform demo MP4]({{ '/docs/demos/platform-demo.mp4' | relative_url }}) · [See tested platforms](compatibility.md)

The desktop and MCP demos below use a locally generated test stream. The MCP demo reads the manifest produced by the desktop capture.

## Desktop capture {#desktop-demo}

Paste the local HLS playlist URL into **Downloads**, start the job, and check its progress. Once the queue shows **Done**, ReelSluice has saved the MP4 and, with automatic ingest enabled, a ContentManifest beside it. The final shot plays the saved MP4.

桌面应用演示从本地 HLS 播放列表下载 MP4，并生成 ContentManifest。

桌面應用程式示範從本機 HLS 播放清單擷取 MP4，並建立 ContentManifest。

<video controls playsinline preload="metadata" width="100%" poster="{{ '/docs/demos/desktop-poster.jpg' | relative_url }}">
  <source src="{{ '/docs/demos/desktop-demo.mp4' | relative_url }}" type="video/mp4">
</video>

[Open desktop demo MP4]({{ '/docs/demos/desktop-demo.mp4' | relative_url }})

## MCP manifest lookup {#mcp-demo}

For this demo, the desktop manifest was copied to `./catalog/<content_id>.content-manifest.json`, using the ID inside the JSON. An MCP client starts `reelsluice mcp --stdio`, initializes the server, and lists its tools. The client calls `get_manifest` with the catalog folder and the capture’s content ID. The video shows the actual request and a response excerpt containing the source URL, capture method, and video size.

MCP 演示通过 `get_manifest` 读取上一个视频生成的媒体清单。

MCP 示範透過 `get_manifest` 讀取上一段影片擷取後建立的媒體清單。

<video controls playsinline preload="metadata" width="100%" poster="{{ '/docs/demos/mcp-poster.jpg' | relative_url }}">
  <source src="{{ '/docs/demos/mcp-demo.mp4' | relative_url }}" type="video/mp4">
</video>

[Open MCP demo MP4]({{ '/docs/demos/mcp-demo.mp4' | relative_url }})
