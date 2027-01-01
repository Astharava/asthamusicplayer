import { describe, expect, it } from "vitest";
import { compareText, matches, normalizeSearch } from "./search";

describe("search", () => {
  // The backend builds Track.search with the same rules (library/text.rs).
  it("ignores width, case and kana type", () => {
    expect(normalizeSearch("ＡＢＣ ﾃｽﾄ テスト")).toBe("abc てすと てすと");
  });

  it("matches every word, in any order", () => {
    const haystack = normalizeSearch("残酷な天使のテーゼ\n宇多田ヒカル");
    expect(matches(haystack, "ひかる　ﾃｰｾﾞ")).toBe(true);
    expect(matches(haystack, "ひかる 初恋")).toBe(false);
    expect(matches(haystack, "   ")).toBe(true);
  });

  it("does not match across two fields", () => {
    expect(matches("abc\ndef", "cde")).toBe(false);
  });

  it("sorts numbers naturally and kana in Japanese order", () => {
    expect(["10 b", "9 a", "アイ", "あお", "かき"].sort(compareText)).toEqual([
      "9 a", "10 b", "アイ", "あお", "かき",
    ]);
  });
});
