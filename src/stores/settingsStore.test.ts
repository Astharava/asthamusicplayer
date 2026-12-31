import { beforeEach, describe, expect, it } from "vitest";
import { fakeBackend } from "../test/fakeBackend";
import { DEFAULT_ACCENT } from "../utils/color";
import { useSettingsStore } from "./settingsStore";

const cssVar = (name: string) => document.documentElement.style.getPropertyValue(name);

describe("settings store", () => {
  beforeEach(() => {
    useSettingsStore.setState(useSettingsStore.getInitialState(), true);
  });

  it("applies the persisted accent on load", async () => {
    fakeBackend({ get_settings: () => ({ "appearance.accent": "#06b6d4" }) });
    await useSettingsStore.getState().load();
    expect(useSettingsStore.getState().accent).toBe("#06b6d4");
    expect(cssVar("--accent-color")).toBe("#06b6d4");
  });

  it("falls back to the default when the stored value is invalid, and says so", async () => {
    fakeBackend({ get_settings: () => ({ "appearance.accent": "banana" }) });
    await useSettingsStore.getState().load();
    expect(cssVar("--accent-color")).toBe(DEFAULT_ACCENT);
    expect(useSettingsStore.getState().error).toMatch(/accent/i);
  });

  it("applies a new accent immediately and persists it", async () => {
    const backend = fakeBackend();
    await useSettingsStore.getState().setAccent("#F59E0B");
    expect(cssVar("--accent-color")).toBe("#f59e0b");
    expect(backend.calls).toContainEqual({ cmd: "set_setting", args: { key: "appearance.accent", value: "#f59e0b" } });
  });

  it("rejects invalid input without changing or saving anything", async () => {
    const backend = fakeBackend();
    await useSettingsStore.getState().setAccent("#zzz");
    expect(useSettingsStore.getState().accent).toBe(DEFAULT_ACCENT);
    expect(backend.calls).toEqual([]);
  });

  it("reports a failed save", async () => {
    fakeBackend({
      set_setting: () => {
        // Tauri rejects with the serialised AppError object, not an Error.
        // eslint-disable-next-line @typescript-eslint/only-throw-error
        throw { code: "database", message: "The settings database could not be written." };
      },
    });
    await useSettingsStore.getState().setAccent("#ef4444");
    expect(useSettingsStore.getState().error).toBe("The settings database could not be written.");
  });
});
