//! Config-file discovery for a game: install dir, Proton/Wine prefix user dirs, Unreal
//! `Saved/Config`, Unity prefs, native `~/.config` / `~/.local/share`, Steam userdata.

use super::backup;
use super::formats;
use super::locate::{self, Env};
use crate::models::{ConfigFile, ConfigFormat, Game};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

const MAX_SIZE: u64 = 2 * 1024 * 1024;
const MAX_CANDIDATES: usize = 600;
const MAX_VISITED: usize = 25_000;

/// Directory names never worth descending into.
const NOISE_DIRS: &[&str] = &[
    "cache", "caches", "shadercache", "shader cache", "grshadercache", "gpucache", "code cache", "webcache", "logs", "log",
    "crashes", "crashdumps", "crash reports", "crashpad", "dxvk", "microsoft", "temp", "tmp", "node_modules", "backup",
    "backups", "saves", "savegames", "replays", "screenshots", "easyanticheat", "battleye", "mono", "monobleedingedge",
    "_commonredist", "redist", "__pycache__", "mesa_shader_cache", "dawncache", "blob_storage", "local storage",
    "session storage", "indexeddb", "ubisoft game launcher", "vivox", "workshop", "mods", "plugins", "paks", "engine",
    "content", "managed", "il2cpp_data", "streamingassets", "localization", "locales",
];

/// Generic folder names that must never count as "the game's" folder by themselves.
const GENERIC_DIRS: &[&str] = &[
    "documents", "mygames", "games", "local", "locallow", "roaming", "appdata", "data", "config", "saved", "steam", "unity3d",
    "microsoft", "windows", "settings", "profiles", "binaries", "win64", "linux", "common", "user", "users", "default",
];

pub fn config_file_id(path: &Path) -> String {
    let mut h = Sha256::new();
    h.update(path.to_string_lossy().as_bytes());
    let d = h.finalize();
    d.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

fn norm(s: &str) -> String {
    let mut n: String = s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect();
    for p in ["the"] {
        if n.len() > p.len() + 3 && n.starts_with(p) {
            n = n[p.len()..].to_string();
        }
    }
    n
}

/// Names a game may appear under on disk (title + install folder).
pub fn game_names(game: &Game) -> Vec<String> {
    let mut v = vec![norm(&game.name)];
    if let Some(b) = Path::new(&game.install_dir).file_name().and_then(|n| n.to_str()) {
        v.push(norm(b));
    }
    v.retain(|s| s.len() >= 4);
    v.dedup();
    v
}

/// Does folder `dir_name` plausibly belong to the game?
pub fn name_matches(dir_name: &str, names: &[String]) -> bool {
    let d = norm(dir_name);
    if d.len() < 4 || GENERIC_DIRS.contains(&d.as_str()) {
        return false;
    }
    names.iter().any(|g| g == &d || (d.len() >= 5 && g.contains(&d)) || (g.len() >= 5 && d.contains(g.as_str())))
}

fn is_noise_dir(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    NOISE_DIRS.contains(&n.as_str()) || n.contains("crash") || n.starts_with("launcher") || n.contains("shadercache")
}

fn ext_ok(path: &Path) -> bool {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    match ext.as_str() {
        "ini" | "cfg" | "xml" | "json" | "conf" | "vdf" | "txt" => true,
        "" => path.file_name().and_then(|n| n.to_str()) == Some("prefs"),
        _ => false,
    }
}

fn name_skipped(file_name: &str) -> bool {
    let n = file_name.to_ascii_lowercase();
    n.ends_with(backup::BACKUP_SUFFIX)
        || n.starts_with('.')
        || n.contains("crash")
        || n.contains("dump")
        || n.contains("shadercache")
        || n.contains("shader_cache")
        || n.contains("steam_autocloud")
        || n.contains("appmanifest")
        || n.starts_with("log")
        || n.ends_with("log.txt")
        || n.ends_with(".log.txt")
        || n.contains("license")
        || n.contains("readme")
        || n.contains("changelog")
        || n.contains("gfxdeviceperfs")
}

/// Heuristic "is this a graphics/settings file" score, 0..100.
pub fn relevance(path: &Path, format: ConfigFormat, in_install_dir: bool) -> u32 {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_ascii_lowercase();
    let stem = name.rsplit_once('.').map(|(s, _)| s.to_string()).unwrap_or_else(|| name.clone());
    let full = path.to_string_lossy().to_ascii_lowercase();
    let mut s: i32 = match format {
        ConfigFormat::Ini | ConfigFormat::Cfg => 30,
        ConfigFormat::Xml | ConfigFormat::Json => 25,
        ConfigFormat::Vdf => 20,
        _ => 10,
    };
    if stem == "gameusersettings" {
        s += 65;
    } else if stem == "engine" && full.contains("saved/config") {
        s += 25;
    }
    let strong = ["settings", "config", "graphics", "video", "display", "options", "prefs", "preferences", "system", "usersettings", "render", "quality"];
    if strong.iter().any(|k| stem.contains(k)) {
        s += 40;
    }
    if ["input", "bind", "keybind", "controls", "controller", "gamepad"].iter().any(|k| stem.contains(k)) {
        s -= 15;
    }
    if ["save", "profile", "backup", "stats", "replay", "version", "manifest", "launcher", "lang", "cache", "history", "telemetry", "analytics", "player"]
        .iter()
        .any(|k| stem.contains(k))
    {
        s -= 20;
    }
    if full.contains("/saved/config/") {
        s += 15;
    }
    if ["/settings/", "/config/", "/configs/", "/cfg/"].iter().any(|k| full.contains(k)) {
        s += 8;
    }
    if in_install_dir {
        s -= 10;
    }
    s.clamp(0, 100) as u32
}

struct Candidate {
    path: PathBuf,
    format: ConfigFormat,
    relevance: u32,
}

struct Ctx<'a> {
    game: &'a Game,
    install: Option<PathBuf>,
    found: BTreeMap<PathBuf, Candidate>,
    visited: usize,
}

impl Ctx<'_> {
    /// Scan `root` up to `depth` levels for config-looking files scoring at least `min_score`.
    fn scan(&mut self, root: &Path, depth: usize, min_score: u32) {
        if !root.is_dir() {
            return;
        }
        let it = WalkDir::new(root)
            .max_depth(depth)
            .follow_links(true)
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !(e.file_type().is_dir() && is_noise_dir(&e.file_name().to_string_lossy())));
        for entry in it.flatten() {
            self.visited += 1;
            if self.visited > MAX_VISITED || self.found.len() >= MAX_CANDIDATES {
                return;
            }
            if !entry.file_type().is_file() {
                continue;
            }
            self.consider(entry.path(), min_score, true);
        }
    }

    /// Unreal: take every ini of every `<dir>/Saved/Config/<Platform>*` regardless of score.
    fn scan_unreal(&mut self, dir: &Path) {
        for cfg in locate::resolve(dir, "Saved/Config/*") {
            if !cfg.is_dir() {
                continue;
            }
            let pname = cfg.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if !(pname.starts_with("windows") || pname.starts_with("linux")) {
                continue;
            }
            if let Ok(rd) = fs::read_dir(&cfg) {
                for e in rd.flatten() {
                    if e.path().is_file() {
                        self.consider(&e.path(), 0, true);
                    }
                }
            }
        }
    }

    fn consider(&mut self, path: &Path, min_score: u32, filter_names: bool) {
        if !ext_ok(path) {
            return;
        }
        let fname = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        if filter_names && name_skipped(&fname) {
            return;
        }
        let Ok(meta) = fs::metadata(path) else { return };
        if meta.len() > MAX_SIZE || meta.len() == 0 {
            return;
        }
        let Ok(canon) = fs::canonicalize(path) else { return };
        if self.found.contains_key(&canon) {
            return;
        }
        let Ok(tf) = backup::read_text(&canon) else { return };
        let format = formats::detect(&canon, &tf.text);
        if format == ConfigFormat::Unknown {
            return;
        }
        // Must actually parse to something.
        match formats::parse(format, &tf.text) {
            Ok(e) if !e.is_empty() => {}
            _ => return,
        }
        let in_install = self.install.as_ref().is_some_and(|i| canon.starts_with(i));
        let score = relevance(&canon, format, in_install);
        if score < min_score {
            return;
        }
        self.found.insert(canon.clone(), Candidate { path: canon, format, relevance: score });
    }
}

fn display_path(path: &Path, game: &Game, env: &Env) -> String {
    if let Some(u) = locate::prefix_user_dir(game) {
        let u = fs::canonicalize(&u).unwrap_or(u);
        if let Ok(rel) = path.strip_prefix(&u) {
            return format!("~/{}", rel.to_string_lossy());
        }
    }
    let inst = PathBuf::from(&game.install_dir);
    let inst = fs::canonicalize(&inst).unwrap_or(inst);
    if let Ok(rel) = path.strip_prefix(&inst) {
        return format!("(game folder)/{}", rel.to_string_lossy());
    }
    let home = fs::canonicalize(&env.home).unwrap_or_else(|_| env.home.clone());
    if let Ok(rel) = path.strip_prefix(&home) {
        return format!("~/{}", rel.to_string_lossy());
    }
    path.to_string_lossy().to_string()
}

fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    v.sort();
    v
}

fn fname(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

/// Folder-name search below `root`: matching child, or matching grandchild of a publisher folder.
fn scan_named(ctx: &mut Ctx, root: &Path, names: &[String], depth: usize, min_score: u32, exclusive: bool) {
    for c in subdirs(root) {
        let cn = fname(&c);
        if is_noise_dir(&cn) {
            continue;
        }
        // Unreal: <anything>/Saved/Config is always this game's inside an exclusive prefix.
        let launcher = ["epic", "launcher", "unreal", "crash"].iter().any(|k| cn.to_ascii_lowercase().contains(k));
        if (exclusive || name_matches(&cn, names)) && !launcher {
            ctx.scan_unreal(&c);
        }
        if name_matches(&cn, names) {
            ctx.scan(&c, depth, min_score);
            continue;
        }
        for g in subdirs(&c) {
            let gn = fname(&g);
            if is_noise_dir(&gn) {
                continue;
            }
            if (exclusive || name_matches(&gn, names)) && !launcher {
                ctx.scan_unreal(&g);
            }
            if name_matches(&gn, names) || name_matches(&cn, names) {
                ctx.scan(&g, depth, min_score);
            } else if exclusive && !launcher {
                ctx.scan(&g, 3, 45);
            }
        }
        if exclusive && !launcher {
            ctx.scan(&c, 2, 45);
        }
    }
}

/// Discover all plausible config files for `game`. `known` are descriptor-referenced files
/// (always included, flagged `known`, relevance 100).
pub fn discover(game: &Game, env: &Env, known: &[PathBuf]) -> Vec<ConfigFile> {
    let names = game_names(game);
    let install = fs::canonicalize(&game.install_dir).ok();
    let mut ctx = Ctx { game, install: install.clone(), found: BTreeMap::new(), visited: 0 };

    // Known files first so they survive the candidate cap.
    let mut known_canon: Vec<PathBuf> = Vec::new();
    for k in known {
        if let Ok(c) = fs::canonicalize(k) {
            ctx.consider(&c, 0, false);
            known_canon.push(c);
        }
    }

    // 1. Install dir (depth <= 4), plus Unreal Saved/Config next to the content root.
    if let Some(inst) = &install {
        ctx.scan(inst, 4, 35);
        for d in subdirs(inst) {
            ctx.scan_unreal(&d);
        }
    }

    // 2. Wine/Proton prefix user dirs.
    if let Some(user) = locate::prefix_user_dir(game) {
        let exclusive = matches!(game.source, crate::models::GameSource::Steam);
        for rel in ["Documents", "My Documents", "AppData/Local", "AppData/LocalLow", "AppData/Roaming", "Saved Games"] {
            if let Some(root) = locate::resolve(&user, rel).into_iter().next() {
                scan_named(&mut ctx, &root, &names, 5, 0, exclusive);
            }
        }
    }

    // 3. Native locations.
    for root in [env.config_dir.clone(), env.data_dir.clone(), env.home.join("Documents")] {
        scan_named(&mut ctx, &root, &names, 4, 20, false);
    }
    // Unity: ~/.config/unity3d/<company>/<product>/prefs
    let unity = env.config_dir.join("unity3d");
    for company in subdirs(&unity) {
        for product in subdirs(&company) {
            if name_matches(&fname(&product), &names) || name_matches(&fname(&company), &names) {
                ctx.scan(&product, 3, 0);
            }
        }
    }
    // Unreal on Linux: ~/.config/Epic/<Project>/Saved/Config/Linux
    for p in subdirs(&env.config_dir.join("Epic")) {
        if name_matches(&fname(&p), &names) {
            ctx.scan_unreal(&p);
        }
    }
    // Godot: ~/.local/share/godot/app_userdata/<project>
    for p in subdirs(&env.data_dir.join("godot/app_userdata")) {
        if name_matches(&fname(&p), &names) {
            ctx.scan(&p, 3, 0);
        }
    }
    // Steam userdata (Source engine cfg/vdf): userdata/<uid>/<appid>/{local,remote}
    if let Some(app) = game.app_id.as_deref() {
        for steam in env.steam_roots() {
            for u in locate::resolve(&steam, &format!("userdata/*/{app}")) {
                ctx.scan(&u, 4, 0);
            }
        }
    }

    let mut files: Vec<ConfigFile> = ctx
        .found
        .into_values()
        .map(|c| {
            let is_known = known_canon.contains(&c.path);
            let md = fs::metadata(&c.path);
            ConfigFile {
                id: config_file_id(&c.path),
                display_path: display_path(&c.path, game, env),
                path: c.path.to_string_lossy().to_string(),
                format: c.format,
                size_bytes: md.as_ref().map(|m| m.len()).unwrap_or(0),
                modified: locate::mtime_secs(&c.path),
                has_backup: backup::has_backup(&c.path),
                known: is_known,
                relevance: if is_known { 100 } else { c.relevance },
            }
        })
        .collect();
    files.sort_by(|a, b| b.known.cmp(&a.known).then(b.relevance.cmp(&a.relevance)).then(a.display_path.cmp(&b.display_path)));
    let _ = ctx.game;
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_matching() {
        let g = vec![norm("Red Dead Redemption 2"), norm("Red Dead Redemption 2")];
        assert!(name_matches("Red Dead Redemption 2", &g));
        assert!(name_matches("RedDeadRedemption2", &g));
        assert!(!name_matches("Rockstar Games", &g));
        assert!(!name_matches("My Games", &g));
        let g = vec![norm("The Farmer Was Replaced")];
        assert!(name_matches("TheFarmerWasReplaced", &g));
        assert!(!name_matches("Doc", &g));
    }

    #[test]
    fn relevance_ordering() {
        let ue = relevance(Path::new("/x/Foo/Saved/Config/WindowsNoEditor/GameUserSettings.ini"), ConfigFormat::Ini, false);
        let sys = relevance(Path::new("/x/Settings/system.xml"), ConfigFormat::Xml, false);
        let input = relevance(Path::new("/x/Config/TAInput.ini"), ConfigFormat::Ini, false);
        let save = relevance(Path::new("/x/Saves/save1.json"), ConfigFormat::Json, false);
        assert!(ue >= 95, "{ue}");
        assert!(sys > input && input > save, "{sys} {input} {save}");
    }

    #[test]
    fn ids_are_stable() {
        assert_eq!(config_file_id(Path::new("/a/b")), config_file_id(Path::new("/a/b")));
        assert_ne!(config_file_id(Path::new("/a/b")), config_file_id(Path::new("/a/c")));
    }
}
