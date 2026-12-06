# ReelSluice Desktop

The ReelSluice desktop app is a local [Tauri v2](https://v2.tauri.app/) + React + TypeScript application that wraps `reelsluice-core` and the `reelsluice` CLI for authorized HLS capture, `ContentManifest` browsing, loopback proxy management, and MCP client setup.

![ReelSluice desktop welcome screen](../docs/images/desktop-welcome.png)

- **Download prebuilt preview (Apple silicon):** [desktop-v0.1.0 release](https://github.com/wchklaus97/reelsluice/releases/tag/desktop-v0.1.0)
- **End-user guide (EN / 简体中文 / 繁體中文):** [docs/desktop.md](../docs/desktop.md)
- **Recorded workflow demos:** [docs/demos.md](../docs/demos.md) · [Hosted demos](https://wchklaus97.github.io/reelsluice/docs/demos.html)
- **Main project README:** [README.md](../README.md)

## Architecture

The `desktop/` directory splits cleanly into a web frontend and a Rust/Tauri native host:

```text
desktop/
├── package.json              # Frontend dependencies & Vite scripts (reelsluice-desktop-ui)
├── vite.config.ts            # Vite dev server (127.0.0.1:5173) & build output (ui/dist)
├── tsconfig.json             # Strict TypeScript config (ui/src)
├── build-macos.sh            # Reproducible macOS .app bundle script with path remapping
├── ui/                       # React 19 + TypeScript 5.8 + React Router 7 frontend
│   ├── index.html
│   └── src/
│       ├── App.tsx           # Shell navigation and routing
│       ├── pages/            # Welcome, Downloads, Library, Proxy, Agents (MCP), Settings
│       ├── components/       # Card, EmptyState, PageHeader, StatusPill
│       ├── i18n/             # Locales (en, zh-Hans, yue-HK) & AppSettingsContext
│       └── lib/tauri.ts      # Typed invoke wrappers for Tauri IPC commands
└── src-tauri/                # Standalone Rust Cargo workspace (reelsluice-desktop)
    ├── Cargo.toml            # Depends on ../../crates/reelsluice-core & tauri 2.x
    ├── tauri.conf.json       # Window defaults, CSP, macOS >= 10.15, bundled CLI resource
    ├── capabilities/         # Tauri v2 permissions (core:default)
    └── src/
        ├── lib.rs            # Tauri setup, bundled CLI/FFmpeg discovery, IPC registration
        ├── download_jobs.rs  # Background download queue manager
        └── commands/         # IPC handlers: build, jobs, manifest, mcp, proxy, settings
```

Key design notes:

- **Independent Rust workspace:** `desktop/src-tauri/Cargo.toml` defines its own `[workspace]` so root workspace builds (`cargo test --workspace --locked`) do not require Tauri/system webview dependencies on headless CI runners.
- **Bundled CLI & FFmpeg discovery:** On startup (`src-tauri/src/lib.rs`), the app checks its bundled `resources/bin/reelsluice` binary (setting `REELSLUICE_CLI` if unset) and checks standard Homebrew paths (`/opt/homebrew/bin/ffmpeg`, `/usr/local/bin/ffmpeg`) on macOS when `FFMPEG` is not already set. During development without a bundled resource, it falls back to `~/.cargo/bin/reelsluice` or `reelsluice` on `PATH`.
- **Loopback-only proxy enforcement:** `src-tauri/src/commands/proxy.rs` rejects non-loopback bind addresses and spawns `reelsluice proxy` only on loopback interfaces such as `127.0.0.1:3033`.

## Prerequisites

- **Rust** stable toolchain (`rust-version = "1.77"` minimum for `reelsluice-desktop`)
- **Node.js** and **npm**
- **FFmpeg** installed on `PATH` (macOS: `brew install ffmpeg`)
- **Tauri CLI v2:**
  ```sh
  cargo install tauri-cli --version "^2" --locked
  ```
- **macOS build tools:** Xcode Command Line Tools (`xcode-select --install`)
- **Local `reelsluice` CLI (for dev mode):** install the CLI from the repository root if you are running `cargo tauri dev` without bundling:
  ```sh
  cargo install --locked --path .
  ```

## Development Commands

Install frontend dependencies first from `desktop/`:

```sh
cd desktop
npm ci
```

Available scripts from `desktop/package.json` and Tauri CLI:

| Command | Description |
| --- | --- |
| `npm run dev` | Start the Vite frontend dev server on `http://127.0.0.1:5173`. |
| `npm run build` | Build the production frontend bundle into `desktop/ui/dist`. |
| `npm run preview` | Preview the built frontend bundle locally via Vite. |
| `npm exec -- tsc --noEmit` | Run strict TypeScript type checking against `ui/src`. |
| `cargo tauri dev` | Launch the full Tauri desktop app in dev mode (runs `npm run dev` automatically). |
| `cargo check --manifest-path src-tauri/Cargo.toml --locked` | Type-check the Tauri Rust crate without launching a window. |

## Building the macOS App Bundle

Run `./desktop/build-macos.sh` from the **repository root**:

```sh
./desktop/build-macos.sh
```

What the script does:

1. Sets `CARGO_ENCODED_RUSTFLAGS` with `--remap-path-prefix` so local `$HOME`, Cargo cache, repository, and target paths are not embedded in release binaries.
2. Builds the release `reelsluice` CLI (`cargo build --manifest-path Cargo.toml --locked --release --bin reelsluice`) and installs it into `desktop/src-tauri/resources/bin/reelsluice`.
3. Runs `npm ci`, `npm exec -- tsc --noEmit`, and `cargo tauri build --bundles app -- --locked` (which automatically runs `npm run build`).
4. Verifies that neither `ReelSluice.app/Contents/MacOS/reelsluice-desktop` nor `ReelSluice.app/Contents/Resources/bin/reelsluice` contains local `$HOME/`, repository, or target paths.

The resulting app bundle is written to `target/release/bundle/macos/ReelSluice.app` (or `$CARGO_TARGET_DIR/release/bundle/macos/ReelSluice.app` if `CARGO_TARGET_DIR` is set).

For end-user installation instructions and macOS Gatekeeper steps for ad-hoc signed preview `.dmg` downloads, see [docs/desktop.md](../docs/desktop.md).

## Related Documentation

- [Desktop User Guide](../docs/desktop.md)
- [Recorded Demos](../docs/demos.md)
- [Compatibility Guide](../docs/compatibility.md)
- [Contributing Guide](../CONTRIBUTING.md)
- [Security Policy](../SECURITY.md)
