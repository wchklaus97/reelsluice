---
layout: default
---

# ReelSluice

[English](https://wchklaus97.github.io/reelsluice/) · 简体中文 · [繁體中文](README.zh-Hant.md)

ReelSluice 是运行在本机的命令行工具，可以把有权保存的 HLS 流（`.m3u8`）保存为 MP4，并为本地媒体生成 JSON 清单。项目包含 Rust 库、本机代理和 MCP 服务。网站提供使用文档，捕获在你的电脑上执行。

## 为什么使用 ReelSluice

相比直接运行 `ffmpeg`，ReelSluice 补齐了完整工作流：

- **网页到播放列表解析：** 从播放页 HTML 中提取 `.m3u8` 链接，或直接通过 FFmpeg 下载播放列表。
- **本机请求头重写代理：** 在向源站请求播放列表与分片时附带 `Referer` 和 `Cookie`，同时让 FFmpeg 只连接 `127.0.0.1`。
- **结构化 `ContentManifest` 元数据：** 为本地媒体库写入 JSON 清单（包含 `content_id`、来源网址、文件大小、来源信息以及可选的剧集/授权字段）。
- **MCP 服务与桌面应用：** 让 AI 代理（`capture_hls`、`proxy_status`、`get_manifest`）或 macOS 桌面应用直接执行捕获并读取元数据，无需把大视频文件塞进对话上下文。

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

最后一条命令会在视频旁写入 `downloads/video.content-manifest.json`，记录文件路径、大小和来源等信息。分享前请检查清单中的本机路径和来源网址。若已通过浏览器扩展或其他下载工具保存文件，直接用 `ingest` 导入该文件即可。

### ContentManifest 示例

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

来源要求指定页面地址时可用 `--referer`。用 `--via-proxy` 通过本机代理捕获，或用 `reelsluice proxy --bind 127.0.0.1:3033` 单独启动代理。代理应仅监听本机地址。避免将凭据或签名网址写入共享日志或命令历史。

## 连接 MCP 客户端

将 `reelsluice`（Windows 为 `reelsluice.exe`）的绝对路径设为 stdio 服务命令，参数为 `["mcp", "--stdio"]`：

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

| 工具 | 参数 | 用途 |
| --- | --- | --- |
| `capture_hls` | `url`（必填）、`referer?`、`output?`、`resolve_only?` | 解析 `.m3u8` 链接或将有权保存的 HLS 流下载为 MP4。 |
| `proxy_status` | `bind?`（默认 `127.0.0.1:3033`） | 检查本机 HLS 重写代理是否可达。 |
| `get_manifest` | `catalog_root`（必填）、`content_id?`、`asset_id?` | 从 `meta/manifest.jsonl` 或 `<content_id>.content-manifest.json` 读取匹配条目。 |

`get_manifest` 可按 ID 读取已有目录中的 `meta/manifest.jsonl`。若读取单独生成的清单，把它命名为 `<content_id>.content-manifest.json`，将所在目录传给 `catalog_root`，并传入 `ingest` 输出的 ID。

## 仓库结构

- `crates/reelsluice-core/` — Rust 核心库（`hls`、`proxy`、`ingest`、`content_manifest`、`page`、`fetch`）
- `src/` — CLI（`reelsluice hls|proxy|ingest|mcp`）与 stdio MCP 服务
- `desktop/` — Tauri v2 + React/TypeScript 桌面应用（`Downloads`、`Library`、`Proxy`、`Agents`、`Settings`）
- `docs/` — 桌面指南、兼容性说明、本地演练与演示录像

[本地演练](docs/quickstart.md)展示如何用本机生成的测试视频完成捕获。源代码许可见 [LICENSE](LICENSE)。FFmpeg 需要单独安装。
