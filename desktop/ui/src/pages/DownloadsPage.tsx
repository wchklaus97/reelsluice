import { useEffect, useState } from "react";
import Card from "../components/Card";
import EmptyState from "../components/EmptyState";
import PageHeader from "../components/PageHeader";
import { useAppSettings } from "../i18n/AppSettingsContext";
import { tauri, type JobView } from "../lib/tauri";


function needsRefererHint(error: string | null | undefined): boolean {
  if (!error) return false;
  const e = error.toLowerCase();
  return e.includes("referer") || e.includes("403") || e.includes("401") || e.includes("forbidden");
}

export default function DownloadsPage() {
  const { tr } = useAppSettings();
  const [pageUrl, setPageUrl] = useState("");
  const [referer, setReferer] = useState("");
  const [log, setLog] = useState("");
  const [busy, setBusy] = useState(false);
  const [jobs, setJobs] = useState<JobView[]>([]);
  const [showRefererBanner, setShowRefererBanner] = useState(false);

  useEffect(() => {
    tauri.loadSettings().then((s) => {
      if (s.default_referer) setReferer(s.default_referer);
    });
    tauri.listDownloadJobs().then(setJobs).catch(console.error);
    const unlisten = tauri.onDownloadJobs(setJobs);
    return () => {
      unlisten.then((f) => f());
    };
  }, []);

  useEffect(() => {
    if (jobs.some((j) => needsRefererHint(j.error))) {
      setShowRefererBanner(true);
    }
  }, [jobs]);

  async function onDownload() {
    if (!pageUrl.trim()) {
      setLog(tr("downloads.log.needUrl"));
      return;
    }
    setShowRefererBanner(false);
    setBusy(true);
    setLog(tr("downloads.log.queued"));
    try {
      const id = await tauri.startDownloadJob(pageUrl.trim(), referer.trim() || null);
      setLog(tr("downloads.log.job", { id: id.slice(0, 8) }));
    } catch (e) {
      const msg = String(e);
      setLog(tr("downloads.log.error", { error: msg }));
      if (needsRefererHint(msg)) setShowRefererBanner(true);
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="page">
      <PageHeader title={tr("downloads.title")} lead={tr("downloads.lead")} />

      <div className="downloads-stack">
        <div className="downloads-panels">
        <Card title={tr("downloads.new")}>
          {showRefererBanner && (
            <div className="alert-warning" role="alert">
              <strong className="alert-warning-title">{tr("downloads.referer.bannerTitle")}</strong>
              <p className="alert-warning-body">{tr("downloads.referer.banner")}</p>
            </div>
          )}
          <label>
            {tr("downloads.url")}
            <input
              type="url"
              value={pageUrl}
              onChange={(e) => setPageUrl(e.target.value)}
              placeholder={tr("downloads.url.placeholder")}
            />
          </label>
          <label>
            {tr("downloads.referer")}
            <input
              type="url"
              value={referer}
              onChange={(e) => {
                setReferer(e.target.value);
                if (e.target.value.trim()) setShowRefererBanner(false);
              }}
              placeholder={tr("downloads.referer.placeholder")}
              aria-describedby="referer-help"
            />
            <span id="referer-help" className="field-hint">
              {tr("downloads.referer.help")}
            </span>
          </label>
          <button type="button" disabled={busy} onClick={onDownload}>
            {busy ? tr("downloads.starting") : tr("downloads.start")}
          </button>
          {log ? (
            <pre className="log" aria-live="polite">
              {log}
            </pre>
          ) : null}
        </Card>

        <Card title={tr("downloads.queue")} className="downloads-queue-card">
        {jobs.length === 0 ? (
          <EmptyState
            icon={
              <svg className="empty-state-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="1.5" aria-hidden>
                <path d="M12 3v12m0 0l4-4m-4 4l-4-4M4 17v2a2 2 0 002 2h12a2 2 0 002-2v-2" />
              </svg>
            }
            title={tr("downloads.empty.title")}
            hint={tr("downloads.empty.hint")}
          />
        ) : (
          <ul className="job-list">
            {jobs.map((j) => (
              <li key={j.id}>
                <div className="job-meta">
                  <code className="job-id">job {j.id.slice(0, 4)}…</code>
                  <span className="job-status">{j.status}</span>
                  <span className="job-progress-wrap" aria-label={`${j.progress}%`}>
                    <span className="job-progress-bar" style={{ width: `${Math.min(100, Math.max(0, j.progress))}%` }} />
                  </span>
                  <span className="muted">{j.progress}%</span>
                  <span className="muted job-url-truncate" title={j.url}>
                    {j.url}
                  </span>
                </div>
                {j.error && <pre className="log">{j.error}</pre>}
                <div className="btn-row">
                  {j.output_path && (
                    <button
                      type="button"
                      className="secondary"
                      onClick={() => tauri.revealInFinder(j.output_path!)}
                    >
                      {tr("common.revealFinder")}
                    </button>
                  )}
                  {j.status !== "done" && j.status !== "failed" && (
                    <button type="button" className="secondary" onClick={() => tauri.cancelDownloadJob(j.id)}>
                      {tr("common.cancel")}
                    </button>
                  )}
                </div>
              </li>
            ))}
          </ul>
        )}
        </Card>
        </div>
      </div>
    </div>
  );
}
