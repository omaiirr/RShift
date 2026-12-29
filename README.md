<div align="center">

<img src="docs/media/logo-256.png" alt="RShift logo" width="128" height="128" />

# RShift

**Rocket League item swaps on Linux — without injection, without network interception.**

[![License: GPL v3](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)
![Linux](https://img.shields.io/badge/platform-Linux%20(Epic%20via%20Heroic%2FSteam)-0a0f1f)
![Built with Tauri](https://img.shields.io/badge/built%20with-Tauri%202-24c8db)

</div>

RShift is a free, open-source desktop app for **Rocket League on Linux**
(Epic Games via the official launcher, Heroic, or Steam). It brings back
what players used AlphaConsole and BakkesMod plugins for — cosmetic swaps,
custom decals, custom balls, community maps — by working **only on your
local game files**: no DLL injection, no network interception, no
certificates. Every change is backed up and can be undone in one click.

RShift is a Linux fork of [ALXS-RL-Mod](https://github.com/ALXS-GitHub/ALXS-RL-Mod)
(GPL-3.0-or-later; see [`NOTICE.md`](NOTICE.md)). The UPK engine, writer
layer and most features are upstream's; the fork adds Linux install
detection (Epic/Heroic/Steam/Lutris), XDG paths, an export-only swap mode,
and an English-only UI.

**Only you see your changes**: other players see your real items.

## Install

1. Download the latest `.deb`/AppImage from
   [Releases](https://github.com/omaiirr/RShift/releases) and install it
   (the `.deb` needs `libwebkit2gtk-4.1`, `libgtk-3`, `libsoup3` — on Arch
   they ship with the usual Tauri prerequisites).
2. Start the app: it finds your Rocket League install automatically
   (Epic/Heroic/Steam; or pick the folder in Settings).
3. Click *Download keys* to enable item swaps, decals and the ball. Maps,
   palettes and the tracker work without them.

There is no auto-updater: download new releases manually from GitHub.

### About `keys.txt`

Rocket League encrypts part of its packages. Reading and swapping items
needs the AES keys of those packages, one base64 key per line, in a
`keys.txt` file. **The app does not ship these keys.** In one click it
downloads the list maintained by the modding community
[Toga-Files](https://github.com/ShinyEmii/Toga-Files) (package keys) and
[RL-UPKSuite](https://github.com/Martinii89/RL-UPKSuite) (it also holds
the key of the item list the catalog is read from), checks every line and
merges it with the keys you already have (none is ever removed). You can
also import your own `keys.txt`. After a game update, the *Items* page
suggests updating the keys when new items can't be read.

## FAQ

**Can I get banned?** RShift never injects code into the game and never
touches its network traffic; it only edits local files, and only you see
the result. Still, modifying game files goes against the game's terms of
use: use it at your own risk.

**Does it work with Steam or on console?** Linux (Epic via Heroic/Steam
under Wine/Proton) only. Native Steam installs are detected too when
present.

**The game updated and my mods are gone.** The app notices the update and
rebuilds swaps, palette, decals and ball automatically (you can turn
that off in Settings).

**How do I remove everything?** *Settings → Restore the stock game*.
A `.deb` uninstall does **not** restore by itself — run *Restore stock*
in the app first, or use launcher *Verify*.

**Where are my files?** `~/.local/share/rshift` (backups, libraries,
logs), config in `~/.config/rshift/config.json`. Nothing is sent
anywhere; network calls only happen when you download a map, a pack or
the keys.

## Build from source

Requirements: [Node](https://nodejs.org) 20+, Rust stable, and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for
Linux (`webkit2gtk-4.1`, `gtk3`, `libsoup3`, `openssl`).

```bash
npm install
npm run app        # dev (Vite + Tauri)
npm run prod       # Linux bundle (.deb/AppImage)
cargo test --manifest-path src-tauri/Cargo.toml --lib
```

The standalone binary must be built through the Tauri CLI
(`npx tauri build --no-bundle`): a plain `cargo build --release` produces
a dev-mode binary that expects the Vite dev server. The `custom-protocol`
feature is enabled in `Cargo.toml`, which embeds the frontend either way.

## Credits & license

Forked from [ALXS-RL-Mod](https://github.com/ALXS-GitHub/ALXS-RL-Mod) by
ALXS and contributors — GPL-3.0-or-later. RShift is distributed under the
same license; see [`LICENSE`](LICENSE) and [`NOTICE.md`](NOTICE.md).
No AES keys, Shift assets or third-party branding are included.

RShift is a fan-made tool. It is not affiliated with, endorsed, sponsored
or approved by Psyonix, Epic Games, or ALXS.
