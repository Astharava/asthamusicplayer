import { describe, expect, it } from "vitest";
import { formatDuration } from "./format";

describe("formatDuration", () => {
  it.each([
    [0, "0:00"],
    [65_000, "1:05"],
    [3_661_000, "1:01:01"],
    [-5, "0:00"],
  ])("formats %d ms", (ms, expected) => {
    expect(formatDuration(ms)).toBe(expected);
  });
});
