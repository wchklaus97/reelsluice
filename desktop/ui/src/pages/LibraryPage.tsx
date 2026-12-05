import { useEffect, useState } from "react";
import Card from "../components/Card";
import EmptyState from "../components/EmptyState";
import PageHeader from "../components/PageHeader";
import { useAppSettings } from "../i18n/AppSettingsContext";
import { tauri, type ManifestEntry } from "../lib/tauri";

export default function LibraryPage() {
  const { tr } = useAppSettings();
  const [scanDir, setScanDir] = useState("");
  const [entries, setEntries] = useState<ManifestEntry[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [preview, setPreview] = useState("");
  const [error, setError] = useState("");

  async function refresh(dir?: string) {
    setError("");
    try {
      const list = await tauri.listManifests(dir || null);
      setEntries(list);
      if (selected && !list.some((e) => e.path === selected)) {
        setSelected(null);
        setPreview("");
      }
    } catch (e) {
      setError(String(e));
    }
  }

  useEffect(() => {
    tauri.loadSettings().then((s) => {
      setScanDir(s.manifest_scan_dir);
      void refresh(s.manifest_scan_dir);
    });
  }, []);

  async function openFile(path: string) {
    setSelected(path);
    try {
      const text = await tauri.readManifestFile(path);
      try {
        setPreview(JSON.stringify(JSON.parse(text), null, 2));
      } catch {
        setPreview(text);
      }
    } catch (e) {
      setError(String(e));
    }
  }

  return (
    <div className="page">
      <PageHeader title={tr("library.title")} lead={tr("library.lead")} />
      <Card title={tr("library.catalog")}>
        <label>
          {tr("library.scanDir")}
          <input
            value={scanDir}
            onChange={(e) => setScanDir(e.target.value)}
            placeholder="~/.reelsluice/manifests"
          />
        </label>
        <div className="btn-row">
          <button type="button" className="secondary" onClick={() => refresh(scanDir)}>
            {tr("library.refreshIndex")}
          </button>
        </div>
        {error && <p className="muted" role="alert">{error}</p>}

        <div className="library-split">
          <div className="library-list-pane">
            {entries.length === 0 && !error ? (
              <EmptyState
                title={tr("library.empty.title")}
                hint={tr("library.empty.hint")}
              />
            ) : (
              <ul className="manifest-list" role="listbox" aria-label={tr("library.catalog")}>
                {entries.map((e) => (
                  <li key={e.path}>
                    <button
                      type="button"
                      className={`secondary manifest-row ${selected === e.path ? "selected" : ""}`}
                      onClick={() => openFile(e.path)}
                      aria-selected={selected === e.path}
                    >
                      {e.name}
                    </button>
                    <span className="muted">{(e.size_bytes / 1024).toFixed(1)} KB</span>
                  </li>
                ))}
              </ul>
            )}
          </div>
          <div className="library-preview-pane">
            <h4 className="preview-label">{tr("library.preview")}</h4>
            {preview ? (
              <pre className="log json-preview">{preview}</pre>
            ) : (
              <p className="muted preview-placeholder">{tr("library.selectHint")}</p>
            )}
          </div>
        </div>
      </Card>
    </div>
  );
}
