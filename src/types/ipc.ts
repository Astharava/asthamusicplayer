/** Mirrors the serialised Rust types in src-tauri/src/commands. */
export interface AppInfo {
  name: string;
  version: string;
  platform: string;
  dataDir: string;
  logDir: string;
  /** null when the database could not be opened. */
  schemaVersion: number | null;
}

export interface LibraryStats {
  trackCount: number;
  totalDurationMs: number;
}

export interface AppError {
  code: string;
  message: string;
}

export type Settings = Partial<Record<SettingKey, string>>;

export type SettingKey = "appearance.accent" | "layout.sidebarCollapsed" | "layout.queueVisible";
