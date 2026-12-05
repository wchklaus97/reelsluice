import { useEffect, useState } from "react";
import Card from "../components/Card";
import PageHeader from "../components/PageHeader";
import { LOCALE_OPTIONS } from "../i18n";
import { useAppSettings } from "../i18n/AppSettingsContext";
import type { UiLocale, UiTheme } from "../lib/tauri";

export default function SettingsPage() {
  const { tr, settings, ready, setLocale, setTheme, patchSettings, labelLocale } = useAppSettings();
  const [local, setLocal] = useState(settings);
  const [saved, setSaved] = useState(false);

  useEffect(() => {
    setLocal(settings);
  }, [settings]);

  if (!ready || !local) {
    return (
      <div className="page">
        <PageHeader title={tr("settings.title")} />
        <p className="muted">{tr("common.loading")}</p>
      </div>
    );
  }

  return (
    <div className="page">
      <PageHeader title={tr("settings.title")} lead={tr("settings.lead")} />
      <Card title={tr("settings.paths")}>
        <label>
          {tr("settings.downloadDir")}
          <input
            value={local.download_dir}
            onChange={(e) => setLocal({ ...local, download_dir: e.target.value })}
          />
        </label>
        <label>
          {tr("settings.defaultReferer")}
          <input
            value={local.default_referer}
            onChange={(e) => setLocal({ ...local, default_referer: e.target.value })}
          />
        </label>
        <label>
          {tr("settings.manifestDir")}
          <input
            value={local.manifest_scan_dir}
            onChange={(e) => setLocal({ ...local, manifest_scan_dir: e.target.value })}
          />
        </label>
        <label className="checkbox-row">
          <input
            type="checkbox"
            checked={local.ingest_after_download ?? true}
            onChange={(e) =>
              setLocal({
                ...local,
                ingest_after_download: e.target.checked,
              })
            }
          />
          {tr("settings.ingest")}
        </label>
      </Card>

      <Card title={tr("settings.appearance")}>
        <label>
          {tr("settings.theme")}
          <select
            value={local.ui_theme ?? "dark"}
            onChange={async (e) => {
              const ui_theme = e.target.value as UiTheme;
              setLocal({ ...local, ui_theme });
              await setTheme(ui_theme);
            }}
          >
            <option value="dark">{tr("settings.theme.dark")}</option>
            <option value="light">{tr("settings.theme.light")}</option>
            <option value="system">{tr("settings.theme.system")}</option>
          </select>
        </label>
        <label>
          {tr("settings.language")}
          <select
            value={local.ui_locale ?? "en"}
            onChange={async (e) => {
              const ui_locale = e.target.value as UiLocale;
              setLocal({ ...local, ui_locale });
              await setLocale(ui_locale);
            }}
            aria-label={tr("settings.language")}
          >
            {LOCALE_OPTIONS.map((l) => (
              <option key={l} value={l}>
                {labelLocale(l)}
              </option>
            ))}
          </select>
          <span className="field-hint">{tr("settings.language.hint")}</span>
        </label>
      </Card>

      <div className="btn-row">
        <button
          type="button"
          onClick={async () => {
            await patchSettings(local);
            setSaved(true);
            setTimeout(() => setSaved(false), 2000);
          }}
        >
          {tr("common.save")}
        </button>
        {saved && <span className="alert-success">{tr("common.saved")}</span>}
      </div>
    </div>
  );
}
