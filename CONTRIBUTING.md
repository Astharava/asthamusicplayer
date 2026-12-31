# Contributing

1. Read `CLAUDE.md` (rules and commands) and `ARCHITECTURE.md`.
2. Branch from `main`: `feature/…` or `fix/…`.
3. Write a failing test, then the change.
4. Run lint, typecheck, `npm test`, `cargo fmt --check`, clippy and `cargo test`.
5. Commit one focused change with an imperative subject line.
6. Update `CHANGELOG.md` and the docs that the change affects.

Never commit build output, local databases, secrets or music files. Test audio
must be generated or clearly redistributable.
