import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

export type BuildInfo = {
  version: string;
  product_name: string;
};

export type JobView = {
  id: string;
  url: string;
  status: string;
  progress: number;
  output_path?: string | null;
  error?: string | null;
};

export type ManifestEntry = {
  path: string;
  name: string;
  modified_ms: number;
  size_bytes: number;
};

export type UiLocale = "en" | "zh-Hans" | "yue-HK";
export type UiTheme = "dark" | "light" | "system";

export type DesktopSettings = {
  download_dir: string;
  default_referer: string;
  manifest_scan_dir: string;
  ingest_after_download: boolean;
  ui_locale?: UiLocale | string;
  ui_theme?: UiTheme | string;
  welcome_completed?: boolean;
};

export type ProxyStatus = {
  running: boolean;
  bind: string;
  referer?: string | null;
  url?: string | null;
};

export type ReelSluiceCliInfo = {
  command: string;
  resolved_path: string;
  bundled: boolean;
  mcp_stdio_args: string[];
};

export const tauri = {
  buildInfo: () => invoke<BuildInfo>("build_info"),
  startDownloadJob: (url: string, referer: string | null) =>
    invoke<string>("start_download_job", { url, referer }),
  listDownloadJobs: () => invoke<JobView[]>("list_download_jobs"),
  cancelDownloadJob: (jobId: string) =>
    invoke<boolean>("cancel_download_job", { jobId }),
  revealInFinder: (path: string) => invoke<void>("reveal_in_finder", { path }),
  listManifests: (dir?: string | null) =>
    invoke<ManifestEntry[]>("list_manifests", { dir: dir ?? null }),
  readManifestFile: (path: string) =>
    invoke<string>("read_manifest_file", { path }),
  loadSettings: () => invoke<DesktopSettings>("load_desktop_settings"),
  saveSettings: (settings: DesktopSettings) =>
    invoke<void>("save_desktop_settings", { settings }),
  proxyStart: (bind: string, referer: string | null) =>
    invoke<ProxyStatus>("proxy_start", { bind, referer }),
  proxyStop: () => invoke<ProxyStatus>("proxy_stop"),
  proxyStatus: () => invoke<ProxyStatus>("proxy_status"),
  reelsluiceCliInfo: () => invoke<ReelSluiceCliInfo>("reelsluice_cli_info"),
  onDownloadJobs: (handler: (jobs: JobView[]) => void) =>
    listen<JobView[]>("download-jobs", (e) => handler(e.payload)),
};
