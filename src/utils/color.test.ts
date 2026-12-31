import { describe, expect, it } from "vitest";
import { ACCENT_PRESETS, DEFAULT_ACCENT, accentTokens, contrastRatio, normalizeHex } from "./color";

const EXTREMES = ["#000000", "#ffffff", "#ffff00", "#000080", "#202020", "#303030", "#808080"];
const ALL = [...ACCENT_PRESETS.map((p) => p.hex), ...EXTREMES];

describe("normalizeHex", () => {
  it.each([
    ["#8B5CF6", "#8b5cf6"],
    ["8b5cf6", "#8b5cf6"],
    ["  #abc ", "#aabbcc"],
  ])("accepts %s", (input, expected) => {
    expect(normalizeHex(input)).toBe(expected);
  });

  it.each(["", "#", "#12", "#1234", "#gggggg", "red", "#12345678"])("rejects %j", (input) => {
    expect(normalizeHex(input)).toBeNull();
  });
});

describe("accent presets", () => {
  it("defaults to the specified violet and offers eight presets", () => {
    expect(DEFAULT_ACCENT).toBe("#8b5cf6");
    expect(ACCENT_PRESETS.map((p) => p.name)).toEqual([
      "Violet", "Purple", "Blue", "Cyan", "Emerald", "Red", "Pink", "Amber",
    ]);
  });
});

describe("accentTokens keeps the UI readable for any accent", () => {
  it.each(ALL)("%s: text on accent fills meets 4.5:1, including hover", (hex) => {
    const t = accentTokens(hex);
    expect(t["--accent-color"]).toBe(hex);
    expect(contrastRatio(t["--accent-foreground"], t["--accent-color"])).toBeGreaterThanOrEqual(4.5);
    expect(contrastRatio(t["--accent-foreground"], t["--accent-hover"])).toBeGreaterThanOrEqual(4.5);
  });

  it.each(ALL)("%s: focus and progress colour stays visible on every surface", (hex) => {
    const visible = accentTokens(hex)["--accent-visible"];
    for (const surface of ["#202020", "#242424", "#292929", "#303030"]) {
      expect(contrastRatio(visible, surface)).toBeGreaterThanOrEqual(3);
    }
  });

  it.each(ALL)("%s: primary text stays readable on selected and muted rows", (hex) => {
    const t = accentTokens(hex);
    expect(contrastRatio("#eeeeee", t["--selection-color"])).toBeGreaterThanOrEqual(4.5);
    expect(contrastRatio("#eeeeee", t["--accent-muted"])).toBeGreaterThanOrEqual(4.5);
  });
});
