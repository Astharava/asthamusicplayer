import { readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";

const root = resolve(process.cwd(), "src");
const sources = readdirSync(root, { recursive: true, encoding: "utf8" })
  .filter((f) => /\.(css|tsx?|html)$/.test(f) && !/\.test\.tsx?$/.test(f))
  .map((f) => ({ file: f.replaceAll("\\", "/"), text: readFileSync(join(root, f), "utf8") }));

const offenders = (pattern: RegExp, allow: string[] = []) =>
  sources.filter((s) => !allow.includes(s.file) && pattern.test(s.text)).map((s) => s.file);

describe("visual design rules", () => {
  it("has sources to check", () => {
    expect(sources.length).toBeGreaterThan(10);
  });

  it("uses no gradients", () => {
    expect(offenders(/gradient|bg-linear|bg-radial|bg-conic/i)).toEqual([]);
  });

  it("uses no blur, translucency effects or glow shadows", () => {
    expect(offenders(/backdrop-|blur\(|\bblur-|box-shadow|\bshadow-|drop-shadow/)).toEqual([]);
  });

  it("keeps accent colours in the central tokens only", () => {
    expect(offenders(/#8b5cf6|\b(bg|text|border|ring)-(violet|purple)-/i, ["utils/color.ts", "styles/tokens.css"])).toEqual([]);
  });

  it("never upper-cases or force-breaks text", () => {
    expect(offenders(/text-transform:\s*uppercase|\buppercase\b|break-all/)).toEqual([]);
  });
});
