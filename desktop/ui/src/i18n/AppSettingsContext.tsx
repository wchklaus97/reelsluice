import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { tauri, type DesktopSettings, type UiLocale, type UiTheme } from "../lib/tauri";
import { localeLabel, normalizeLocale, t as translate } from "./index";

type Ctx = {
  locale: UiLocale;
  theme: UiTheme;
  settings: DesktopSettings | null;
  ready: boolean;
  setLocale: (locale: UiLocale, persist?: boolean) => Promise<void>;
  setTheme: (theme: UiTheme, persist?: boolean) => Promise<void>;
  patchSettings: (patch: Partial<DesktopSettings>) => Promise<void>;
  tr: (key: string, params?: Record<string, string>) => string;
  labelLocale: (l: UiLocale) => string;
};

const AppSettingsContext = createContext<Ctx | null>(null);

function resolveTheme(theme: UiTheme): "dark" | "light" {
  if (theme === "light") return "light";
  if (theme === "dark") return "dark";
  return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
}

function applyThemeToDom(theme: UiTheme) {
  const resolved = resolveTheme(theme);
  document.documentElement.setAttribute("data-theme", resolved);
  document.documentElement.setAttribute("data-theme-pref", theme);
}

export function AppSettingsProvider({ children }: { children: ReactNode }) {
  const [settings, setSettings] = useState<DesktopSettings | null>(null);
  const [ready, setReady] = useState(false);

  useEffect(() => {
    tauri
      .loadSettings()
      .then((s) => {
        setSettings({
          ...s,
          ui_locale: normalizeLocale(s.ui_locale),
          ui_theme: (s.ui_theme as UiTheme) || "dark",
          welcome_completed: s.welcome_completed ?? false,
        });
        applyThemeToDom((s.ui_theme as UiTheme) || "dark");
        setReady(true);
      })
      .catch((e) => {
        console.error(e);
        setReady(true);
      });
  }, []);

  const locale = normalizeLocale(settings?.ui_locale);
  const theme = ((settings?.ui_theme as UiTheme) || "dark") as UiTheme;

  const persist = useCallback(async (next: DesktopSettings) => {
    await tauri.saveSettings(next);
    setSettings(next);
  }, []);

  const setLocale = useCallback(
    async (next: UiLocale, doPersist = true) => {
      if (!settings) return;
      const merged = { ...settings, ui_locale: next };
      setSettings(merged);
      if (doPersist) await persist(merged);
    },
    [persist, settings],
  );

  const setTheme = useCallback(
    async (next: UiTheme, doPersist = true) => {
      if (!settings) return;
      const merged = { ...settings, ui_theme: next };
      setSettings(merged);
      applyThemeToDom(next);
      if (doPersist) await persist(merged);
    },
    [persist, settings],
  );

  const patchSettings = useCallback(
    async (patch: Partial<DesktopSettings>) => {
      if (!settings) return;
      const merged = { ...settings, ...patch };
      if (patch.ui_theme) applyThemeToDom(patch.ui_theme as UiTheme);
      await persist(merged);
    },
    [persist, settings],
  );

  const tr = useCallback(
    (key: string, params?: Record<string, string>) => translate(locale, key, params),
    [locale],
  );

  const value = useMemo<Ctx>(
    () => ({
      locale,
      theme,
      settings,
      ready,
      setLocale,
      setTheme,
      patchSettings,
      tr,
      labelLocale: localeLabel,
    }),
    [locale, theme, settings, ready, setLocale, setTheme, patchSettings, tr],
  );

  return <AppSettingsContext.Provider value={value}>{children}</AppSettingsContext.Provider>;
}

export function useAppSettings(): Ctx {
  const ctx = useContext(AppSettingsContext);
  if (!ctx) throw new Error("useAppSettings outside provider");
  return ctx;
}
