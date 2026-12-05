import type { UiLocale } from "../lib/tauri";
import en from "./en";
import zhHans from "./zh-Hans";
import yueHk from "./yue-HK";

const catalogs: Record<UiLocale, Record<string, string>> = {
  en,
  "zh-Hans": zhHans,
  "yue-HK": yueHk,
};

export function normalizeLocale(raw?: string | null): UiLocale {
  if (raw === "zh-Hans" || raw === "yue-HK" || raw === "en") return raw;
  return "en";
}

export function t(
  locale: UiLocale,
  key: string,
  params?: Record<string, string>,
): string {
  const table = catalogs[locale] ?? en;
  let text = table[key] ?? en[key] ?? key;
  if (params) {
    for (const [k, v] of Object.entries(params)) {
      text = text.replaceAll(`{{${k}}}`, v);
    }
  }
  return text;
}

export const LOCALE_OPTIONS: UiLocale[] = ["en", "zh-Hans", "yue-HK"];

export function localeLabel(locale: UiLocale): string {
  return en[`lang.${locale}`] ?? locale;
}
