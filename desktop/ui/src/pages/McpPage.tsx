import { useEffect, useState } from "react";
import Card from "../components/Card";
import PageHeader from "../components/PageHeader";
import { useAppSettings } from "../i18n/AppSettingsContext";
import type { BuildInfo, ReelSluiceCliInfo } from "../lib/tauri";
import { tauri } from "../lib/tauri";

type Props = { build: BuildInfo | null };

export default function McpPage({ build }: Props) {
  const { tr } = useAppSettings();
  const [copied, setCopied] = useState(false);
  const [cli, setCli] = useState<ReelSluiceCliInfo | null>(null);

  useEffect(() => {
    tauri.reelsluiceCliInfo().then(setCli).catch(console.error);
  }, []);

  const command = cli?.command ?? "reelsluice";
  const args = cli?.mcp_stdio_args ?? ["mcp", "--stdio"];
  const snippet = `{
  "mcpServers": {
    "reelsluice": {
      "command": ${JSON.stringify(command)},
      "args": ${JSON.stringify(args)}
    }
  }
}`;

  const bundled = cli?.bundled ? tr("mcp.cli.bundled") : tr("mcp.cli.path");

  return (
    <div className="page">
      <PageHeader title={tr("mcp.title")} lead={tr("mcp.lead")} />
      <Card title={tr("mcp.snippet")} className="mcp-panel">
        <p className="muted mcp-env-line">
          {tr("mcp.channel", {
            product: build?.product_name ?? "ReelSluice",
            channel: "OSS",
            version: build?.version ?? "…",
          })}
        </p>
        <p className="muted mcp-env-line">{tr("mcp.cli", { path: cli?.resolved_path ?? "…", bundled })}</p>
        <pre className="log json-preview mcp-snippet">{snippet}</pre>
        <div className="btn-row">
          <button
            type="button"
            onClick={async () => {
              await navigator.clipboard.writeText(snippet);
              setCopied(true);
              setTimeout(() => setCopied(false), 1500);
            }}
          >
            {tr("common.copyConfig")}
          </button>
          {copied && <span className="alert-success">{tr("common.copied")}</span>}
        </div>
      </Card>
    </div>
  );
}
