import i18n, { type Resource } from "i18next";
import { initReactI18next } from "react-i18next";
import commonEn from "./locales/en/common.json";

export const SUPPORTED_LOCALES = ["en"] as const; // English-only build (fork decision)
export type Locale = (typeof SUPPORTED_LOCALES)[number];

/**
 * Feature namespaces are discovered at build time: every
 * `src/features/<name>/locales/<lng>.json` becomes namespace `<name>`.
 * Features never touch this file to add strings.
 */
const featureFiles = import.meta.glob<{ default: Record<string, unknown> }>(
  "/src/features/*/locales/*.json",
  {
    eager: true,
  },
);

function buildResources(): Resource {
  const resources: Resource = { en: { common: commonEn } };
  for (const [path, mod] of Object.entries(featureFiles)) {
    const match = /\/features\/([^/]+)\/locales\/([a-z]{2})\.json$/.exec(path);
    if (!match) continue;
    const [, ns, lng] = match;
    if (!ns || !lng) continue;
    resources[lng] ??= {};
    const bucket = resources[lng];
    if (bucket) bucket[ns] = mod.default;
  }
  return resources;
}

void i18n.use(initReactI18next).init({
  resources: buildResources(),
  lng: "en",
  fallbackLng: "en",
  defaultNS: "common",
  ns: ["common"],
  interpolation: { escapeValue: false },
  returnNull: false,
});

export function setLocale(_lng: string) {
  // English-only build: any stored/configured locale resolves to English.
  void i18n.changeLanguage("en");
  document.documentElement.lang = "en";
}

export default i18n;
