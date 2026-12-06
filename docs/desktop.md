---
layout: default
title: ReelSluice Desktop
---

# ReelSluice Desktop

[English](#english) · [简体中文](#简体中文) · [繁體中文](#繁體中文) · [Architecture](architecture.md) · [Desktop dev README](https://github.com/wchklaus97/reelsluice/blob/main/desktop/README.md) · [Source](https://github.com/wchklaus97/reelsluice/tree/main/desktop)

![ReelSluice welcome screen showing Downloads, Library, Proxy, Agents, and Settings](images/desktop-welcome.png)

[Watch the desktop and MCP demos](https://wchklaus97.github.io/reelsluice/docs/demos.html)

## English

[Download ReelSluice for Apple silicon](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0).

1. Install FFmpeg with `brew install ffmpeg`. Open the downloaded disk image and drag ReelSluice to Applications. The preview is ad-hoc signed and has no Apple notarization. If macOS blocks the first launch, open **System Settings → Privacy & Security** and click **Open Anyway** (or right-click **ReelSluice.app** and choose **Open**).
2. In **Downloads**, enter an authorized playlist or source-page URL. Fill in **Referer** only if the source requires it. Start the download and track it in the queue.
3. Open **Library** to view the ContentManifest generated after a download. In **Settings**, choose the download directory, manifest directory, interface language, and theme. Keep automatic manifest generation enabled to populate the library.
4. Use **Proxy** to manage a local proxy, or **Agents** to copy the bundled CLI configuration for an MCP client. To index a file saved by a browser extension or another downloader, use the [CLI ingest command](https://wchklaus97.github.io/reelsluice/#capture-and-index-media) and tell Library where to find the resulting JSON.

Build from source on macOS with stable Rust, the Xcode command-line tools, Node.js, npm and Tauri CLI (`cargo install tauri-cli --version "^2" --locked`). Run `./desktop/build-macos.sh` from the repository root. The script prints the path to the resulting app bundle.

## 简体中文

[下载 Apple 芯片版 ReelSluice](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0)。

1. 执行 `brew install ffmpeg`。打开下载的磁盘映像，将 ReelSluice 拖到「应用程序」。预览版使用临时签名，未经过 Apple 公证。如果 macOS 阻止首次打开，请前往**系统设置 → 隐私与安全性**并点击**仍要打开**（或右键点击 **ReelSluice.app** 并选择**打开**）。
2. 在「下载」输入你有权保存的播放列表或网页网址。来源要求时才填写 Referer。开始下载后可在队列中查看进度。
3. 在清单库查看下载后生成的 ContentManifest。在「设置」选择下载目录、清单目录、语言和主题，并开启自动生成清单。
4. 通过「代理」管理本机代理，或在 Agent 页面复制 MCP 配置。若媒体已由浏览器扩展或其他下载工具保存，使用 [CLI 的 ingest 命令](https://wchklaus97.github.io/reelsluice/README.zh-Hans.html) 生成 JSON，然后让清单库读取相应目录。

从源代码构建需要稳定版 Rust、Xcode 命令行工具、Node.js、npm 和 Tauri CLI（`cargo install tauri-cli --version "^2" --locked`）。在仓库根目录运行 `./desktop/build-macos.sh`。

## 繁體中文

[下載 Apple 晶片版 ReelSluice](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0)。

1. 執行 `brew install ffmpeg`。開啟下載的磁碟映像，將 ReelSluice 拖至「應用程式」。預覽版採用臨時簽署，未經 Apple 公證。若 macOS 阻擋首次開啟，請前往**系統設定 → 隱私權與安全性**並點擊**強制打開**（或對 **ReelSluice.app** 按右鍵並選擇**打開**）。
2. 在「下載」輸入你有權儲存的播放清單或網頁網址。只有在來源要求時才填寫 Referer。開始下載後可在佇列查看進度。
3. 在清單庫查看下載後產生的 ContentManifest。在「設定」選擇下載目錄、清單目錄、介面語言及主題，並啟用自動產生清單。
4. 透過「代理」管理本機代理，或在 Agent 頁面複製 MCP 設定。若媒體已由瀏覽器擴充功能或其他下載工具儲存，使用 [CLI 的 ingest 指令](https://wchklaus97.github.io/reelsluice/README.zh-Hant.html) 產生 JSON，然後讓清單庫讀取該目錄。

從原始碼建置需要穩定版 Rust、Xcode 命令列工具、Node.js、npm 及 Tauri CLI（`cargo install tauri-cli --version "^2" --locked`）。在儲存庫根目錄執行 `./desktop/build-macos.sh`。
