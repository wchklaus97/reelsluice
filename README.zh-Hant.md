---
layout: default
---

# ReelSluice

[English](https://wchklaus97.github.io/reelsluice/) · [简体中文](README.zh-Hans.md) · 繁體中文

ReelSluice 是在本機執行的命令列工具，可將你有權儲存的 HLS 串流（`.m3u8`）儲存為 MP4，並為本機媒體建立 JSON 清單。專案包括 Rust 程式庫、本機代理和 MCP 伺服器。網站提供使用文件，擷取在你的電腦上執行。

## 為何使用 ReelSluice

相比直接執行 `ffmpeg`，ReelSluice 補齊了完整工作流程：

- **網頁到播放清單解析：** 從播放頁 HTML 中擷取 `.m3u8` 連結，或直接透過 FFmpeg 下載播放清單。
- **本機標頭重寫代理：** 在向來源伺服器請求播放清單與片段時附加 `Referer` 和 `Cookie`，同時讓 FFmpeg 只連線至 `127.0.0.1`。
- **結構化 `ContentManifest` 中繼資料：** 為本機媒體目錄寫入 JSON 清單（包含 `content_id`、來源網址、檔案大小、來源資訊及選填的影集／授權欄位）。
- **MCP 伺服器與桌面應用程式：** 讓 AI 代理（`capture_hls`、`proxy_status`、`get_manifest`）或 macOS 桌面應用程式直接執行擷取並讀取中繼資料，無需把大型影片檔案載入對話上下文。

## 桌面應用程式

[下載 Apple 晶片版](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0) · [桌面使用指南](https://wchklaus97.github.io/reelsluice/docs/desktop.html#繁體中文) · [桌面原始碼](https://github.com/wchklaus97/reelsluice/tree/main/desktop)

## 支援的平台

**2 個公開串流來源已完成端對端驗證。**

- [Apple Developer HLS](https://wchklaus97.github.io/reelsluice/docs/demos.html#apple-demo) · 觀看 Apple 擷取
- [Mux-hosted hls.js](https://wchklaus97.github.io/reelsluice/docs/demos.html#mux-demo) · 觀看 Mux 擷取

[查看播放清單測試及作業系統支援](https://wchklaus97.github.io/reelsluice/docs/compatibility.html#繁體中文)

## 影片示範

[桌面擷取示範](https://wchklaus97.github.io/reelsluice/docs/demos.html#desktop-demo) · 儲存本機 HLS 影片並建立清單。

[MCP 示範](https://wchklaus97.github.io/reelsluice/docs/demos.html#mcp-demo) · 用 `get_manifest` 讀取同一次擷取的中繼資料。

## 安裝

安裝穩定版 [Rust](https://www.rust-lang.org/tools/install) 和 [FFmpeg](https://ffmpeg.org/download.html)。macOS 使用者可透過 Homebrew 執行 `brew install ffmpeg`。Windows 使用者需安裝 Rust 所需的工具鏈，並將 `ffmpeg.exe` 加入 PATH。

```sh
git clone https://github.com/wchklaus97/reelsluice.git
cd reelsluice
cargo install --locked --path .
reelsluice --help
ffmpeg -version
```

若找不到指令，請將 Cargo 的 bin 目錄加入 PATH。macOS/Linux 通常是 `~/.cargo/bin`，Windows 通常是 `%USERPROFILE%\.cargo\bin`。

## 擷取影片並建立清單

將範例網址換成你有權儲存的 HLS 播放清單，也可提供 HTML 含有 HLS 連結的網頁。

```sh
reelsluice hls "https://example.com/master.m3u8" --resolve-only
reelsluice hls "https://example.com/master.m3u8" -o downloads/video.mp4
reelsluice ingest --from-file downloads/video.mp4
```

最後一項指令會在影片旁寫入 `downloads/video.content-manifest.json`，記錄本機路徑、檔案大小及來源等資料。分享前請確認清單中的本機路徑及來源網址。若已透過瀏覽器擴充功能或其他下載工具儲存檔案，直接以 `ingest` 匯入該檔案即可。

### ContentManifest 範例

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

來源需要指定網頁網址時，可用 `--referer`。加上 `--via-proxy` 可透過本機代理擷取，也可用 `reelsluice proxy --bind 127.0.0.1:3033` 獨立啟動代理。代理應只監聽本機位址。請避免將憑證或簽署網址寫入共享紀錄或指令歷史。

## 連接 MCP 用戶端

將 `reelsluice`（Windows 為 `reelsluice.exe`）的絕對路徑設為 stdio 伺服器指令，參數為 `["mcp", "--stdio"]`：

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

| 工具 | 參數 | 用途 |
| --- | --- | --- |
| `capture_hls` | `url`（必填）、`referer?`、`output?`、`resolve_only?` | 解析 `.m3u8` 連結或將有權儲存的 HLS 串流下載為 MP4。 |
| `proxy_status` | `bind?`（預設 `127.0.0.1:3033`） | 檢查本機 HLS 重寫代理是否可連線。 |
| `get_manifest` | `catalog_root`（必填）、`content_id?`、`asset_id?` | 從 `meta/manifest.jsonl` 或 `<content_id>.content-manifest.json` 讀取符合的項目。 |

`get_manifest` 可按 ID 讀取現有目錄中的 `meta/manifest.jsonl`。若要讀取單獨產生的清單，請將檔案命名為 `<content_id>.content-manifest.json`，將所在目錄傳給 `catalog_root`，並傳入 `ingest` 輸出的 ID。

## 儲存庫結構

- `crates/reelsluice-core/` — Rust 核心程式庫（`hls`、`proxy`、`ingest`、`content_manifest`、`page`、`fetch`）
- `src/` — CLI（`reelsluice hls|proxy|ingest|mcp`）與 stdio MCP 伺服器
- `desktop/` — Tauri v2 + React/TypeScript 桌面應用程式（`Downloads`、`Library`、`Proxy`、`Agents`、`Settings`）
- `docs/` — 桌面指南、相容性說明、本機示範與示範影片

[本機示範](docs/quickstart.md)展示如何擷取在本機產生的測試影片。原始碼授權見 [LICENSE](LICENSE)。FFmpeg 需另行安裝。
