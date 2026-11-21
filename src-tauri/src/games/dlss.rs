use std::{collections::HashSet, fs, path::Path};

use pelite::{PeFile, pe32::Pe as _, pe64::Pe as _};
use walkdir::{DirEntry, WalkDir};

use super::{active, files};
use crate::{
    error::{AppError, AppResult},
    models::{DlssKind, DlssLibrary, DlssSummary, Game},
};

pub(super) const KINDS: [DlssKind; 3] = [DlssKind::Sr, DlssKind::Fg, DlssKind::Rr];

pub(super) fn names(kind: DlssKind) -> (&'static str, &'static str, &'static str) {
    match kind {
        DlssKind::Sr => ("sr", "nvngx_dlss.dll", "libnvidia-ngx-dlss.so."),
        DlssKind::Fg => ("fg", "nvngx_dlssg.dll", "libnvidia-ngx-dlssg.so."),
        DlssKind::Rr => ("rr", "nvngx_dlssd.dll", "libnvidia-ngx-dlssd.so."),
    }
}

pub(super) fn version_parts(version: &str) -> Option<Vec<u16>> {
    let parts = version
        .split('.')
        .map(str::parse)
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    (2..=4).contains(&parts.len()).then_some(parts)
}

pub(super) fn normalized_version(version: &str) -> Option<String> {
    let mut parts = version_parts(version)?;
    if parts.len() == 4 && parts[3] == 0 {
        parts.pop();
    }
    Some(
        parts
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join("."),
    )
}

pub(super) fn pe_version(path: &Path) -> Option<String> {
    let file = fs::File::open(path).ok()?;
    if file.metadata().ok()?.len() > 256 * 1024 * 1024 {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let resource = match PeFile::from_bytes(&bytes).ok()? {
        PeFile::T32(pe) => pe.resources().ok()?,
        PeFile::T64(pe) => pe.resources().ok()?,
    };
    let info = resource.version_info().ok()?;
    info.translation()
        .iter()
        .find_map(|language| {
            normalized_version(
                &info
                    .value(*language, "FileVersion")?
                    .trim()
                    .replace(',', "."),
            )
        })
        .or_else(|| {
            let v = info.fixed()?.dwFileVersion;
            normalized_version(&format!("{}.{}.{}.{}", v.Major, v.Minor, v.Patch, v.Build))
        })
}

pub(super) fn identify(file: &str) -> Option<(DlssKind, Option<String>)> {
    let lower = file.to_ascii_lowercase();
    KINDS.into_iter().find_map(|kind| {
        let (_, dll, so) = names(kind);
        if lower == dll {
            return Some((kind, None));
        }
        let version = lower.strip_prefix(so)?;
        Some((kind, Some(normalized_version(version)?)))
    })
}

fn visit(entry: &DirEntry) -> bool {
    if entry.depth() == 0 || !entry.file_type().is_dir() {
        return true;
    }
    let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
    !matches!(
        name.as_str(),
        ".git"
            | "node_modules"
            | "compatdata"
            | "shadercache"
            | "pfx"
            | "__installer"
            | "_commonredist"
            | "redist"
            | "movies"
            | "video"
            | "videos"
            | "sound"
            | "audio"
            | "paks"
            | "textures"
            | "localization"
            | "logs"
    )
}

fn library_path(path: &Path, kind: DlssKind, filename_version: Option<String>) -> DlssLibrary {
    let backup = files::backup_path(path);
    let has_backup = backup.is_file();
    let (version, backup_version) = if let Some(version) = filename_version {
        // A swapped file retains the original filename. Its NVIDIA ELF SONAME
        // records the replacement version without a separate state file.
        let installed = has_backup
            .then(|| super::releases::native_installed_version(path))
            .flatten()
            .or_else(|| Some(version.clone()));
        (installed, has_backup.then_some(version))
    } else {
        (
            pe_version(path),
            if has_backup {
                pe_version(&backup)
            } else {
                None
            },
        )
    };
    DlssLibrary {
        kind,
        path: path.to_string_lossy().into_owned(),
        file_name: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        version,
        has_backup,
        backup_version,
        origin: "game".to_owned(),
    }
}

fn game_libraries(
    game: &Game,
) -> impl Iterator<Item = (std::path::PathBuf, DlssKind, Option<String>)> {
    WalkDir::new(&game.install_dir)
        .max_depth(10)
        .sort_by_file_name()
        .into_iter()
        .filter_entry(visit)
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| {
            let (kind, version) = identify(entry.file_name().to_str()?)?;
            Some((entry.into_path(), kind, version))
        })
}

fn ngx_versions(config: &str) -> Vec<(DlssKind, String)> {
    let mut current = None;
    let mut versions = Vec::new();
    let mut seen = HashSet::new();
    for line in config.lines() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.starts_with('[') {
            current = match line.to_ascii_lowercase().as_str() {
                "[dlss]" => Some(DlssKind::Sr),
                "[dlssg]" => Some(DlssKind::Fg),
                "[dlssd]" => Some(DlssKind::Rr),
                _ => None,
            };
        } else if let Some(kind) = current
            && let Some((key, value)) = line.split_once('=')
            && let Some(id) = key.trim().to_ascii_lowercase().strip_prefix("app_")
            && !id.is_empty()
            && id.bytes().all(|b| b.is_ascii_hexdigit())
            && let Some(version) =
                normalized_version(value.split([';', '#']).next().unwrap_or_default().trim())
            && seen.insert((kind, version.clone()))
        {
            versions.push((kind, version));
        }
    }
    versions
}

pub(super) fn scan(game: &Game) -> Vec<DlssLibrary> {
    let mut libraries: Vec<_> = game_libraries(game)
        .map(|(path, kind, version)| library_path(&path, kind, version))
        .collect();
    if let Some(prefix) = &game.prefix_dir {
        let prefix = Path::new(prefix);
        let wine_root = if prefix.join("pfx").is_dir() {
            prefix.join("pfx")
        } else {
            prefix.to_owned()
        };
        let path = wine_root.join("drive_c/ProgramData/NVIDIA/NGX/models/nvngx_config.txt");
        if let Ok(config) = fs::read_to_string(&path) {
            libraries.extend(ngx_versions(&config).into_iter().map(|(kind, version)| {
                DlssLibrary {
                    kind,
                    path: path.to_string_lossy().into_owned(),
                    file_name: names(kind).1.to_owned(),
                    version: Some(version),
                    has_backup: false,
                    backup_version: None,
                    origin: "ngx-updater".to_owned(),
                }
            }));
        }
    }
    libraries
}

pub(super) fn summary(libraries: &[DlssLibrary]) -> DlssSummary {
    let highest = |kind, origin| {
        libraries
            .iter()
            .filter(|lib| lib.kind == kind && lib.origin == origin)
            .filter_map(|lib| lib.version.as_deref())
            .max_by_key(|version| version_parts(version))
            .map(str::to_owned)
    };
    DlssSummary {
        has_dlss: !libraries.is_empty(),
        sr_version: highest(DlssKind::Sr, "game"),
        fg_version: highest(DlssKind::Fg, "game"),
        rr_version: highest(DlssKind::Rr, "game"),
        ngx_updater_sr_version: highest(DlssKind::Sr, "ngx-updater"),
    }
}

pub(super) fn require_stopped(game: &Game) -> AppResult<()> {
    if active::is_running(game) {
        return Err(AppError::InvalidInput(format!(
            "Close {} before changing DLSS libraries",
            game.name
        )));
    }
    Ok(())
}

pub(super) fn target(game: &Game, kind: DlssKind, restore: bool) -> AppResult<DlssLibrary> {
    let native = matches!(game.runtime, crate::models::GameRuntime::Native);
    let mut candidates: Vec<_> = game_libraries(game)
        .filter(|(path, candidate, _)| {
            *candidate == kind && (!restore || files::backup_path(path).is_file())
        })
        .collect();
    candidates.sort_by_key(|(path, _, version)| {
        ((version.is_some() != native), path.components().count())
    });
    let (path, kind, version) = candidates.into_iter().next().ok_or_else(|| {
        let what = if restore {
            "DLSS backup"
        } else {
            "DLSS library"
        };
        AppError::NotFound(format!(
            "No {what} for {} in {}",
            names(kind).0.to_uppercase(),
            game.name
        ))
    })?;
    Ok(library_path(&path, kind, version))
}

pub(super) fn replace(
    game: &Game,
    target: &DlssLibrary,
    source: &Path,
    restore: bool,
) -> AppResult<DlssLibrary> {
    let path = Path::new(&target.path);
    let install = Path::new(&game.install_dir).canonicalize()?;
    let canonical = path.canonicalize()?;
    if !canonical.starts_with(install) || !fs::symlink_metadata(path)?.is_file() {
        return Err(AppError::InvalidInput(format!(
            "DLSS path is outside the game or is a symlink: {}",
            path.display()
        )));
    }
    let backup = files::backup_path(path);
    if let Ok(meta) = fs::symlink_metadata(&backup)
        && !meta.is_file()
    {
        return Err(AppError::InvalidInput(
            "DLSS backup must be a regular file".into(),
        ));
    }
    let staged = files::staged_copy(source, path)?;
    staged
        .as_file()
        .set_permissions(fs::metadata(path)?.permissions())?;
    require_stopped(game)?;
    if !restore {
        files::backup_once(path)?;
        require_stopped(game)?;
    }
    // Retain the shipped filename, which the game or its symlinks may load by exact name.
    staged.persist(path).map_err(|error| error.error)?;
    if restore {
        fs::remove_file(backup)?;
    }
    let file_version = identify(&target.file_name).and_then(|(_, version)| version);
    Ok(library_path(path, target.kind, file_version))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_keeps_filename_and_original_backup_and_refuses_running_game() {
        use crate::models::{GameRuntime, GameSource};

        let dir = tempfile::tempdir().unwrap();
        let install = dir.path().join("game");
        fs::create_dir(&install).unwrap();
        let path = install.join("libnvidia-ngx-dlss.so.3.7.0");
        let backup = files::backup_path(&path);
        let replacement = dir.path().join("libnvidia-ngx-dlss.so.310.5.3");
        fs::write(&path, b"original").unwrap();
        fs::write(&replacement, b"replacement").unwrap();
        let steam_id = "9999999999999";
        let game = Game {
            id: format!("steam:{steam_id}"),
            source: GameSource::Steam,
            app_id: Some(steam_id.into()),
            name: "Test game".into(),
            install_dir: install.to_string_lossy().into_owned(),
            prefix_dir: None,
            runtime: GameRuntime::Native,
            cover_url: None,
            hero_url: None,
            size_bytes: None,
            last_played: None,
            dlss: DlssSummary::default(),
            launch_wrapper_installed: false,
            has_profile: false,
            has_known_settings: false,
        };
        let mut child = std::process::Command::new("sleep")
            .arg("5")
            .env("SteamAppId", steam_id)
            .spawn()
            .unwrap();
        let running = require_stopped(&game);
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(matches!(running, Err(AppError::InvalidInput(_))));

        let target = target(&game, DlssKind::Sr, false).unwrap();
        let swapped = replace(&game, &target, &replacement, false).unwrap();
        assert_eq!(swapped.path, path.to_str().unwrap());
        assert_eq!(fs::read(&path).unwrap(), b"replacement");
        assert_eq!(fs::read(&backup).unwrap(), b"original");

        fs::write(&replacement, b"another replacement").unwrap();
        replace(&game, &target, &replacement, false).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"another replacement");
        assert_eq!(fs::read(&backup).unwrap(), b"original");
        let restored = replace(&game, &target, &backup, true).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"original");
        assert!(!restored.has_backup);
        assert!(!backup.exists());
    }

    #[test]
    fn reads_ngx_config_sections_and_versions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nvngx_config.txt");
        fs::write(
            &path,
            "\u{feff}[DLSS]\r\napp_a138 = 310.5.3.0 ; note\napp_00a2 = 310.5.3\n\
            [dlssg]\napp_ABCD= 310.5.2\n[unrelated]\napp_3 = 2.0.0\n\
            [dlssd]\napp_000C=310.4.0\napp_nonsense=310.8.2\napp_7=garbage\n",
        )
        .unwrap();
        assert_eq!(
            ngx_versions(&fs::read_to_string(path).unwrap()),
            [
                (DlssKind::Sr, "310.5.3".into()),
                (DlssKind::Fg, "310.5.2".into()),
                (DlssKind::Rr, "310.4.0".into()),
            ]
        );
    }
}
