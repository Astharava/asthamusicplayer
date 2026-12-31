import { mockIPC } from "@tauri-apps/api/mocks";

export interface Call {
  cmd: string;
  args: Record<string, unknown>;
}

/** Stands in for the Rust side of Tauri IPC in jsdom. Records every call. */
export function fakeBackend(overrides: Record<string, (args: Record<string, unknown>) => unknown> = {}) {
  const calls: Call[] = [];
  const handlers: Record<string, (args: Record<string, unknown>) => unknown> = {
    app_info: () => ({
      name: "AsthaMusicPlayer",
      version: "0.1.0",
      platform: "linux",
      dataDir: "/tmp/data",
      logDir: "/tmp/logs",
      schemaVersion: 1,
    }),
    library_stats: () => ({ trackCount: 0, totalDurationMs: 0 }),
    get_settings: () => ({}),
    set_setting: () => null,
    unicode_roundtrip: (args) => args["samples"],
    exit_app: () => null,
    ...overrides,
  };
  mockIPC((cmd, payload) => {
    const args = (payload ?? {}) as Record<string, unknown>;
    calls.push({ cmd, args });
    const handler = handlers[cmd];
    if (!handler) throw new Error(`unexpected command ${cmd}`);
    return handler(args);
  });
  return { calls };
}
