use std::{collections::HashSet, fs, path::Path, process::Command};

use parking_lot::Mutex;
use serde_json::Value;

use super::{dlss, profiles, steam};
use crate::models::{DlssSummary, Game, GameRuntime, GameSource};

static GAMES: Mutex<Option<Vec<Game>>> = Mutex::new(None);

pub(super) fn list(refresh: bool) -> Vec<Game> {
    let mut cache = GAMES.lock();
    if refresh || cache.is_none() {
        let mut games = steam::discover();
        games.extend(heroic());
        games.extend(lutris());
        let settings_env = crate::gamesettings::locate::Env::real();
        for game in &mut games {
            update_profile(game);
            // File-aware check so generic descriptors (e.g. any Unreal Engine game) are detected.
            game.has_known_settings =
                crate::gamesettings::known::has_known_settings_for(game, &settings_env);
            game.dlss = dlss::summary(&dlss::scan(game));
        }
        games.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        *cache = Some(games);
    }
    cache.as_ref().cloned().unwrap_or_default()
}

pub(super) fn update(id: &str, f: impl FnOnce(&mut Game)) {
    if let Some(game) = GAMES
        .lock()
        .as_mut()
        .and_then(|games| games.iter_mut().find(|g| g.id == id))
    {
        f(game);
    }
}

pub(super) fn update_profile(game: &mut Game) {
    game.has_profile = profiles::profile_path(&game.id).is_ok_and(|path| path.is_file());
}

fn string<'a>(record: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .find_map(|key| record.get(key).and_then(Value::as_str))
        .filter(|value| !value.is_empty())
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

fn numeric(record: &Value, key: &str) -> Option<u64> {
    record
        .get(key)?
        .as_u64()
        .or_else(|| record.get(key)?.as_str()?.parse().ok())
}

fn heroic() -> Vec<Game> {
    let mut configs = Vec::new();
    if let Some(config) = dirs::config_dir() {
        configs.push(config);
    }
    if let Some(home) = dirs::home_dir() {
        configs.push(home.join(".var/app/com.heroicgameslauncher.hgl/config"));
    }
    let mut seen = HashSet::new();
    let mut games = Vec::new();
    for config in configs {
        let heroic = config.join("heroic");
        let legendary = heroic.join("legendaryConfig/legendary");
        for path in [
            legendary.join("installed.json"),
            legendary.join("manifests/installed.json"),
            heroic.join("gog_store/installed.json"),
            config.join("legendary/installed.json"),
        ] {
            let Some(json) = read_json(&path) else {
                continue;
            };
            let installed = json.get("installed").unwrap_or(&json);
            let records: Vec<_> = if let Some(array) = installed.as_array() {
                array.iter().map(|item| (None, item)).collect()
            } else if let Some(map) = installed.as_object() {
                map.iter()
                    .map(|(key, item)| (Some(key.as_str()), item))
                    .collect()
            } else {
                continue;
            };
            for (key, record) in records {
                let Some(id) = string(record, &["app_name", "appName"]).or(key) else {
                    continue;
                };
                let Some(install) =
                    string(record, &["install_path", "installPath", "instapp_path"])
                else {
                    continue;
                };
                let install = Path::new(install);
                if !profiles::valid_id_part(id)
                    || !install.is_absolute()
                    || !install.is_dir()
                    || !seen.insert(id.to_owned())
                {
                    continue;
                }
                let settings = read_json(&heroic.join("GamesConfig").join(format!("{id}.json")));
                let settings = settings.as_ref().map(|v| v.get(id).unwrap_or(v));
                let prefix = settings.and_then(|v| string(v, &["winePrefix"]));
                let wine = settings.and_then(|v| v.get("wineVersion"));
                let version = wine.and_then(|v| string(v, &["name"])).map(str::to_owned);
                let runtime = match (
                    string(record, &["platform"]),
                    wine.and_then(|v| string(v, &["type"])),
                ) {
                    (Some("linux" | "Linux"), _) => GameRuntime::Native,
                    (_, Some("proton" | "Proton")) => GameRuntime::Proton { version },
                    _ => GameRuntime::Wine { version },
                };
                let mut game = external_game(
                    GameSource::Heroic,
                    id,
                    string(record, &["title", "name"]).unwrap_or(id),
                    install,
                    runtime,
                );
                game.prefix_dir = prefix.map(str::to_owned);
                game.size_bytes =
                    numeric(record, "install_size").or_else(|| numeric(record, "disk_size"));
                games.push(game);
            }
        }
    }
    games
}

fn lutris() -> Vec<Game> {
    let Some(data) = dirs::data_dir() else {
        return vec![];
    };
    let db = data.join("lutris/pga.db");
    if !db.is_file() {
        return vec![];
    }
    let output = Command::new("sqlite3")
        .args(["-readonly", "-json"])
        .arg(db)
        .arg("SELECT id, name, directory, runner, lastplayed FROM games WHERE installed = 1")
        .output();
    let Ok(output) = output else { return vec![] };
    if !output.status.success() {
        return vec![];
    }
    serde_json::from_slice::<Vec<Value>>(&output.stdout)
        .unwrap_or_default()
        .iter()
        .filter_map(|record| {
            let id = numeric(record, "id")?.to_string();
            let install = Path::new(string(record, &["directory"])?);
            if !install.is_absolute() || !install.is_dir() {
                return None;
            }
            let runtime = match string(record, &["runner"]) {
                Some("linux") => GameRuntime::Native,
                Some("wine") => GameRuntime::Wine { version: None },
                _ => GameRuntime::Unknown,
            };
            let mut game = external_game(
                GameSource::Lutris,
                &id,
                string(record, &["name"]).unwrap_or(&id),
                install,
                runtime,
            );
            game.last_played = numeric(record, "lastplayed").filter(|n| *n > 0);
            Some(game)
        })
        .collect()
}

fn external_game(
    source: GameSource,
    app_id: &str,
    name: &str,
    install: &Path,
    runtime: GameRuntime,
) -> Game {
    let source_name = if source == GameSource::Heroic {
        "heroic"
    } else {
        "lutris"
    };
    Game {
        id: format!("{source_name}:{app_id}"),
        source,
        app_id: Some(app_id.to_owned()),
        name: name.to_owned(),
        install_dir: install.to_string_lossy().into_owned(),
        prefix_dir: None,
        runtime,
        cover_url: None,
        hero_url: None,
        size_bytes: None,
        last_played: None,
        dlss: DlssSummary::default(),
        launch_wrapper_installed: false,
        has_profile: false,
        has_known_settings: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires the development machine's Steam installation"]
    fn real_steam_discovery() {
        let games = list(true);
        for id in ["steam:1174180", "steam:252950", "steam:2225070"] {
            let game = games.iter().find(|game| game.id == id).unwrap();
            eprintln!(
                "{}: {:?}, {:?}, DLSS {:?}",
                game.name, game.runtime, game.cover_url, game.dlss
            );
            assert!(matches!(game.runtime, GameRuntime::Proton { .. }));
        }
        assert!(
            games
                .iter()
                .all(|g| g.id != "steam:228980" && !g.name.starts_with("Steam Linux Runtime"))
        );
        let rdr2 = games
            .iter()
            .find(|game| game.id == "steam:1174180")
            .unwrap();
        assert!(rdr2.dlss.has_dlss);
    }
}
