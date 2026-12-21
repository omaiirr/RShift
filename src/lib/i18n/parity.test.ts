import { describe, expect, it } from "vitest";
import commonEn from "./locales/en/common.json";

/** English-only build: every namespace must ship a non-empty en.json. */
const features = import.meta.glob<{ default: unknown }>("/src/features/*/locales/*.json", { eager: true });
const personal = import.meta.glob<{ default: unknown }>("/src/personal/locales/*.json", { eager: true });

function enNamespaces(): Map<string, unknown> {
  const map = new Map<string, unknown>([["common", commonEn]]);
  for (const [path, mod] of Object.entries(features)) {
    const m = /\/features\/([^/]+)\/locales\/en\.json$/.exec(path);
    if (m?.[1]) map.set(m[1], mod.default);
  }
  for (const [path, mod] of Object.entries(personal)) {
    if (/\/personal\/locales\/en\.json$/.test(path)) map.set("personal", mod.default);
  }
  return map;
}

describe("i18n", () => {
  it("common: en.json is defined and non-empty", () => {
    expect(commonEn).toBeTypeOf("object");
    expect(Object.keys(commonEn).length).toBeGreaterThan(0);
  });

  for (const [ns, bundle] of enNamespaces()) {
    it(`${ns}: en.json is defined and non-empty`, () => {
      expect(bundle, `${ns} has no en.json`).toBeDefined();
      expect(Object.keys(bundle as object).length).toBeGreaterThan(0);
    });
  }

  it("no French locale files remain (English-only build)", async () => {
    const all = import.meta.glob("/src/**/locales/fr.json");
    expect(Object.keys(all)).toEqual([]);
  });
});
