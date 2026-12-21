# Notice — RShift (Linux fork)

RShift is a fork of **ALXS-RL-Mod** (<https://github.com/ALXS-GitHub/ALXS-RL-Mod>),
forked at upstream commit `5c6035b` (v0.4.2) for Linux (CachyOS) support.
The upstream project and its contributors retain copyright in the original
work. This fork is distributed under the same license:

- **GNU General Public License v3.0 or later** — see [`LICENSE`](LICENSE).
  (`"license": "GPL-3.0-or-later"` in `package.json` / `src-tauri/Cargo.toml`.)

## What the fork changes (Phase 1)

- App renamed to **RShift** (binary/bundle id/package names, visible strings,
  log and diagnostics file names). The preset share-code wire prefix `ALXS1:`
  is kept for now so codes stay interchangeable with upstream; renaming it
  (with dual-decode) is a later-phase task.
- User data moves to XDG: data under `~/.local/share/rshift/`, config under
  `~/.config/rshift/config.json` (see `src-tauri/src/base/paths.rs`).
- Windows-only packaging removed for Linux builds: NSIS bundle target and
  uninstaller hooks, and the Tauri updater (it pointed at upstream signed
  releases and must never replace a fork build). The updater plugin is now
  registered on Windows release builds only.
- Front-end tooling switched from Bun to npm (`npm run dev/build`).

## Not included

- No AES keys are bundled or redistributed (user-imported only, as upstream).
- No Shift assets, branding, keys, or Discord-gated features.
- `site/` (upstream GitHub Pages site) is upstream material kept for
  reference; it is not the RShift site.

Rocket League and related marks belong to their respective owners; RShift is
a fan-made tool, not affiliated with or endorsed by Psyonix or Epic Games.
