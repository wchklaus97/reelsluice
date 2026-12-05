---
layout: default
---

# ReelSluice

[English](https://wchklaus97.github.io/reelsluice/) · 简体中文 · [繁體中文](README.zh-Hant.md)

ReelSluice 是运行在本机的命令行工具，可以把有权保存的 HLS 流（`.m3u8`）保存为 MP4，并为本地媒体生成 JSON 清单。项目包含 Rust 库、本机代理和 MCP 服务。网站提供使用文档，捕获在你的电脑上执行。

## 桌面应用

[下载 Apple 芯片版](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0) · [桌面使用指南](https://wchklaus97.github.io/reelsluice/docs/desktop.html#简体中文) · [桌面源代码](https://github.com/wchklaus97/reelsluice/tree/main/desktop)

## 支持的平台

**2 个公开流媒体来源已完成端到端验证。**

- [Apple Developer HLS](https://wchklaus97.github.io/reelsluice/docs/demos.html#apple-demo) · 观看 Apple 捕获
- [Mux-hosted hls.js](https://wchklaus97.github.io/reelsluice/docs/demos.html#mux-demo) · 观看 Mux 捕获

[查看播放列表测试和操作系统支持](https://wchklaus97.github.io/reelsluice/docs/compatibility.html#简体中文)

## 视频演示

[桌面捕获演示](https://wchklaus97.github.io/reelsluice/docs/demos.html#desktop-demo) · 保存本地 HLS 视频并生成清单。

[MCP 演示](https://wchklaus97.github.io/reelsluice/docs/demos.html#mcp-demo) · 用 `get_manifest` 读取同一次捕获的元数据。

## 安装

安装稳定版 [Rust](https://www.rust-lang.org/tools/install) 和 [FFmpeg](https://ffmpeg.org/download.html)。macOS 用户可通过 Homebrew 运行 `brew install ffmpeg`。Windows 用户需要安装 Rust 所需的工具链，并将 `ffmpeg.exe` 加入 PATH。

```sh
git clone https://github.com/wchklaus97/reelsluice.git
cd reelsluice
cargo install --locked --path .
reelsluice --help
ffmpeg -version
```

若找不到命令，将 Cargo 的 bin 目录加入 PATH。macOS/Linux 通常是 `~/.cargo/bin`，Windows 通常是 `%USERPROFILE%\.cargo\bin`。

## 捕获视频并生成清单

把示例网址换成你有权保存的 HLS 播放列表，也可以提供 HTML 中含有 HLS 链接的网页。

```sh
reelsluice hls "https://example.com/master.m3u8" --resolve-only
reelsluice hls "https://example.com/master.m3u8" -o downloads/video.mp4
reelsluice ingest --from-file downloads/video.mp4
```

最后一条命令会在视频旁写入 `downloads/video.content-manifest.json`，记录文件路径、大小和来源等信息。分享前请检查清单中的本机路径和来源网址。若已通过 Captae 或其他浏览器工具保存文件，直接用 `ingest` 导入该文件即可。

来源要求指定页面地址时可用 `--referer`。用 `--via-proxy` 通过本机代理捕获，或用 `reelsluice proxy --bind 127.0.0.1:3033` 单独启动代理。代理应仅监听本机地址。避免将凭据或签名网址写入共享日志或命令历史。

## 连接 MCP 客户端

将 `reelsluice`（Windows 为 `reelsluice.exe`）的绝对路径设为 stdio 服务命令，参数为 `["mcp", "--stdio"]`。可用工具包括 `capture_hls`、`proxy_status` 和 `get_manifest`。

`get_manifest` 可按 ID 读取已有目录中的 `meta/manifest.jsonl`。若读取单独生成的清单，把它命名为 `<content_id>.content-manifest.json`，将所在目录传给 `catalog_root`，并传入 `ingest` 输出的 ID。

[本地演练](docs/quickstart.md)展示如何用本机生成的测试视频完成捕获。源代码许可见 [LICENSE](LICENSE)。FFmpeg 需要单独安装。
