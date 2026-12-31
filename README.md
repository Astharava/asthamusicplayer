# AsthaMusicPlayer

A local-first desktop music player for your own music collection. No accounts,
no cloud, no network.

**Status: early foundation. It cannot play or scan music yet.**

Working now: the desktop window and layout, collapsible sidebar and queue panel,
accent colour settings saved in SQLite, bundled Japanese font, and a Japanese
text check (Help menu).

## Platforms

| Platform | State |
|---|---|
| Linux x86_64 | Built and launched on Ubuntu 24.04 under a virtual display |
| Windows 10/11 x86_64 | Never built or run |

## Build

Needs Node 22.22.2+ (or 24.15+), Rust 1.94+, and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). On Ubuntu:

```bash
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev \
  libayatana-appindicator3-dev libasound2-dev libssl-dev libxdo-dev build-essential patchelf rpm
npm ci
npm run tauri dev      # run
npm run tauri build    # package
```

`.github/workflows/ci.yml` builds Linux and Windows packages on GitHub Actions.
It has not been run yet.

## Data

| | Linux | Windows |
|---|---|---|
| Database | `~/.local/share/com.astha.asthamusicplayer/` | `%APPDATA%\com.astha.asthamusicplayer\` |
| Logs | `~/.local/share/com.astha.asthamusicplayer/logs/` | `%LOCALAPPDATA%\com.astha.asthamusicplayer\logs\` |

## Licence

MIT. Third-party material is listed in `THIRD_PARTY_NOTICES.md`.
