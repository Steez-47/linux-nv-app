use std::{
    ffi::{OsStr, OsString},
    fs,
    io::Write,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
};

use parking_lot::Mutex;

use super::{active, discovery, files, find_game, profiles, steam, vdf};
use crate::{
    error::{AppError, AppResult},
    models::{GLOBAL_PROFILE_ID, Game, GameRuntime, GameSource, LauncherStatus},
    paths,
};

const WRAPPER: &str = "nv-control-run";
const PLACEHOLDER: &str = "%command%";
static CONFIG_LOCK: Mutex<()> = Mutex::new(());

fn wrapper_path() -> AppResult<PathBuf> {
    let home = dirs::home_dir()
        .ok_or_else(|| AppError::NotFound("Could not find your home directory".into()))?;
    Ok(home.join(".local/bin").join(WRAPPER))
}

pub(super) fn wrapper_word() -> AppResult<String> {
    let path = wrapper_path()?;
    if let Some(paths) = std::env::var_os("PATH")
        && std::env::split_paths(&paths)
            .find(|dir| profiles::executable(dir.join(WRAPPER)))
            .is_some_and(|dir| dir.join(WRAPPER) == path)
    {
        return Ok(WRAPPER.into());
    }
    let path = path
        .to_str()
        .ok_or_else(|| AppError::InvalidInput("Launcher path must be valid UTF-8".into()))?;
    shlex::try_quote(path)
        .map(|value| value.into_owned())
        .map_err(|error| AppError::InvalidInput(error.to_string()))
}

pub(super) fn status() -> AppResult<LauncherStatus> {
    let path = wrapper_path()?;
    let mut users: Vec<_> = steam::local_configs(&steam::roots())
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    users.dedup();
    Ok(LauncherStatus {
        wrapper_exists: profiles::executable(&path),
        wrapper_path: path.to_string_lossy().into_owned(),
        steam_running: active::steam_running(),
        steam_users: users,
    })
}

fn install_binary(source: &Path) -> AppResult<()> {
    let path = wrapper_path()?;
    if !profiles::executable(source) {
        return Err(AppError::NotFound(format!(
            "Build nv-control-run next to NV Control at {}",
            source.display()
        )));
    }
    if !path.canonicalize().ok().is_some_and(|installed| {
        source
            .canonicalize()
            .is_ok_and(|source| installed == source)
    }) {
        files::staged_copy(source, &path)?
            .persist(&path)
            .map_err(|error| error.error)?;
    }
    Ok(())
}

fn require_steam_stopped() -> AppResult<()> {
    if active::steam_running() {
        return Err(AppError::InvalidInput(
            "Close Steam completely before changing launch options".into(),
        ));
    }
    Ok(())
}

// Retain shell word offsets so VDF edits preserve quotes and surrounding operators.
fn word_spans(input: &str) -> Vec<std::ops::Range<usize>> {
    let mut start = None;
    let mut quote = None;
    let mut escaped = false;
    let mut words = Vec::new();
    for (index, ch) in input.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && quote != Some('\'') {
            start.get_or_insert(index);
            escaped = true;
        } else if quote == Some(ch) {
            quote = None;
        } else if quote.is_none() {
            match ch {
                '\'' | '"' => {
                    start.get_or_insert(index);
                    quote = Some(ch);
                }
                '#' if start.is_none() => break,
                ' ' | '\t' | '\n' | '\r' | ';' | '&' | '|' | '(' | ')' | '<' | '>' => {
                    if let Some(start) = start.take() {
                        words.push(start..index);
                    }
                }
                _ => {
                    start.get_or_insert(index);
                }
            }
        }
    }
    if let Some(start) = start {
        words.push(start..input.len());
    }
    words
}

fn wrapper_range(options: &str) -> Option<std::ops::Range<usize>> {
    word_spans(options).windows(2).find_map(|pair| {
        let before = &options[pair[0].clone()];
        let after = &options[pair[1].clone()];
        if after != PLACEHOLDER
            || !options[pair[0].end..pair[1].start]
                .chars()
                .all(char::is_whitespace)
        {
            return None;
        }
        let before = shlex::split(before)?;
        let path = Path::new(before.first()?);
        (before.len() == 1 && path.file_name() == Some(OsStr::new(WRAPPER)))
            .then_some(pair[0].start..pair[1].start)
    })
}

pub(super) fn has_wrapper(options: &str) -> bool {
    wrapper_range(options).is_some()
}

fn rewrite(options: &str, wrapper: Option<&str>, original: Option<&str>) -> String {
    if let Some(wrapper) = wrapper {
        if has_wrapper(options) {
            return options.to_owned();
        }
        if let Some(span) = word_spans(options)
            .into_iter()
            .find(|span| &options[span.clone()] == PLACEHOLDER)
        {
            let mut result = options.to_owned();
            result.insert_str(span.start, &format!("{wrapper} "));
            return result;
        }
        if options.trim().is_empty() {
            return format!("{wrapper} {PLACEHOLDER}");
        }
        return format!("{wrapper} {PLACEHOLDER} {options}");
    }
    let Some(range) = wrapper_range(options) else {
        return options.to_owned();
    };
    let token = options[range.clone()].trim_end();
    if let Some(original) = original
        && rewrite(original, Some(token), None) == options
    {
        return original.to_owned();
    }
    if options.trim() == format!("{token} {PLACEHOLDER}") {
        return String::new();
    }
    let mut result = options.to_owned();
    result.replace_range(range, "");
    result
}

fn launch_options(document: &vdf::Value, id: &str) -> Option<String> {
    let app = document.at(steam::APPS_PATH)?.at(&[id])?;
    Some(app.get("LaunchOptions").unwrap_or_default().to_owned())
}

fn rewrite_config(
    input: &str,
    id: &str,
    wrapper: Option<&str>,
    original: Option<&str>,
) -> Result<Option<String>, &'static str> {
    let document = vdf::parse(input)?;
    let Some(app) = document
        .at(steam::APPS_PATH)
        .and_then(|apps| apps.at(&[id]))
    else {
        return Ok(None);
    };
    let vdf::Value::Object(_, close) = app else {
        return Err("expected a Steam app object");
    };
    let mut updated = input.to_owned();
    if let Some(field) = app.field("LaunchOptions") {
        let vdf::Value::Text(value, span) = &field.value else {
            return Err("expected a Steam LaunchOptions string");
        };
        let new = rewrite(value, wrapper, original);
        if new == *value {
            return Ok(None);
        }
        if new.is_empty() {
            updated.replace_range(field.span.clone(), "");
        } else {
            updated.replace_range(span.clone(), &vdf::quote(&new));
        }
    } else if let Some(wrapper) = wrapper {
        let line_start = input[..*close].rfind('\n').map_or(0, |line| line + 1);
        let indent = &input[line_start..*close];
        let line = format!(
            "\t\"LaunchOptions\"\t\t{}\n",
            vdf::quote(&rewrite("", Some(wrapper), None))
        );
        if indent.chars().all(|ch| matches!(ch, ' ' | '\t')) {
            updated.insert_str(line_start, &format!("{indent}{line}"));
        } else {
            updated.insert_str(*close, &format!("\n{line}"));
        }
    } else {
        return Ok(None);
    }
    Ok(Some(updated))
}

pub(super) fn change(game_id: &str, install: bool) -> AppResult<Game> {
    let _lock = CONFIG_LOCK.lock();
    require_steam_stopped()?;
    let mut game = find_game(game_id)?;
    let id = game
        .app_id
        .as_deref()
        .filter(|_| game.source == GameSource::Steam)
        .ok_or_else(|| {
            AppError::Unsupported("Launch option editing is only available for Steam games".into())
        })?;
    let configs = steam::local_configs(&steam::roots());
    let mut found = false;
    let mut staged = Vec::new();
    let word = if install {
        let source = std::env::current_exe()?.with_file_name(WRAPPER);
        install_binary(&source)?;
        Some(wrapper_word()?)
    } else {
        None
    };
    for (_, path) in configs {
        let input = fs::read_to_string(&path)?;
        let document = vdf::parse(&input).map_err(|error| {
            AppError::InvalidInput(format!("Could not read {}: {error}", path.display()))
        })?;
        if launch_options(&document, id).is_none() {
            continue;
        }
        found = true;
        let original = if install {
            None
        } else {
            fs::read_to_string(files::backup_path(&path))
                .ok()
                .and_then(|backup| vdf::parse(&backup).ok())
                .and_then(|vdf| launch_options(&vdf, id))
        };
        if let Some(updated) = rewrite_config(&input, id, word.as_deref(), original.as_deref())
            .map_err(|error| {
                AppError::InvalidInput(format!("Could not change {}: {error}", path.display()))
            })?
        {
            let mut temp = files::staged_file(&path)?;
            temp.as_file()
                .set_permissions(fs::metadata(&path)?.permissions())?;
            temp.write_all(updated.as_bytes())?;
            staged.push((path, input, temp));
        }
    }
    if !found && install {
        return Err(AppError::NotFound(format!(
            "Steam has no local configuration for {}. Launch it once from Steam first.",
            game.name
        )));
    }
    require_steam_stopped()?;
    for (path, input, _) in &staged {
        if fs::read_to_string(path)? != *input {
            return Err(AppError::InvalidInput(format!(
                "{} changed during editing. Try again with Steam closed.",
                path.display()
            )));
        }
        files::backup_once(path)?;
    }
    require_steam_stopped()?;
    for (path, _, temp) in staged {
        temp.persist(&path).map_err(|error| error.error)?;
    }
    game.launch_wrapper_installed = install;
    discovery::update(game_id, |game| game.launch_wrapper_installed = install);
    Ok(game)
}

fn launch_identity<'a>(
    mut args: impl Iterator<Item = &'a OsStr>,
) -> (String, Option<PathBuf>, GameRuntime) {
    let id = ["SteamAppId", "SteamGameId"].into_iter().find_map(|key| {
        let value = std::env::var(key).ok()?;
        active::steam_id(value.as_bytes())?;
        Some(value)
    });
    let prefix = std::env::var_os("STEAM_COMPAT_DATA_PATH")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from);
    let proton = args.any(|arg| Path::new(arg).file_name() == Some(OsStr::new("proton")));
    let game = id.as_ref().and_then(|id| {
        steam::discover()
            .into_iter()
            .find(|game| game.app_id.as_ref() == Some(id))
    });
    let runtime = if proton {
        GameRuntime::Proton { version: None }
    } else {
        game.as_ref()
            .map(|game| game.runtime.clone())
            .unwrap_or(GameRuntime::Unknown)
    };
    (
        id.map_or_else(|| GLOBAL_PROFILE_ID.into(), |id| format!("steam:{id}")),
        prefix.or_else(|| game.and_then(|game| game.prefix_dir).map(PathBuf::from)),
        runtime,
    )
}

fn log_failure(error: impl std::fmt::Display) {
    let cache = paths::cache_dir();
    let result = fs::create_dir_all(&cache).and_then(|()| {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(cache.join("run.log"))?;
        writeln!(file, "{} {error}", chrono::Local::now().to_rfc3339())
    });
    if result.is_err() {
        eprintln!("nv-control-run: {error}");
    }
}

fn exec_with_profile(command: &OsStr, args: &[OsString]) -> AppResult<()> {
    let wrapper = wrapper_path()?;
    if !profiles::executable(&wrapper) {
        install_binary(&std::env::current_exe()?)?;
    }
    let argv = || std::iter::once(command).chain(args.iter().map(OsString::as_os_str));
    let (id, prefix, runtime) = launch_identity(argv());
    let plan = profiles::launch_plan(&id, prefix.as_deref(), &runtime)?;
    let mut wrapped = plan.wrappers.iter().flatten().map(OsStr::new).chain(argv());
    let launcher = wrapped.next().unwrap_or(command);
    profiles::note_indicator(&id, prefix.as_deref(), &plan)?;
    Err(Command::new(launcher)
        .args(wrapped)
        .envs(plan.env.iter().map(|env| (&env.key, &env.value)))
        .exec()
        .into())
}

/// Execute the configured launch and retry with the original argv if setup or exec fails.
pub fn run(args: Vec<OsString>) -> i32 {
    let Some((command, rest)) = args.split_first() else {
        eprintln!("usage: nv-control-run <command> [args...]");
        return 2;
    };
    if let Err(error) = exec_with_profile(command, rest) {
        log_failure(format_args!(
            "Profile launch failed for {}: {error}",
            command.to_string_lossy()
        ));
    }
    let error = Command::new(command).args(rest).exec();
    log_failure(format_args!(
        "Original command failed for {}: {error}",
        command.to_string_lossy()
    ));
    eprintln!(
        "nv-control-run: failed to exec {}: {error}",
        command.to_string_lossy()
    );
    127
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_option_round_trip() {
        for original in [
            "",
            "  -v --flag='some words' ",
            "FOO=2 mangohud %command% --flag",
            "gamescope -- %command% && other-command",
            "FOO='%command%' %command%",
        ] {
            let new = rewrite(original, Some(WRAPPER), None);
            assert!(has_wrapper(&new), "{new}");
            assert_eq!(rewrite(&new, Some(WRAPPER), None), new);
            assert_eq!(rewrite(&new, None, Some(original)), original);
        }
        assert_eq!(
            rewrite("-fullscreen", Some(WRAPPER), None),
            "nv-control-run %command% -fullscreen"
        );
        assert_eq!(
            rewrite("FOO=2 nv-control-run %command% -v", None, None),
            "FOO=2 %command% -v"
        );
        assert!(!has_wrapper("echo 'nv-control-run %command%'"));
        assert!(!has_wrapper("nv-control-run | %command%"));
        assert!(has_wrapper(
            "'/home/test user/.local/bin/nv-control-run' %command%"
        ));
    }

    #[test]
    fn localconfig_rewrite_preserves_unrelated_text() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("localconfig.vdf");
        let input = r#"// header
"UserLocalConfigStore" { "Software" { "Valve" { "Steam" { "apps" {
    "10" { "LaunchOptions"  "\"/some tool\" %command% -test" }
    "11" { "LaunchOptions"  "-keep" }
} } } } }"#;
        fs::write(&path, input).unwrap();
        let updated = rewrite_config(
            &fs::read_to_string(path).unwrap(),
            "10",
            Some(WRAPPER),
            None,
        )
        .unwrap()
        .unwrap();
        assert!(updated.contains(r#"\"/some tool\" nv-control-run %command% -test"#));
        assert!(updated.contains(r#""11" { "LaunchOptions"  "-keep" }"#));
        assert!(updated.starts_with("// header"));
        assert_eq!(
            rewrite_config(&updated, "10", None, None).unwrap().unwrap(),
            input
        );
    }
}
