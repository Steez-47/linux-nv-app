//! Path helpers: environment roots, Wine prefix user dir, case-insensitive glob resolution
//! and descriptor `root:relative/glob` location expansion.

use crate::models::Game;
use std::fs;
use std::path::{Path, PathBuf};

/// Filesystem roots the module works against (overridable for tests).
#[derive(Debug, Clone)]
pub struct Env {
    pub home: PathBuf,
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
}

impl Env {
    pub fn real() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
        Env {
            config_dir: dirs::config_dir().unwrap_or_else(|| home.join(".config")),
            data_dir: dirs::data_dir().unwrap_or_else(|| home.join(".local/share")),
            home,
        }
    }

    pub fn for_home(home: &Path) -> Self {
        Env { home: home.to_path_buf(), config_dir: home.join(".config"), data_dir: home.join(".local/share") }
    }

    /// Steam installation roots that exist.
    pub fn steam_roots(&self) -> Vec<PathBuf> {
        [self.data_dir.join("Steam"), self.home.join(".steam/steam"), self.home.join(".steam/root")]
            .into_iter()
            .filter(|p| p.is_dir())
            .collect()
    }
}

/// Case-insensitive child lookup (Wine prefixes and Windows-authored paths are case-insensitive).
pub fn child_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(name);
    if exact.exists() {
        return Some(exact);
    }
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|e| e.path())
}

/// `<prefix>/pfx/drive_c/users/<user>` (Steam) or `<prefix>/drive_c/users/<user>` (plain Wine).
pub fn prefix_user_dir(game: &Game) -> Option<PathBuf> {
    let prefix = Path::new(game.prefix_dir.as_deref()?);
    let drive_c = [prefix.join("pfx/drive_c"), prefix.join("drive_c")].into_iter().find(|p| p.is_dir())?;
    let users = drive_c.join("users");
    if let Some(p) = child_ci(&users, "steamuser").filter(|p| p.is_dir()) {
        return Some(p);
    }
    let mut cands: Vec<PathBuf> = fs::read_dir(&users)
        .ok()?
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_ascii_lowercase();
            !matches!(n.as_str(), "public" | "all users" | "default" | "default user")
        })
        .map(|e| e.path())
        .collect();
    cands.sort();
    cands.into_iter().next()
}

pub fn glob_match(pat: &str, text: &str) -> bool {
    fn rec(p: &[char], t: &[char]) -> bool {
        match p.first() {
            None => t.is_empty(),
            Some('*') => (0..=t.len()).any(|i| rec(&p[1..], &t[i..])),
            Some('?') => !t.is_empty() && rec(&p[1..], &t[1..]),
            Some(c) => t.first().is_some_and(|x| x == c) && rec(&p[1..], &t[1..]),
        }
    }
    let p: Vec<char> = pat.to_lowercase().chars().collect();
    let t: Vec<char> = text.to_lowercase().chars().collect();
    rec(&p, &t)
}

/// Resolves `rel` ("a/*/b?.ini", `/`-separated, case-insensitive, `*`/`?` wildcards) below `base`.
pub fn resolve(base: &Path, rel: &str) -> Vec<PathBuf> {
    let mut cur = vec![base.to_path_buf()];
    for seg in rel.split('/').filter(|s| !s.is_empty()) {
        let mut next = Vec::new();
        for dir in &cur {
            if seg.contains('*') || seg.contains('?') {
                if let Ok(rd) = fs::read_dir(dir) {
                    let mut names: Vec<_> = rd.flatten().filter(|e| glob_match(seg, &e.file_name().to_string_lossy())).map(|e| e.path()).collect();
                    names.sort();
                    next.extend(names);
                }
            } else if let Some(p) = child_ci(dir, seg) {
                next.push(p);
            }
        }
        cur = next;
        if cur.is_empty() {
            break;
        }
    }
    cur
}

fn expand_vars(s: &str, game: &Game) -> String {
    s.replace("{appid}", game.app_id.as_deref().unwrap_or("")).replace("{name}", &game.name)
}

/// Expands a descriptor location `root:relative/path/with/globs` to existing paths.
/// Roots: `prefix` (Wine user dir), `install`, `home`, `config` (~/.config), `data`
/// (~/.local/share), `steam` (a Steam root, e.g. for `userdata/*/{appid}/...`).
pub fn expand_location(loc: &str, game: &Game, env: &Env) -> Vec<PathBuf> {
    let Some((root, rel)) = loc.split_once(':') else { return vec![] };
    let rel = expand_vars(rel, game);
    let bases: Vec<PathBuf> = match root {
        "prefix" => prefix_user_dir(game).into_iter().collect(),
        "install" => vec![PathBuf::from(&game.install_dir)],
        "home" => vec![env.home.clone()],
        "config" => vec![env.config_dir.clone()],
        "data" => vec![env.data_dir.clone()],
        "steam" => env.steam_roots(),
        _ => vec![],
    };
    bases.iter().flat_map(|b| resolve(b, &rel)).collect()
}

pub fn mtime_secs(p: &Path) -> u64 {
    fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glob() {
        assert!(glob_match("Windows*", "WindowsNoEditor"));
        assert!(glob_match("*.ini", "GameUserSettings.INI"));
        assert!(!glob_match("a?c", "ac"));
    }

    #[test]
    fn resolve_case_insensitive_and_globs() {
        let d = tempfile::tempdir().unwrap();
        fs::create_dir_all(d.path().join("My Games/Foo/Saved/Config/WindowsNoEditor")).unwrap();
        fs::write(d.path().join("My Games/Foo/Saved/Config/WindowsNoEditor/GameUserSettings.ini"), "x").unwrap();
        let r = resolve(d.path(), "my games/*/saved/config/Windows*/gameusersettings.ini");
        assert_eq!(r.len(), 1);
        assert!(resolve(d.path(), "nope/*").is_empty());
    }
}
