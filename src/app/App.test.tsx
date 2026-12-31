import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it } from "vitest";
import { useAppStore } from "../stores/appStore";
import { useLayoutStore } from "../stores/layoutStore";
import { useSettingsStore } from "../stores/settingsStore";
import { fakeBackend } from "../test/fakeBackend";
import { TEXT_SAMPLES } from "../utils/textSamples";
import { App } from "./App";

const nav = () => screen.getByRole("navigation", { name: "Library" });
const menu = async (name: string, item: string) => {
  await userEvent.click(screen.getByRole("menuitem", { name }));
  await userEvent.click(screen.getByRole("menuitem", { name: item }));
};

describe("application shell", () => {
  beforeEach(() => {
    useAppStore.setState(useAppStore.getInitialState(), true);
    useLayoutStore.setState(useLayoutStore.getInitialState(), true);
    useSettingsStore.setState(useSettingsStore.getInitialState(), true);
  });

  it("shows data from the backend in the status bar", async () => {
    fakeBackend({ library_stats: () => ({ trackCount: 0, totalDurationMs: 0 }) });
    render(<App />);
    const status = screen.getByRole("contentinfo");
    expect(await within(status).findByText(/database ready/i)).toBeInTheDocument();
    expect(within(status).getByText("0 tracks")).toBeInTheDocument();
  });

  it("marks the platform so the font stack can adapt", async () => {
    fakeBackend();
    render(<App />);
    await within(screen.getByRole("contentinfo")).findByText(/database ready/i);
    expect(document.documentElement.dataset["platform"]).toBe("linux");
  });

  it("offers the eight library sections", () => {
    fakeBackend();
    render(<App />);
    expect(within(nav()).getAllByRole("button").map((b) => b.textContent)).toEqual([
      "Home", "All Music", "Songs", "Albums", "Artists", "Genres", "Folders", "Playlists",
    ]);
  });

  it("switches views and shows an honest empty table", async () => {
    fakeBackend();
    render(<App />);
    await userEvent.click(within(nav()).getByRole("button", { name: "Songs" }));
    expect(screen.getByRole("heading", { name: "Songs" })).toBeInTheDocument();
    const table = screen.getByRole("table");
    expect(within(table).getAllByRole("columnheader").map((h) => h.textContent)).toEqual([
      "#", "File name", "Title", "Artist", "Album", "Duration", "Format", "Bitrate",
    ]);
    expect(within(table).getByText("No tracks indexed.")).toBeInTheDocument();
  });

  it("disables playback controls until there is an audio engine", () => {
    fakeBackend();
    render(<App />);
    for (const name of ["Previous", "Play", "Stop", "Next", "Shuffle", "Repeat"]) {
      expect(screen.getByRole("button", { name })).toBeDisabled();
    }
  });

  it("toggles the queue panel and remembers it", async () => {
    const backend = fakeBackend();
    render(<App />);
    expect(screen.getByRole("complementary", { name: "Queue" })).toBeInTheDocument();
    await userEvent.click(screen.getByRole("button", { name: "Queue" }));
    expect(screen.queryByRole("complementary", { name: "Queue" })).not.toBeInTheDocument();
    expect(backend.calls).toContainEqual({ cmd: "set_setting", args: { key: "layout.queueVisible", value: "false" } });
  });

  it("collapses the sidebar from the View menu, keeping accessible names", async () => {
    const backend = fakeBackend();
    render(<App />);
    await menu("View", "Toggle sidebar");
    expect(within(nav()).getByRole("button", { name: "Albums" })).toHaveTextContent("");
    expect(backend.calls).toContainEqual({ cmd: "set_setting", args: { key: "layout.sidebarCollapsed", value: "true" } });
  });

  it("restores the persisted layout", async () => {
    fakeBackend({ get_settings: () => ({ "layout.queueVisible": "false" }) });
    render(<App />);
    await within(screen.getByRole("contentinfo")).findByText(/database ready/i);
    expect(screen.queryByRole("complementary", { name: "Queue" })).not.toBeInTheDocument();
  });

  it("shows an actionable error when the database cannot start", async () => {
    fakeBackend({
      get_settings: () => {
        // eslint-disable-next-line @typescript-eslint/only-throw-error
        throw { code: "database", message: "The library database could not be opened." };
      },
    });
    render(<App />);
    expect(await screen.findByRole("alert")).toHaveTextContent("The library database could not be opened.");
  });

  it("changes the accent from Settings without reloading", async () => {
    fakeBackend();
    render(<App />);
    await menu("Tools", "Settings");
    await userEvent.click(screen.getByRole("button", { name: "Emerald" }));
    expect(document.documentElement.style.getPropertyValue("--accent-color")).toBe("#10b981");
    expect(screen.getByRole("textbox", { name: "Hex colour" })).toHaveValue("#10b981");
  });

  describe("Japanese text check", () => {
    it("renders every sample exactly and reports the backend round trip", async () => {
      fakeBackend();
      render(<App />);
      await menu("Help", "Japanese text check");
      for (const sample of TEXT_SAMPLES) {
        const cell = screen.getByTestId(`sample-${sample.label}`);
        expect(cell.textContent).toBe(sample.text);
        expect(cell).toHaveAttribute("lang", "ja");
      }
      expect(await screen.findByText(`${TEXT_SAMPLES.length} of ${TEXT_SAMPLES.length} unchanged`)).toBeInTheDocument();
    });

    it("flags text that comes back altered", async () => {
      fakeBackend({
        unicode_roundtrip: (args) => (args["samples"] as string[]).map((s) => s.normalize("NFKC")),
      });
      render(<App />);
      await menu("Help", "Japanese text check");
      expect(await screen.findAllByText("Changed")).not.toHaveLength(0);
    });
  });
});
