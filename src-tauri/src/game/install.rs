//! Rocket League install detection (manual override → Epic → Heroic → Steam
//! → Lutris probe).
//!
//! Detection is memoised: `game_status` is polled by the front-end, and the
//! Epic/Lutris probes walk directory trees. The manual override always
//! bypasses the cache. A stale negative result (game installed while the
//! app runs) clears on restart, or immediately when the user picks a folder.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use serde::Serialize;
use tauri::AppHandle;
use walkdir::WalkDir;

use crate::base::config;
use crate::base::error::{AppError, AppResult};

/// Epic's internal app name for Rocket League.
const EPIC_APP_NAME: &str = "Sugar";
const STEAM_APP_ID: &str = "252950";
pub const EXE_NO_EAC: &str = "RocketLeague.exe";
pub const EXE_EAC: &str = "RocketLeague_EAC.exe";

/// Files a genuine `CookedPCConsole` must contain (manual-pick validation).
const REQUIRED_COOKED_FILES: [&str; 3] = ["TAGame.upk", "Engine.upk", "Startup.upk"];

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum InstallSource {
    Manual,
    Epic,
    Heroic,
    Steam,
    Lutris,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RlInstall {
    pub root: PathBuf,
    pub cooked_dir: PathBuf,
    /// `CookedPCConsole/mods/` — native override layer (may not exist yet).
    pub mods_dir: PathBuf,
    pub config_dir: PathBuf,
    pub exe_no_eac: PathBuf,
    pub exe_eac: PathBuf,
    pub source: InstallSource,
}

impl RlInstall {
    fn from_root(root: PathBuf, source: InstallSource) -> Option<Self> {
        let root = dunce::canonicalize(&root).unwrap_or(root);
        let cooked_dir = root.join("TAGame").join("CookedPCConsole");
        if !cooked_dir.is_dir() {
            return None;
        }
        let bin = root.join("Binaries").join("Win64");
        Some(Self {
            mods_dir: cooked_dir.join("mods"),
            config_dir: root.join("TAGame").join("Config"),
            exe_no_eac: bin.join(EXE_NO_EAC),
            exe_eac: bin.join(EXE_EAC),
            cooked_dir,
            root,
            source,
        })
    }

    /// True when `path` is inside this install (used by the write layer to
    /// refuse writes anywhere else).
    pub fn contains(&self, path: &Path) -> bool {
        let p = dunce::simplified(path);
        p.starts_with(&self.root)
    }
}

/// Resolves the install from config override or auto-detection.
pub fn current_install(app: &AppHandle) -> AppResult<RlInstall> {
    let cfg = config::current(app);
    if let Some(root) = cfg.rl_install_override {
        return RlInstall::from_root(root, InstallSource::Manual)
            .ok_or(AppError::RocketLeagueNotFound);
    }
    detect().ok_or(AppError::RocketLeagueNotFound)
}

/// Validates a user-picked folder. Accepts the install root or any folder
/// below it (e.g. the user picked `TAGame/CookedPCConsole`).
///
/// Errors are explicit (never a crash): the folder does not exist, no
/// `TAGame/CookedPCConsole` at or above it, or the cooked folder is missing
/// one of the core packages every install ships.
pub fn validate_user_root(picked: &Path) -> AppResult<PathBuf> {
    if !picked.exists() {
        return Err(AppError::InvalidInput(format!(
            "folder does not exist: {}",
            picked.display()
        )));
    }
    for candidate in picked.ancestors() {
        let cooked = candidate.join("TAGame").join("CookedPCConsole");
        if cooked.is_dir() {
            let missing: Vec<&str> = REQUIRED_COOKED_FILES
                .iter()
                .filter(|f| !cooked.join(f).is_file())
                .copied()
                .collect();
            if missing.is_empty() {
                return Ok(candidate.to_path_buf());
            }
            return Err(AppError::InvalidInput(format!(
                "{} looks like a Rocket League install, but TAGame/CookedPCConsole is \
                 missing required file(s): {}",
                candidate.display(),
                missing.join(", ")
            )));
        }
    }
    Err(AppError::InvalidInput(format!(
        "{} is not a Rocket League install: no TAGame/CookedPCConsole folder \
         found at or above it",
        picked.display()
    )))
}

static DETECT_CACHE: OnceLock<Mutex<Option<Option<RlInstall>>>> = OnceLock::new();

/// Auto-detection (Epic → Heroic → Steam → Lutris), memoised for the
/// process lifetime (see module doc).
pub fn detect() -> Option<RlInstall> {
    let cell = DETECT_CACHE.get_or_init(|| Mutex::new(None));
    let mut cached = cell.lock().unwrap_or_else(|e| e.into_inner());
    if cached.is_none() {
        *cached = Some(detect_fresh());
    }
    cached.clone().flatten()
}

fn detect_fresh() -> Option<RlInstall> {
    detect_epic()
        .and_then(|r| RlInstall::from_root(r, InstallSource::Epic))
        .or_else(|| detect_heroic().and_then(|r| RlInstall::from_root(r, InstallSource::Heroic)))
        .or_else(|| detect_steam().and_then(|r| RlInstall::from_root(r, InstallSource::Steam)))
        .or_else(|| detect_lutris().and_then(|r| RlInstall::from_root(r, InstallSource::Lutris)))
}

/// Install roots under `base` (bounded walk): a `CookedPCConsole` directory
/// whose parent is `TAGame` marks `base/<...>/TAGame/CookedPCConsole`.
fn find_cooked_roots(base: &Path, max_depth: usize) -> Vec<PathBuf> {
    if !base.is_dir() {
        return Vec::new();
    }
    let mut roots = Vec::new();
    for entry in WalkDir::new(base)
        .max_depth(max_depth)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        if !entry.file_type().is_dir() || entry.file_name() != "CookedPCConsole" {
            continue;
        }
        let tagame = entry.path().parent();
        if tagame.is_some_and(|p| p.file_name().is_some_and(|n| n == "TAGame")) {
            if let Some(root) = tagame.and_then(|p| p.parent()) {
                roots.push(root.to_path_buf());
            }
        }
    }
    roots
}

fn home_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|b| b.home_dir().to_path_buf())
}

// ---------------------------------------------------------------- Epic

/// Epic writes one `*.item` JSON manifest per installed game.
fn epic_install_location(json: &serde_json::Value) -> Option<String> {
    if json.get("AppName").and_then(|v| v.as_str()) != Some(EPIC_APP_NAME) {
        return None;
    }
    json.get("InstallLocation")
        .and_then(|v| v.as_str())
        .map(str::to_string)
}

/// A manifest `InstallLocation` is a Unix path for native launchers, but a
/// Windows path (`C:\Games\…`) inside a Wine prefix. Resolve the latter
/// against the prefix's `drive_c` (the manifest lives under it).
fn resolve_epic_location(manifest: &Path, location: &str) -> PathBuf {
    let windows_style = location.contains('\\')
        || location
            .get(1..3)
            .is_some_and(|s| s == ":\\" || s == ":/");
    if !windows_style {
        return PathBuf::from(location);
    }
    let rel = location
        .trim_start_matches(|c: char| c.is_ascii_alphabetic() || c == ':')
        .trim_start_matches(['\\', '/']);
    let drive_c = manifest
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "drive_c"));
    match drive_c {
        Some(drive_c) => {
            let mut out = drive_c.to_path_buf();
            for part in rel.split(['\\', '/']).filter(|p| !p.is_empty()) {
                out.push(part);
            }
            out
        }
        None => PathBuf::from(location),
    }
}

#[cfg(windows)]
fn detect_epic() -> Option<PathBuf> {
    let program_data = std::env::var_os("ProgramData").map(PathBuf::from)?;
    let manifests = program_data
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests");
    if let Ok(entries) = std::fs::read_dir(&manifests) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("item") {
                continue;
            }
            let Ok(raw) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) else {
                continue;
            };
            if let Some(loc) = epic_install_location(&json) {
                return Some(PathBuf::from(loc));
            }
        }
    }
    // Default location as a last resort.
    let pf = std::env::var_os("ProgramFiles").map(PathBuf::from)?;
    let guess = pf.join("Epic Games").join("rocketleague");
    guess.is_dir().then_some(guess)
}

/// Linux: the official launcher's data dir, plus Wine prefixes (Heroic /
/// Lutris) that carry a Windows Epic install. Bounded walks, memoised.
#[cfg(not(windows))]
fn detect_epic() -> Option<PathBuf> {
    let mut bases: Vec<PathBuf> = Vec::new();
    if let Some(base) = directories::BaseDirs::new() {
        bases.push(base.data_dir().join("Epic"));
        bases.push(base.config_dir().join("Epic"));
    }
    if let Some(home) = home_dir() {
        bases.push(home.join("Games/Heroic/Prefixes"));
        bases.push(home.join(".local/share/lutris"));
    }
    for base in &bases {
        if !base.is_dir() {
            continue;
        }
        for entry in WalkDir::new(base)
            .max_depth(8)
            .follow_links(false)
            .into_iter()
            .flatten()
        {
            if !entry.file_type().is_file() || entry.path().extension().and_then(|e| e.to_str()) != Some("item") {
                continue;
            }
            let Ok(raw) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) else {
                continue;
            };
            if let Some(loc) = epic_install_location(&json) {
                return Some(resolve_epic_location(entry.path(), &loc));
            }
        }
    }
    None
}

// ---------------------------------------------------------------- Heroic

fn heroic_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|b| b.config_dir().join("heroic"))
}

/// `legendaryConfig/legendary/installed.json` (and the older root-level
/// `installed.json`): app name → install record. Rocket League is app
/// `Sugar`; match on title too so a rename does not hide it. For each hit,
/// the stored path and the two layouts Heroic/Epic actually use
/// (`<path>` and `<path>/rocketleague`) are candidates, in order.
fn parse_heroic_installed(json: &serde_json::Value) -> Vec<PathBuf> {
    let Some(obj) = json.as_object() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (app_name, record) in obj {
        let title = record.get("title").and_then(|v| v.as_str()).unwrap_or("");
        if app_name != EPIC_APP_NAME && !title.starts_with("Rocket League") {
            continue;
        }
        let Some(path) = record.get("install_path").and_then(|v| v.as_str()) else {
            continue;
        };
        let base = PathBuf::from(path);
        out.push(base.clone());
        out.push(base.join("rocketleague"));
        out.push(base.join("RocketLeague"));
    }
    out
}

/// `GamesConfig/Sugar.json` → `targetExe` (`…/Binaries/Win64/RocketLeague.exe`):
/// three levels up is the install root.
fn parse_heroic_target_exe(json: &serde_json::Value) -> Option<PathBuf> {
    let exe = json
        .get(EPIC_APP_NAME)
        .and_then(|g| g.get("targetExe"))
        .and_then(|v| v.as_str())?;
    let exe = PathBuf::from(exe);
    let bin = exe.parent()?.parent()?;
    bin.parent().map(Path::to_path_buf)
}

/// Heroic `config.json`: `defaultSettings.defaultInstallPath` — where games
/// landed even when `installed.json` was left pointing at an old drive.
fn parse_heroic_default_install_path(json: &serde_json::Value) -> Option<PathBuf> {
    json.get("defaultSettings")
        .and_then(|d| d.get("defaultInstallPath"))
        .and_then(|v| v.as_str())
        .map(PathBuf::from)
}

fn heroic_candidates() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut push = |p: PathBuf| {
        if !out.contains(&p) {
            out.push(p);
        }
    };
    if let Some(dir) = heroic_dir() {
        for rel in [
            "legendaryConfig/legendary/installed.json",
            "installed.json",
        ] {
            if let Ok(raw) = std::fs::read_to_string(dir.join(rel)) {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
                    for candidate in parse_heroic_installed(&json) {
                        push(candidate);
                    }
                }
            }
        }
        if let Ok(raw) = std::fs::read_to_string(dir.join("GamesConfig").join("Sugar.json")) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(root) = parse_heroic_target_exe(&json) {
                    push(root.join("rocketleague"));
                    push(root);
                }
            }
        }
        // Stale metadata fallback: scan the configured install location for
        // an actual CookedPCConsole (depth covers <game>/rocketleague/TAGame).
        if let Ok(raw) = std::fs::read_to_string(dir.join("config.json")) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(base) = parse_heroic_default_install_path(&json) {
                    for root in find_cooked_roots(&base, 4) {
                        push(root);
                    }
                }
            }
        }
    }
    if let Some(home) = home_dir() {
        let guess = home.join("Games/Heroic/rocketleague");
        push(guess.join("rocketleague"));
        push(guess);
    }
    out
}

/// First Heroic candidate that is a real install. Stale `install_path`
/// values (drive moved, Heroic not updated) simply fail `from_root` and
/// the scan fallback wins.
fn detect_heroic() -> Option<PathBuf> {
    heroic_candidates()
        .into_iter()
        .find(|c| RlInstall::from_root(c.clone(), InstallSource::Heroic).is_some())
}

// ---------------------------------------------------------------- Steam

#[cfg(windows)]
fn steam_root() -> Option<PathBuf> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey("Software\\Valve\\Steam")
        .ok()?;
    let path: String = key.get_value("SteamPath").ok()?;
    Some(PathBuf::from(path))
}

#[cfg(not(windows))]
fn steam_root_candidates() -> Vec<PathBuf> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    vec![
        home.join(".local/share/Steam"),
        home.join(".steam/steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/data/Steam"),
    ]
}

#[cfg(not(windows))]
fn steam_root() -> Option<PathBuf> {
    steam_root_candidates()
        .into_iter()
        .find(|p| p.join("steamapps").join("libraryfolders.vdf").is_file())
}

fn detect_steam() -> Option<PathBuf> {
    let steam = steam_root()?;
    let vdf = std::fs::read_to_string(steam.join("steamapps").join("libraryfolders.vdf")).ok()?;
    let parsed = keyvalues_parser::parse(&vdf)
        .map(keyvalues_parser::Vdf::from)
        .ok()?;
    let folders = parsed.value.get_obj()?;
    for libs in folders.values() {
        for lib in libs {
            let Some(obj) = lib.get_obj() else { continue };
            let Some(path) = obj
                .get("path")
                .and_then(|v| v.first())
                .and_then(|v| v.get_str())
            else {
                continue;
            };
            let has_rl = obj
                .get("apps")
                .and_then(|v| v.first())
                .and_then(|v| v.get_obj())
                .is_some_and(|apps| apps.contains_key(STEAM_APP_ID));
            if has_rl {
                let root = PathBuf::from(path)
                    .join("steamapps")
                    .join("common")
                    .join("rocketleague");
                if root.is_dir() {
                    return Some(root);
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------------- Lutris (probe)

/// Cheap probe: a `CookedPCConsole` under Lutris' own dirs or the default
/// `~/Games` install area. Lutris keeps no single registry we can parse
/// without a SQLite dependency, so this is best-effort by design.
fn detect_lutris() -> Option<PathBuf> {
    let mut bases: Vec<(PathBuf, usize)> = Vec::new();
    if let Some(base) = directories::BaseDirs::new() {
        bases.push((base.data_dir().join("lutris"), 6));
        bases.push((base.config_dir().join("lutris"), 6));
    }
    if let Some(home) = home_dir() {
        bases.push((home.join("Games"), 4));
    }
    for (base, depth) in &bases {
        if let Some(root) = find_cooked_roots(base, *depth).into_iter().next() {
            return Some(root);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_install(root: &Path, files: &[&str]) {
        let cooked = root.join("TAGame").join("CookedPCConsole");
        std::fs::create_dir_all(&cooked).unwrap();
        for f in files {
            std::fs::write(cooked.join(f), b"x").unwrap();
        }
    }

    #[test]
    fn validate_missing_folder_and_not_an_install() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nope");
        let err = validate_user_root(&missing).unwrap_err();
        assert!(err.to_string().contains("does not exist"), "{err}");

        let err = validate_user_root(dir.path()).unwrap_err();
        assert!(err.to_string().contains("CookedPCConsole"), "{err}");
    }

    #[test]
    fn validate_names_the_missing_core_files() {
        let dir = tempfile::tempdir().unwrap();
        make_install(dir.path(), &["TAGame.upk"]);
        let err = validate_user_root(dir.path()).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("Engine.upk") && msg.contains("Startup.upk"), "{msg}");
        assert!(!msg.contains("TAGame.upk is"), "{msg}");
    }

    #[test]
    fn validate_accepts_root_and_picked_cooked_folder() {
        let dir = tempfile::tempdir().unwrap();
        make_install(dir.path(), &REQUIRED_COOKED_FILES);
        assert_eq!(validate_user_root(dir.path()).unwrap(), dir.path());
        let cooked = dir.path().join("TAGame").join("CookedPCConsole");
        // Ancestors are not canonicalised by tempdir on every platform;
        // compare against the same uncanonicalised root we passed in.
        assert_eq!(validate_user_root(&cooked).unwrap(), dir.path());
    }

    #[test]
    fn epic_manifest_requires_sugar_and_location() {
        let sugar: serde_json::Value =
            serde_json::json!({"AppName": "Sugar", "InstallLocation": "/games/rocketleague"});
        assert_eq!(
            epic_install_location(&sugar).as_deref(),
            Some("/games/rocketleague")
        );
        let other: serde_json::Value =
            serde_json::json!({"AppName": "Brill", "InstallLocation": "/games/dbd"});
        assert_eq!(epic_install_location(&other), None);
    }

    #[test]
    fn epic_windows_location_resolves_against_drive_c() {
        let manifest = Path::new("/home/u/Games/Heroic/Prefixes/RL/drive_c/ProgramData/Epic/EpicGamesLauncher/Data/Manifests/x.item");
        let resolved = resolve_epic_location(
            manifest,
            r"C:\Program Files\Epic Games\rocketleague",
        );
        assert_eq!(
            resolved,
            Path::new("/home/u/Games/Heroic/Prefixes/RL/drive_c/Program Files/Epic Games/rocketleague")
        );
        assert_eq!(
            resolve_epic_location(manifest, "/mnt/Games/rocketleague"),
            Path::new("/mnt/Games/rocketleague")
        );
    }

    #[test]
    fn heroic_installed_matches_sugar_only() {
        let json: serde_json::Value = serde_json::json!({
            "Sugar": {
                "app_name": "Sugar",
                "title": "Rocket League®",
                "install_path": "/mnt/BtrfsGames/Games/Heroic/rocketleague"
            },
            "Brill": {
                "app_name": "Brill",
                "title": "Dead by Daylight",
                "install_path": "/mnt/Games/DeadByDaylight"
            }
        });
        let candidates = parse_heroic_installed(&json);
        assert_eq!(
            candidates,
            vec![
                PathBuf::from("/mnt/BtrfsGames/Games/Heroic/rocketleague"),
                PathBuf::from("/mnt/BtrfsGames/Games/Heroic/rocketleague/rocketleague"),
                PathBuf::from("/mnt/BtrfsGames/Games/Heroic/rocketleague/RocketLeague"),
            ]
        );
    }

    #[test]
    fn heroic_target_exe_and_default_install_path() {
        let game: serde_json::Value = serde_json::json!({
            "Sugar": {"targetExe": "/home/u/Games/Heroic/rocketleague/Binaries/Win64/RocketLeague.exe"}
        });
        assert_eq!(
            parse_heroic_target_exe(&game),
            Some(PathBuf::from("/home/u/Games/Heroic/rocketleague"))
        );
        let config: serde_json::Value = serde_json::json!({
            "defaultSettings": {"defaultInstallPath": "/mnt/BtrfsGames/Games/Heroic/"}
        });
        assert_eq!(
            parse_heroic_default_install_path(&config),
            Some(PathBuf::from("/mnt/BtrfsGames/Games/Heroic/"))
        );
    }

    #[test]
    fn find_cooked_roots_locates_nested_install() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("rocketleague/rocketleague");
        make_install(&root, &REQUIRED_COOKED_FILES);
        // A decoy CookedPCConsole not under TAGame must be ignored.
        std::fs::create_dir_all(dir.path().join("other/CookedPCConsole")).unwrap();
        assert_eq!(find_cooked_roots(dir.path(), 4), vec![root]);
    }
}
