---
layout: default
---

# ReelSluice

[![Rust CI](https://github.com/wchklaus97/reelsluice/actions/workflows/ci.yml/badge.svg)](https://github.com/wchklaus97/reelsluice/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://github.com/wchklaus97/reelsluice/blob/main/LICENSE)
[![Desktop Release](https://img.shields.io/badge/Desktop-v0.1.0-brightgreen.svg)](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0)

[English](https://wchklaus97.github.io/reelsluice/) · [简体中文](README.zh-Hans.md) · 繁體中文

ReelSluice 是在本機執行的命令列工具，可將你有權儲存的 HLS 串流（`.m3u8`）儲存為 MP4，並為本機媒體建立 JSON 清單。專案包括 Rust 程式庫、本機代理、stdio MCP 伺服器與 macOS 桌面應用程式。網站提供使用文件，擷取在你的電腦上執行。

## 為何使用 ReelSluice

相比直接執行 `ffmpeg`，ReelSluice 補齊了完整工作流程：

- **網頁到播放清單解析：** 從播放頁 HTML 中擷取 `.m3u8` 連結，或直接透過 FFmpeg 下載播放清單。
- **本機標頭重寫代理：** 在向來源伺服器請求播放清單與片段時附加 `Referer` 和 `Cookie`，同時讓 FFmpeg 只連線至 `127.0.0.1`。
- **結構化 `ContentManifest` 中繼資料：** 為本機媒體目錄寫入 JSON 清單（包含 `content_id`、來源網址、檔案大小、來源資訊及選填的影集／授權欄位）。
- **MCP 伺服器與桌面應用程式：** 讓 AI 代理（`capture_hls`、`proxy_status`、`get_manifest`）或 macOS 桌面應用程式直接執行擷取並讀取中繼資料，無需把大型影片檔案載入對話上下文。

查看[架構說明](docs/architecture.md)了解核心程式庫、CLI、本機代理、MCP 伺服器與桌面應用程式的運作方式，查看 [ContentManifest 結構說明](docs/content-manifest.md) 了解完整 JSON 欄位。

## 桌面應用程式

[下載 Apple 晶片版](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0) · [桌面使用指南](https://wchklaus97.github.io/reelsluice/docs/desktop.html#繁體中文) · [桌面開發說明](https://github.com/wchklaus97/reelsluice/blob/main/desktop/README.md) · [桌面原始碼](https://github.com/wchklaus97/reelsluice/tree/main/desktop)

## 支援的平台

**2 個公開串流來源已完成端對端驗證。**

| 平台 | 已驗證擷取 | 錄影 |
| --- | --- | --- |
| Apple Developer HLS | Bip Bop 樣本 → MP4 + ContentManifest | [觀看 Apple 擷取](https://wchklaus97.github.io/reelsluice/docs/demos.html#apple-demo) |
| Mux-hosted hls.js | Big Buck Bunny 樣本 → MP4 + ContentManifest | [觀看 Mux 擷取](https://wchklaus97.github.io/reelsluice/docs/demos.html#mux-demo) |

[查看播放清單測試及作業系統支援](https://wchklaus97.github.io/reelsluice/docs/compatibility.html#繁體中文)

## 影片示範

[![觀看桌面擷取示範](docs/demos/desktop-poster.jpg)](https://wchklaus97.github.io/reelsluice/docs/demos.html#desktop-demo)

[桌面擷取示範](https://wchklaus97.github.io/reelsluice/docs/demos.html#desktop-demo) · 儲存本機 HLS 影片並建立清單。

[![觀看 MCP 清單查詢示範](docs/demos/mcp-poster.jpg)](https://wchklaus97.github.io/reelsluice/docs/demos.html#mcp-demo)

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

## CLI 指令與常用參數

| 指令 | 用途 | 常用參數 |
| --- | --- | --- |
| `reelsluice hls <url>` | 解析播放頁或 `.m3u8` 網址並儲存為 MP4 | `-o, --output <path>`（預設 `downloads/open_hls.mp4`）、`--referer <url>`、`--cookie <value>`、`--resolve-only`、`--via-proxy`、`--proxy-bind <addr>`（預設 `127.0.0.1:3033`） |
| `reelsluice proxy` | 獨立執行本機 HLS 反向代理 | `--bind <addr>`（預設 `127.0.0.1:3033`）、`--referer <url>`、`--cookie <value>` |
| `reelsluice ingest` | 為本機影片檔案產生 `ContentManifest` JSON | `--from-file <path>`（必填）、`-o, --output <path>`、`--source-url <url>`、`--referer <url>`、`--capture-method <name>`（預設 `file_ingest`）、`--title <text>`、`--series-id <id>`、`--episode-num <n>`、`--policy-license <license>` |
| `reelsluice mcp` | 透過 stdio 啟動 JSON-RPC 2.0 MCP 伺服器 | `--stdio`（必填） |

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

來源需要指定網頁網址時，可用 `--referer`。加上 `--via-proxy` 可透過本機代理擷取，也可用 `reelsluice proxy --bind 127.0.0.1:3033` 獨立啟動代理。代理應只監聽本機位址。請避免將憑證或簽署網址寫入共享紀錄或指令歷史。完整欄位與目錄查詢規則請見 [ContentManifest 結構說明](docs/content-manifest.md)。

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

## 常見問題與疑難排解

- **找不到 FFmpeg（不在 PATH 中）：** 安裝 FFmpeg（macOS 執行 `brew install ffmpeg`，Linux 使用發行版套件管理器，Windows 將 `ffmpeg.exe` 加入 `PATH`），或透過環境變數 `FFMPEG=/path/to/ffmpeg` 指定路徑。
- **CDN 回傳 403 或缺少標頭：** 傳入 `--referer <網頁網址>`（若授權工作階段需要，再加上 `--cookie`）。若來源在重新導向或片段請求時拒絕 FFmpeg 直連，加上 `--via-proxy` 讓本機迴環代理在每個上游播放清單與片段請求上附加標頭。
- **macOS Gatekeeper 阻擋 `.dmg` 桌面預覽版：** `desktop-v0.1.0` Apple 晶片版採用臨時簽署且未經 Apple 公證。將 `ReelSluice.app` 拖至「應用程式」後，前往**系統設定 → 隱私權與安全性**點擊**強制打開**（或對 **ReelSluice.app** 按右鍵選擇**打開**）。
- **`get_manifest` 找不到單獨產生的清單：** `reelsluice ingest --from-file downloads/video.mp4` 預設寫入 `downloads/video.content-manifest.json`（以影片檔名命名）。而單獨檔案的 `get_manifest` 查詢會尋找 `<catalog_root>/<content_id>.content-manifest.json`（或在 `<catalog_root>/meta/manifest.jsonl` 中尋找符合的列）。請依 `ingest` 輸出的 `content_id` 重新命名，或直接透過 `-o` 儲存清單。

## 儲存庫結構

- `crates/reelsluice-core/` — Rust 核心程式庫（`hls`、`proxy`、`ingest`、`content_manifest`、`page`、`fetch`）
- `src/` — CLI（`reelsluice hls|proxy|ingest|mcp`）與 stdio MCP 伺服器
- `desktop/` — Tauri v2 + React/TypeScript 桌面應用程式（`Downloads`、`Library`、`Proxy`、`Agents`、`Settings`）；見[桌面開發說明](https://github.com/wchklaus97/reelsluice/blob/main/desktop/README.md)
- `docs/` — [架構說明](docs/architecture.md)、[ContentManifest 結構說明](docs/content-manifest.md)、[本機示範](docs/quickstart.md)、[桌面使用指南](https://wchklaus97.github.io/reelsluice/docs/desktop.html#繁體中文)、[相容性說明](https://wchklaus97.github.io/reelsluice/docs/compatibility.html#繁體中文)與[示範影片](https://wchklaus97.github.io/reelsluice/docs/demos.html)

## 文件與社群

- [架構說明](docs/architecture.md) · [ContentManifest 結構說明](docs/content-manifest.md) · [本機示範](docs/quickstart.md)
- [貢獻指南](https://github.com/wchklaus97/reelsluice/blob/main/CONTRIBUTING.md) · [安全政策](https://github.com/wchklaus97/reelsluice/blob/main/SECURITY.md) · [變更日誌](https://github.com/wchklaus97/reelsluice/blob/main/CHANGELOG.md) · [授權條款（MIT）](https://github.com/wchklaus97/reelsluice/blob/main/LICENSE)

FFmpeg 需另行安裝。
