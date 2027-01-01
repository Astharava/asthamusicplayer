# AsthaMusicPlayer: working notes for Claude

Local-first desktop music player. Tauri 2 + React/TypeScript + Rust + SQLite.
Targets Windows 10/11 and Linux, x86_64. MIT. App id `com.astha.asthamusicplayer`.

Read `ARCHITECTURE.md` before changing structure.

## Commands

```bash
npm ci
npm run lint && npm run typecheck && npm test
npm run build                      # dist/ must exist before any cargo command
(cd src-tauri && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test)
npm run tauri dev                  # run the app
npm run tauri build                # packages for the current OS
```

## Non-negotiable rules

- No gradients, blur, glass or glow anywhere in the UI. Solid colours, thin borders.
- Accent colour comes only from the CSS variables derived in `src/utils/color.ts`.
- Text is UTF-8 and stored as read. Never romanise, translate, truncate in storage
  or convert lossily. Normalised search text goes in separate `*_search` columns.
- Never upper-case metadata or use `break-all`.
- No fake data, fake controls or visual-only features. Unavailable controls are
  disabled and say why.
- Never fetch anything at runtime. No telemetry.
- The audio callback does no decoding, I/O, locking or allocation.
- Do not claim a platform or format works until it has been run there.

`src/test/design-rules.test.ts` enforces the first, second and fourth rules.

## Conventions

- Write the failing test first.
- Frontend calls Rust only through `src/services/ipc.ts`.
- Commands stay thin; logic lives in repositories or services.
- A new command needs: the handler in `register` (`lib.rs`), its name in
  `build.rs`, and an `allow-*` grant in `capabilities/default.json`.
- Migrations are append-only once released. Never edit an applied one.
- Verify dependency APIs against the installed version's source.
- Report implemented, tested, not tested and planned separately.

## Status

Playback, library, queue, playlists and equalizer work on Linux. Windows has
not been run. Visualizer and remaining settings are not built.
