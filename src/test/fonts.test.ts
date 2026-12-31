import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { openSync, type Font } from "fontkit";
import { describe, expect, it } from "vitest";
import { TEXT_SAMPLES } from "../utils/textSamples";

const read = (path: string) => readFileSync(resolve(process.cwd(), path), "utf8");

const FONT_CSS = "src/styles/fonts.css";
const FONT_FILE = "src/assets/fonts/NotoSansJP-wght.woff2";

/** Code point ranges of each @font-face; a face without unicode-range takes all. */
function faces(): [number, number][][] {
  return [...read(FONT_CSS).matchAll(/@font-face\s*{([^}]*)}/g)].map((face) => {
    const list = /unicode-range:\s*([^;]+);/.exec(face[1] ?? "")?.[1];
    if (!list) return [[0, 0x10ffff]];
    return list.split(",").map((part): [number, number] => {
      const [from = "", to = from] = part.trim().slice(2).split("-");
      return [parseInt(from, 16), parseInt(to, 16)];
    });
  });
}

const span = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, i) => from + i);

describe("bundled Japanese font", () => {
  // A base letter and its mark (ﾌﾞ) form one cluster, which the text engine
  // draws from one face. Splitting them across faces loses the mark.
  it("can draw every character cluster from a single face", () => {
    const all = faces();
    const covers = (face: [number, number][], cp: number) => face.some(([a, b]) => cp >= a && cp <= b);
    const segmenter = new Intl.Segmenter("ja");
    const split = TEXT_SAMPLES.flatMap((s) => Array.from(segmenter.segment(s.text), (g) => g.segment)).filter(
      (cluster) => {
        const points = Array.from(cluster, (ch) => ch.codePointAt(0) ?? 0);
        return !all.some((face) => points.every((cp) => covers(face, cp)));
      },
    );
    expect([...new Set(split)]).toEqual([]);
    expect(all).toHaveLength(1);
  });

  it("has a glyph for all kana, half-width and full-width forms, and every sample", () => {
    const font = openSync(resolve(process.cwd(), FONT_FILE)) as Font;
    const wanted = [
      ...span(0x3041, 0x3096), // hiragana
      ...span(0x3099, 0x30ff), // combining marks and katakana
      ...span(0x3000, 0x3015), // Japanese punctuation
      ...span(0xff01, 0xff5e), // full-width Latin
      ...span(0xff61, 0xff9f), // half-width katakana
      ...TEXT_SAMPLES.flatMap((s) => Array.from(s.text, (ch) => ch.codePointAt(0) ?? 0)),
    ];
    const missing = wanted.filter((cp) => !font.hasGlyphForCodePoint(cp));
    expect([...new Set(missing)].map((cp) => cp.toString(16))).toEqual([]);
  });

  it("is imported by the application entry point, so no network is needed", () => {
    expect(read("src/main.tsx")).toContain('import "./styles/fonts.css"');
  });
});

describe("font fallback stack", () => {
  const stack = (selector: string) => {
    const tokens = read("src/styles/tokens.css").replace(/\/\*[\s\S]*?\*\//g, "");
    const block = tokens.split("}").find((rule) => rule.split("{")[0]?.trim() === selector) ?? "";
    const value = /--font-ui:\s*([^;]+);/.exec(block)?.[1] ?? "";
    return value.split(",").map((f) => f.trim().replace(/['"]/g, ""));
  };

  // Linux fontconfig substitutes some other font for "Segoe UI", which could be
  // a Chinese one, so it must only be asked for on Windows.
  it("starts with the bundled font outside Windows and ends generic", () => {
    const families = stack(":root");
    expect(families[0]).toBe("Noto Sans JP Bundled");
    expect(families).not.toContain("Segoe UI");
    for (const fallback of ["Yu Gothic UI", "Meiryo", "Noto Sans JP", "Noto Sans CJK JP", "IPAGothic"]) {
      expect(families.indexOf(fallback)).toBeGreaterThan(0);
    }
    expect(families.at(-1)).toBe("sans-serif");
  });

  it("uses Segoe UI for Latin on Windows, with the bundled font next", () => {
    expect(stack(':root[data-platform="windows"]').slice(0, 2)).toEqual(["Segoe UI", "Noto Sans JP Bundled"]);
  });
});
