use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Component, Path, PathBuf},
};

use walkdir::WalkDir;

use super::vdf;
use crate::models::{DlssSummary, Game, GameRuntime, GameSource};

pub(super) const APPS_PATH: &[&str] =
    &["UserLocalConfigStore", "Software", "Valve", "Steam", "apps"];

pub(super) fn roots() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(data) = dirs::data_dir() {
        candidates.push(data.join("Steam"));
    }
    if let Some(home) = dirs::home_dir() {
        candidates.extend([
            home.join(".local/share/Steam"),
            home.join(".steam/steam"),
            home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"),
        ]);
    }
    let mut seen = HashSet::new();
    candidates
        .into_iter()
        .filter_map(|path| path.canonicalize().ok())
        .filter(|path| seen.insert(path.clone()))
        .collect()
}

pub(super) fn local_configs(roots: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut files = Vec::new();
    for root in roots {
        for user in fs::read_dir(root.join("userdata"))
            .into_iter()
            .flatten()
            .flatten()
        {
            let id = user.file_name().to_string_lossy().into_owned();
            let config = user.path().join("config/localconfig.vdf");
            if id.bytes().all(|b| b.is_ascii_digit()) && config.is_file() {
                files.push((id, config));
            }
        }
    }
    files.sort();
    files
}

fn read_vdf(path: &Path) -> Option<vdf::Value> {
    vdf::parse(&fs::read_to_string(path).ok()?).ok()
}

fn library_roots(root: &Path) -> Vec<PathBuf> {
    let folders = ["config/libraryfolders.vdf", "steamapps/libraryfolders.vdf"];
    let mut libraries = vec![root.to_owned()];
    for folder in folders {
        if let Some(vdf) = read_vdf(&root.join(folder))
            && let Some(entries) = vdf.at(&["libraryfolders"])
        {
            for field in entries.fields() {
                if field.key.bytes().all(|b| b.is_ascii_digit())
                    && let Some(path) = field.value.text().or_else(|| field.value.get("path"))
                    && let Ok(path) = Path::new(path).canonicalize()
                    && !libraries.contains(&path)
                {
                    libraries.push(path);
                }
            }
        }
    }
    libraries
}

#[derive(Default)]
struct AppState {
    last_played: Option<u64>,
    wrapped: bool,
}

fn app_states(roots: &[PathBuf]) -> HashMap<String, AppState> {
    let mut states = HashMap::<_, AppState>::new();
    for (_, file) in local_configs(roots) {
        let Some(config) = read_vdf(&file) else {
            continue;
        };
        let Some(apps) = config.at(APPS_PATH) else {
            continue;
        };
        for field in apps.fields() {
            let state = states.entry(field.key.clone()).or_default();
            let played = number(&field.value, "LastPlayed").filter(|n| *n > 0);
            state.last_played = state.last_played.max(played);
            state.wrapped |= field
                .value
                .get("LaunchOptions")
                .is_some_and(super::launcher::has_wrapper);
        }
    }
    states
}

fn number(vdf: &vdf::Value, key: &str) -> Option<u64> {
    vdf.get(key)?.parse().ok()
}

fn steam_tool(id: &str, name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    id == "228980"
        || matches!(
            name.as_str(),
            "proton" | "steam controller configs" | "ubisoft connect services"
        )
        || name.starts_with("proton ")
        || name.starts_with("proton-")
        || name.starts_with("steam linux runtime")
        || name.starts_with("steam runtime")
        || name.starts_with("steamworks common redistributables")
}

fn compat_mapping(config: Option<&vdf::Value>, id: &str) -> Option<String> {
    let tool = config?
        .at(&[
            "InstallConfigStore",
            "Software",
            "Valve",
            "Steam",
            "CompatToolMapping",
            id,
        ])?
        .get("name")?;
    let lower = tool.to_ascii_lowercase();
    (!lower.is_empty() && lower != "none" && !lower.starts_with("steam-linux-runtime"))
        .then(|| tool.to_owned())
}

fn prefix_version(prefix: &Path) -> Option<String> {
    if let Ok(config) = fs::read_to_string(prefix.join("config_info")) {
        let mut lines = config.lines().map(str::trim);
        let version = lines.next().filter(|line| !line.is_empty());
        let tool = lines.by_ref().take(3).find_map(|line| {
            let path = Path::new(line);
            let tool = path
                .ancestors()
                .find(|part| part.file_name().is_some_and(|name| name == "files"))?;
            tool.parent()?.file_name()?.to_str().map(str::to_owned)
        });
        if tool.is_some() || version.is_some() {
            return tool.or_else(|| version.map(str::to_owned));
        }
    }
    fs::read_to_string(prefix.join("version"))
        .ok()
        .and_then(|data| {
            data.lines()
                .next()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
        })
}

fn art(root: &Path, id: &str) -> (Option<String>, Option<String>) {
    let cache = root.join("appcache/librarycache");
    let mut cover = None;
    let mut hero = None;
    let mut candidates: Vec<_> = WalkDir::new(cache.join(id))
        .max_depth(2)
        .sort_by_file_name()
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .collect();
    candidates.extend(
        [
            cache.join(format!("{id}_library_600x900.jpg")),
            cache.join(format!("{id}_library_hero.jpg")),
        ]
        .into_iter()
        .filter(|path| path.is_file()),
    );
    for path in candidates {
        let file = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_ascii_lowercase();
        let file = file.strip_prefix(&format!("{id}_")).unwrap_or(&file);
        let is_image = [".jpg", ".jpeg", ".png", ".webp"]
            .iter()
            .any(|ext| file.ends_with(ext));
        if !is_image {
            continue;
        }
        if cover.is_none()
            && (file.starts_with("library_600x900") || file.starts_with("library_capsule"))
        {
            cover = reqwest::Url::from_file_path(&path).ok().map(Into::into);
        }
        if hero.is_none() && file.starts_with("library_hero") && !file.contains("blur") {
            hero = reqwest::Url::from_file_path(&path).ok().map(Into::into);
        }
    }
    let cdn = format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{id}");
    (
        cover.or_else(|| Some(format!("{cdn}/library_600x900.jpg"))),
        hero.or_else(|| Some(format!("{cdn}/library_hero.jpg"))),
    )
}

pub(super) fn discover() -> Vec<Game> {
    let roots = roots();
    let states = app_states(&roots);
    let mut games = Vec::new();
    let mut seen = HashSet::new();
    for root in &roots {
        let config = read_vdf(&root.join("config/config.vdf"));
        for library in library_roots(root) {
            let apps_dir = library.join("steamapps");
            for entry in fs::read_dir(&apps_dir).into_iter().flatten().flatten() {
                let filename = entry.file_name();
                let Some(file_id) = filename
                    .to_str()
                    .and_then(|s| s.strip_prefix("appmanifest_"))
                    .and_then(|s| s.strip_suffix(".acf"))
                else {
                    continue;
                };
                let Some(manifest) = read_vdf(&entry.path()) else {
                    continue;
                };
                let Some(app) = manifest.at(&["AppState"]) else {
                    continue;
                };
                let (Some(id), Some(name), Some(install)) =
                    (app.get("appid"), app.get("name"), app.get("installdir"))
                else {
                    continue;
                };
                if id != file_id
                    || id.is_empty()
                    || !id.bytes().all(|b| b.is_ascii_digit())
                    || steam_tool(id, name)
                {
                    continue;
                }
                let mut parts = Path::new(install).components();
                if !matches!(parts.next(), Some(Component::Normal(_))) || parts.next().is_some() {
                    continue;
                }
                let install = apps_dir.join("common").join(install);
                if !install.is_dir() || !seen.insert(id.to_owned()) {
                    continue;
                }
                let prefix = apps_dir.join("compatdata").join(id);
                let mapped = compat_mapping(config.as_ref(), id);
                let runtime = if prefix.join("pfx").is_dir() || mapped.is_some() {
                    GameRuntime::Proton {
                        version: prefix_version(&prefix).or(mapped),
                    }
                } else {
                    GameRuntime::Native
                };
                let (cover_url, hero_url) = art(root, id);
                let state = states.get(id);
                games.push(Game {
                    id: format!("steam:{id}"),
                    source: GameSource::Steam,
                    app_id: Some(id.to_owned()),
                    name: name.to_owned(),
                    install_dir: install.to_string_lossy().into_owned(),
                    prefix_dir: prefix
                        .is_dir()
                        .then(|| prefix.to_string_lossy().into_owned()),
                    runtime,
                    cover_url,
                    hero_url,
                    size_bytes: number(app, "SizeOnDisk"),
                    last_played: state
                        .and_then(|state| state.last_played)
                        .or_else(|| number(app, "LastPlayed").filter(|n| *n > 0)),
                    dlss: DlssSummary::default(),
                    launch_wrapper_installed: state.is_some_and(|state| state.wrapped),
                    has_profile: false,
                    has_known_settings: false,
                });
            }
        }
    }
    games
}
