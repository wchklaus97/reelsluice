import { useEffect, useState, type ReactNode } from "react";
import { NavLink, Navigate, Route, Routes, useLocation } from "react-router-dom";
import { useAppSettings } from "./i18n/AppSettingsContext";
import { tauri, type BuildInfo } from "./lib/tauri";
import DownloadsPage from "./pages/DownloadsPage";
import LibraryPage from "./pages/LibraryPage";
import McpPage from "./pages/McpPage";
import ProxyPage from "./pages/ProxyPage";
import SettingsPage from "./pages/SettingsPage";
import WelcomePage from "./pages/WelcomePage";

type NavItem = {
  to: string;
  labelKey: string;
  icon: ReactNode;
};

const iconProps = {
  width: 18,
  height: 18,
  viewBox: "0 0 24 24",
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 1.75,
  strokeLinecap: "round" as const,
  strokeLinejoin: "round" as const,
  className: "nav-icon",
  "aria-hidden": true,
};

const nav: NavItem[] = [
  {
    to: "/",
    labelKey: "nav.downloads",
    icon: (
      <svg {...iconProps}>
        <path d="M12 3v12m0 0l4-4m-4 4l-4-4M4 17v2a2 2 0 002 2h12a2 2 0 002-2v-2" />
      </svg>
    ),
  },
  {
    to: "/library",
    labelKey: "nav.library",
    icon: (
      <svg {...iconProps}>
        <path d="M4 6a2 2 0 012-2h3v16H6a2 2 0 01-2-2V6zm8-2h6a2 2 0 012 2v10a2 2 0 01-2 2h-6V4z" />
      </svg>
    ),
  },
  {
    to: "/proxy",
    labelKey: "nav.proxy",
    icon: (
      <svg {...iconProps}>
        <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
      </svg>
    ),
  },
  {
    to: "/mcp",
    labelKey: "nav.mcp",
    icon: (
      <svg {...iconProps}>
        <path d="M12 2L2 7l10 5 10-5-10-5zM2 17l10 5 10-5M2 12l10 5 10-5" />
      </svg>
    ),
  },
  {
    to: "/settings",
    labelKey: "nav.settings",
    icon: (
      <svg {...iconProps}>
        <path d="M12 15a3 3 0 100-6 3 3 0 000 6z" />
        <path d="M19.4 15a1.65 1.65 0 00.33 1.82l.06.06a2 2 0 010 2.83 2 2 0 01-2.83 0l-.06-.06a1.65 1.65 0 00-1.82-.33 1.65 1.65 0 00-1 1.51V21a2 2 0 01-4 0v-.09A1.65 1.65 0 009 19.4a1.65 1.65 0 00-1.82.33l-.06.06a2 2 0 01-2.83 0 2 2 0 010-2.83l.06-.06A1.65 1.65 0 004.68 15a1.65 1.65 0 00-1.51-1H3a2 2 0 010-4h.09A1.65 1.65 0 004.6 9a1.65 1.65 0 00-.33-1.82l-.06-.06a2 2 0 012.83-2.83l.06.06A1.65 1.65 0 009 4.68a1.65 1.65 0 001-1.51V3a2 2 0 014 0v.09a1.65 1.65 0 001 1.51 1.65 1.65 0 001.82-.33l.06-.06a2 2 0 012.83 2.83l-.06.06A1.65 1.65 0 0019.4 9a1.65 1.65 0 001.51 1H21a2 2 0 010 4h-.09a1.65 1.65 0 00-1.51 1z" />
      </svg>
    ),
  },
];

function WelcomeGate({ children }: { children: ReactNode }) {
  const { settings, ready } = useAppSettings();
  const location = useLocation();
  if (!ready) return null;
  if (!settings?.welcome_completed && location.pathname !== "/welcome") {
    return <Navigate to="/welcome" replace />;
  }
  return <>{children}</>;
}

export default function App() {
  const { tr, ready } = useAppSettings();
  const [build, setBuild] = useState<BuildInfo | null>(null);

  useEffect(() => {
    tauri.buildInfo().then(setBuild).catch(console.error);
  }, []);


  if (!ready) {
    return (
      <div className="layout">
        <main className="content">
          <p className="muted">{tr("common.loading")}</p>
        </main>
      </div>
    );
  }

  return (
    <WelcomeGate>
      <div className="layout">
        <aside className="sidebar">
          <div className="sidebar-brand">
            <div className="sidebar-logo" aria-hidden="true">
              R
            </div>
            <div className="sidebar-brand-text">
              <h1>{tr("app.name")}</h1>
              {build && (
                <span className="channel-badge">
                  v{build.version}
                </span>
              )}
            </div>
          </div>
          <nav aria-label={tr("nav.main")}>
            {nav.map((item) => (
              <NavLink
                key={item.to}
                to={item.to}
                end={item.to === "/"}
                className={({ isActive }) => (isActive ? "active" : undefined)}
              >
                {item.icon}
                {tr(item.labelKey)}
              </NavLink>
            ))}
          </nav>

        </aside>
        <main className="content">
          <Routes>
            <Route path="/welcome" element={<WelcomePage />} />
            <Route path="/" element={<DownloadsPage />} />
            <Route path="/library" element={<LibraryPage />} />
            <Route path="/settings" element={<SettingsPage />} />
            <Route path="/proxy" element={<ProxyPage />} />
            <Route path="/mcp" element={<McpPage build={build} />} />
          </Routes>
        </main>
      </div>
    </WelcomeGate>
  );
}
