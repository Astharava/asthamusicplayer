import { invoke } from "@tauri-apps/api/core";
import type { AppInfo, LibraryStats, SettingKey, Settings } from "../types/ipc";

/** The only place the frontend talks to Rust. */
export const ipc = {
  appInfo: () => invoke<AppInfo>("app_info"),
  libraryStats: () => invoke<LibraryStats>("library_stats"),
  getSettings: () => invoke<Settings>("get_settings"),
  setSetting: (key: SettingKey, value: string) => invoke<null>("set_setting", { key, value }),
  unicodeRoundtrip: (samples: string[]) => invoke<string[]>("unicode_roundtrip", { samples }),
  exitApp: () => invoke<null>("exit_app"),
};

/** A user-facing sentence for anything a command can reject with. */
export function errorMessage(error: unknown): string {
  if (typeof error === "object" && error !== null && "message" in error && typeof error.message === "string") {
    return error.message;
  }
  return typeof error === "string" ? error : "Something went wrong. See the diagnostic log for details.";
}
