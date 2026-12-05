import { useCallback, useEffect, useState } from "react";
import Card from "../components/Card";
import PageHeader from "../components/PageHeader";
import StatusPill from "../components/StatusPill";
import { useAppSettings } from "../i18n/AppSettingsContext";
import { tauri, type ProxyStatus } from "../lib/tauri";

export default function ProxyPage() {
  const { tr } = useAppSettings();
  const [bind, setBind] = useState("127.0.0.1:3033");
  const [referer, setReferer] = useState("");
  const [status, setStatus] = useState<ProxyStatus | null>(null);
  const [error, setError] = useState("");

  const refresh = useCallback(async () => {
    try {
      setStatus(await tauri.proxyStatus());
    } catch (e) {
      setError(String(e));
    }
  }, []);

  useEffect(() => {
    void refresh();
    tauri.loadSettings().then((s) => {
      if (s.default_referer) setReferer(s.default_referer);
    });
  }, [refresh]);

  async function onStart() {
    setError("");
    try {
      setStatus(await tauri.proxyStart(bind, referer.trim() || null));
    } catch (e) {
      setError(String(e));
    }
  }

  async function onStop() {
    setError("");
    try {
      setStatus(await tauri.proxyStop());
    } catch (e) {
      setError(String(e));
    }
  }

  const running = status?.running === true;

  return (
    <div className="page">
      <PageHeader title={tr("proxy.title")} lead={tr("proxy.lead")} />
      <Card title={tr("proxy.status")} className="proxy-panel">
        <div className="proxy-status-strip">
          <StatusPill running={running} label={running ? tr("proxy.running") : tr("proxy.stopped")} />
          {running && status?.url ? (
            <pre className="proxy-url" aria-label={tr("proxy.bind")}>
              {status.url}
            </pre>
          ) : null}
          <p className="muted proxy-hint">{tr("proxy.hint")}</p>
        </div>
        <label>
          {tr("proxy.bind")}
          <input value={bind} onChange={(e) => setBind(e.target.value)} disabled={running} />
        </label>
        <label>
          Referer
          <input
            type="url"
            value={referer}
            onChange={(e) => setReferer(e.target.value)}
            disabled={running}
          />
        </label>
        <div className="btn-row">
          <button type="button" disabled={running} onClick={onStart}>
            {tr("proxy.start")}
          </button>
          <button type="button" className="secondary btn-danger-muted" disabled={!running} onClick={onStop}>
            {tr("common.stop")}
          </button>
        </div>
        {error && <pre className="log">{error}</pre>}
      </Card>
    </div>
  );
}
