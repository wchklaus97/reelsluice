# Security Policy

## Supported Versions

Security fixes are applied to the latest releases on the `main` branch:

| Component | Version | Supported |
| --- | --- | --- |
| `reelsluice` CLI & `reelsluice-core` | `0.1.x` (current: `0.1.1`) | Yes |
| `reelsluice-desktop` | `desktop-v0.1.0` (`0.1.0`) | Yes |

## Reporting a Vulnerability

Please **do not** report security vulnerabilities through public GitHub issues or pull requests.

Instead, submit a private report using GitHub Security Advisories for this repository:

- [Report a vulnerability via GitHub Security Advisories](https://github.com/wchklaus97/reelsluice/security/advisories/new)

To help triage and fix the issue quickly, please include:

- The affected component (CLI, `reelsluice-core`, MCP server, or Desktop app)
- Version or commit SHA (`reelsluice --help` / `git rev-parse --short HEAD`) and operating system
- Clear, minimal steps to reproduce the issue (using sanitized or local test inputs)
- Potential impact and any suggested remediation

We will acknowledge your report, investigate the issue, and coordinate a fix before any public disclosure.

## Practical Security & Privacy Notes for Users

Because ReelSluice interacts with local files, HTTP headers, and FFmpeg processes, keep these operational safeguards in mind:

### 1. Keep the HLS proxy bound to loopback (`127.0.0.1`)

`reelsluice proxy` and `reelsluice hls --via-proxy` bind to `127.0.0.1:3033` by default, and the Desktop app enforces loopback-only addresses (`127.0.0.1` / `::1`).

- **Never** bind the CLI proxy to `0.0.0.0` or a LAN/public interface. The local proxy rewrites playlists and attaches any configured `Referer` or `Cookie` headers to upstream requests without client authentication; exposing it beyond loopback would allow other devices on the network to relay requests using your headers.

### 2. Never share cookies, credentials, or signed URLs

- Do **not** paste `Cookie` headers, `Authorization` tokens, or time-limited/signed `.m3u8` URLs into GitHub issues, pull requests, screenshots, or shared logs.
- Be aware that passing `--cookie` or signed URLs directly as command-line arguments can be recorded in shell history (such as `~/.zsh_history` or `~/.bash_history`) and may be visible in local process listings while running.

### 3. Inspect `ContentManifest` files before sharing

`ContentManifest` JSON files written by `reelsluice ingest` or the Desktop app can include:

- Absolute local filesystem paths (`assets.video.uri`)
- Source URLs (`source.url`), which may contain query parameters or tokens
- `Referer` headers (`source.referer`)

Review and redact any sensitive paths or URLs before sharing manifests externally or attaching them to bug reports.

### 4. Verify desktop downloads and local builds

- Official preview builds are published only under [GitHub Releases](https://github.com/wchklaus97/reelsluice/releases).
- The `desktop-v0.1.0` macOS preview `.dmg` is ad-hoc signed and not notarized by Apple; if you prefer, build from source with `./desktop/build-macos.sh` (which remaps and verifies that local build paths are excluded from the resulting binaries).

### 5. Authorized streams only

ReelSluice is intended solely for authorized HLS streams and local media. Do not use it to circumvent DRM or access controls.
