# RShift — project instructions (Linux fork of ALXS-RL-Mod)

Desktop app (Tauri 2 + React 19 + npm; upstream used Bun) to customise Rocket League on Linux: item swaps,
colour palette, custom decals, presets, map library, match tracker.
**Read `docs/ARCHITECTURE.md` before changing anything** — it is the contract
between modules (IPC command names, write layer, conventions).

## Non-negotiables

- **File-based only.** No DLL injection, no traffic interception, no
  certificates, no hosts file, no system proxy. Features that would need them
  (fake ranks, titles, name spoof…) are out of scope by design.
- **Local first.** The catalog comes from the user's install only (nothing
  bundled, see `catalog::game_db`). Network calls only on explicit user action, only through
  `base::security` (allowlist: map sources, marketplace, key list).
- **No MMR in public builds.** Everything MMR (tracker.gg) lives in
  `src-tauri/src/personal/` + `src/personal/`, compiled only with
  `--features personal` / `ALXS_EDITION=personal` for the maintainer's own
  build. Never import it outside the gates, never ship or upload that build.
  See `docs/PERSONAL_EDITION.md`.
- **Reversible.** Game files are written only through `game::writer`
  (manifest + content-addressed backups + hash checks). Prefer the
  `CookedPCConsole/mods/` override over replacing stock files.
- **Survives game updates.** Anything applied records the build
  fingerprint; `integrity` rebuilds from current stock files after an update.
- **Code quality.** Typed errors (`AppResult`), zod at the IPC boundary, no
  `any`, no hard-coded paths, tests for pure logic, i18n EN (default) + FR
  with identical keys.

## Layout

- `src-tauri/src/{base,game}` — foundation (errors, paths, config, security,
  install detection, process watcher, write layer).
- `src-tauri/src/{upk,palette,decals}` — cooked package engine and the
  features built on it.
- `src-tauri/src/{catalog,swap,presets,integrity}` — items side.
- `src-tauri/src/{maps,stats,extras,multi}` — maps, tracker, launch, misc,
  modded multiplayer (Rocket Plugin over Tailscale, `docs/MULTIPLAYER.md`).
- `src/` — React front-end; one folder per feature in `src/features/`.
- `docs_rl/` — reverse-engineering notes on game formats (keep, extend).
- `site/` — GitHub Pages website (`python site/build.py`), `docs/RELEASING.md` — how to ship.

## Commands

- `npm install` then `npm run app` (Tauri dev) · `npm run prod` (Linux .deb/AppImage bundle)
- `npm run typecheck` · `npm run lint` · `cd src-tauri && cargo test`
- English-only build (no French locales). Releases: push a `vX.Y.Z` tag; `.github/workflows/release.yml` builds a draft GitHub release (`.deb` + AppImage).
- Linux fork notes: app data in `~/.local/share/rshift/`, config in `~/.config/rshift/` (`base::paths`); install detection (`game::install`) is manual → Epic (native + Wine-prefix `*.item`, Windows paths resolved against `drive_c`) → Heroic (`legendaryConfig/legendary/installed.json`, `GamesConfig/Sugar.json`, then a bounded `CookedPCConsole` scan of `defaultInstallPath` — Heroic's recorded `install_path` can be stale after a drive move, so candidates are always validated) → Steam (VDF) → Lutris probe; detection is memoised per process. The standalone binary must be built with `npx tauri build --no-bundle` (the CLI enables Tauri's `custom-protocol` feature, which embeds `dist/`; a plain `cargo build --release` silently produces a *dev* binary that expects Vite on `127.0.0.1:1420` and shows “Could not connect to 127.0.0.1”). The feature is also set in `Cargo.toml`, so plain release builds embed too. no auto-updater at all (plugin unlinked; Settings says so); `/multi` and `/replays` hidden from nav for MVP (routes kept). See `NOTICE.md`.

## Game-format knowledge

- Cooked `.upk`: header tables AES-256-ECB encrypted (keys in
  `src-tauri/resources/keys/keys.txt`, gitignored), body = RL chunked zlib.
  Since 2026-08, new items are "fully encrypted" (AES-CTR header + chunks,
  per-package nonces): see `docs_rl/package_encryption.md`. The game picks
  the key by package name — re-encrypt with the target's key.
  See `docs_rl/palette.md`, `docs_rl/custom_decals*.md`.
- `TAGame.upk` holds the colour palettes (not AES-encrypted).
- Package renames must be length-preserving (null-pad) or re-point to a
  longer FName slot (see `upk::rename`).

## Style

- Git: conventional commits, commit identity from the global git config
  (never set a repo-local `user.email`).
- Keep `docs/ARCHITECTURE.md` in sync when adding a command or a module.
