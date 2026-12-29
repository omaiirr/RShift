# Notice — RShift

RShift is distributed under GPL-3.0-or-later. Copyright notices in
`LICENSE` and the source files remain unchanged. The Rocket League UPK
engine used by RShift was originally developed by ALXS; see Credits in
`README.md`.

- **GNU General Public License v3.0 or later** — see [`LICENSE`](LICENSE).
  (`"license": "GPL-3.0-or-later"` in `package.json` / `src-tauri/Cargo.toml`.)

## Linux build

- User data is under `~/.local/share/rshift/`; configuration is under
  `~/.config/rshift/config.json` (see `src-tauri/src/base/paths.rs`).
- Linux packaging uses `.deb` and AppImage bundles. There is no automatic
  updater.

## Not included

- No AES keys are bundled or redistributed; keys are user-imported or
   downloaded from community lists at the user's request.
- No Shift assets, branding, keys, or Discord-gated features.

Rocket League and related marks belong to their respective owners; RShift is
a fan-made tool, not affiliated with or endorsed by Psyonix or Epic Games.
