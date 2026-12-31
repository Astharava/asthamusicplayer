export const DEFAULT_ACCENT = "#8b5cf6";

export const ACCENT_PRESETS = [
  { name: "Violet", hex: "#8b5cf6" },
  { name: "Purple", hex: "#a855f7" },
  { name: "Blue", hex: "#3b82f6" },
  { name: "Cyan", hex: "#06b6d4" },
  { name: "Emerald", hex: "#10b981" },
  { name: "Red", hex: "#ef4444" },
  { name: "Pink", hex: "#ec4899" },
  { name: "Amber", hex: "#f59e0b" },
] as const;

/** Lightest neutral surface; a colour visible on it is visible on the darker ones. */
const LIGHTEST_SURFACE = "#303030";
const ROW_BASE = "#242424";

export type AccentToken =
  | "--accent-color"
  | "--accent-hover"
  | "--accent-muted"
  | "--accent-foreground"
  | "--accent-visible"
  | "--selection-color";

export function normalizeHex(input: string): string | null {
  const digits = input.trim().replace(/^#/, "").toLowerCase();
  if (!/^([0-9a-f]{3}|[0-9a-f]{6})$/.test(digits)) return null;
  return `#${digits.length === 3 ? digits.replace(/./g, "$&$&") : digits}`;
}

type Rgb = [number, number, number];

const toRgb = (hex: string): Rgb => {
  const n = parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
};

const toHex = (rgb: Rgb) => `#${rgb.map((c) => Math.round(c).toString(16).padStart(2, "0")).join("")}`;

/** Solid blend: `weight` of `color` over `base`. */
function mix(color: string, base: string, weight: number): string {
  const a = toRgb(color);
  const b = toRgb(base);
  return toHex([0, 1, 2].map((i) => (a[i] ?? 0) * weight + (b[i] ?? 0) * (1 - weight)) as Rgb);
}

function luminance(hex: string): number {
  const [r, g, b] = toRgb(hex).map((c) => {
    const s = c / 255;
    return s <= 0.04045 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  }) as Rgb;
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

/** WCAG 2.x contrast ratio, 1 to 21. */
export function contrastRatio(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

/** Derives every accent token from one user-chosen colour (`#rrggbb`). */
export function accentTokens(hex: string): Record<AccentToken, string> {
  const foreground = contrastRatio("#ffffff", hex) >= contrastRatio("#000000", hex) ? "#ffffff" : "#000000";

  // For outlines and progress on dark surfaces: lighten until it reaches 3:1.
  let visible = hex;
  for (let step = 1; contrastRatio(visible, LIGHTEST_SURFACE) < 3 && step <= 20; step++) {
    visible = mix("#ffffff", hex, step / 20);
  }

  return {
    "--accent-color": hex,
    // Move away from the foreground colour so hover never loses contrast.
    "--accent-hover": mix(foreground === "#ffffff" ? "#000000" : "#ffffff", hex, 0.15),
    "--accent-muted": mix(hex, ROW_BASE, 0.18),
    "--accent-foreground": foreground,
    "--accent-visible": visible,
    "--selection-color": mix(hex, ROW_BASE, 0.3),
  };
}

export function applyAccent(hex: string, target: HTMLElement = document.documentElement): void {
  for (const [name, value] of Object.entries(accentTokens(hex))) {
    target.style.setProperty(name, value);
  }
}
