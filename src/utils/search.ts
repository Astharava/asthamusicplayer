/** The same rules as the backend's `library::text::normalize`. */
export function normalizeSearch(text: string): string {
  return text
    .normalize("NFKC")
    .toLowerCase()
    .replace(/[\u30a1-\u30f6]/g, (c) => String.fromCharCode(c.charCodeAt(0) - 0x60));
}

/** Every word of `query` must occur somewhere in the normalised `haystack`. */
export function matches(haystack: string, query: string): boolean {
  return normalizeSearch(query)
    .split(/\s+/)
    .every((word) => haystack.includes(word));
}

const collator = new Intl.Collator("ja", { numeric: true, sensitivity: "base" });

export function compareText(a: string, b: string): number {
  return collator.compare(a, b);
}
