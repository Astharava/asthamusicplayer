# AsthaMusicPlayer

A local-first desktop music player for your own music collection. No accounts,
no cloud, no network.

## Get the Windows installer

1. Push this project to your GitHub repository.
2. On GitHub, open **Actions**, then **Windows installer**, then the newest run.
3. When it shows a green tick, download **AsthaMusicPlayer-Windows-installer**
   under *Artifacts* and unzip it.
4. Run the file ending in `-setup.exe` (or the `.msi`). The installer is not
   code-signed, so Windows SmartScreen may warn: choose *More info*, then
   *Run anyway*.

## What it does

- Music folders with automatic watching, tags and cover art
- MP3, FLAC, WAV, OGG Vorbis, AAC and M4A
- Play, pause, seek, volume, shuffle, repeat and a queue
- Song table, albums, artists, genres, folders and search
- Playlists with M3U import and export
- 10-band equalizer with presets
- Japanese titles and file names, with kana and width-insensitive search

## Platforms

| Platform | State |
|---|---|
| Linux x86_64 | Built, installed and played music on Ubuntu 24.04, using a virtual display and virtual sound card |
| Windows 10/11 x86_64 | Built by GitHub Actions. Not yet run or tested by anyone |

Not yet built: visualizer, and the full set of settings.

## Build it yourself

Needs Node 22.22.2+ (or 24.15+), Rust 1.94+, and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). On Ubuntu:

```bash
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev \
  libayatana-appindicator3-dev libasound2-dev libssl-dev libxdo-dev build-essential patchelf rpm
npm ci
npm run tauri dev      # run
npm run tauri build    # package
```

## Data

| | Linux | Windows |
|---|---|---|
| Database | `~/.local/share/com.astha.asthamusicplayer/` | `%APPDATA%\com.astha.asthamusicplayer\` |
| Logs | `~/.local/share/com.astha.asthamusicplayer/logs/` | `%LOCALAPPDATA%\com.astha.asthamusicplayer\logs\` |

Your music files are only read, never changed or deleted.

## Licence

MIT. Third-party material is listed in `THIRD_PARTY_NOTICES.md`.
