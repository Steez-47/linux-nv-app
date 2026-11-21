use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use futures_util::{StreamExt, TryStreamExt, stream};
use object::{
    LittleEndian, elf,
    read::elf::{Dyn, ElfFile64},
};
use reqwest::Client;
use serde::Deserialize;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncWriteExt;

use super::{dlss, files};
use crate::{
    error::{AppError, AppResult},
    models::{DlssKind, DlssRelease, DownloadProgress, EVENT_DLSS_DOWNLOAD_PROGRESS},
    paths,
};

const API: &str = "https://api.github.com/repos/NVIDIA/DLSS";
const RAW: &str = "https://raw.githubusercontent.com/NVIDIA/DLSS";
const MAX_BYTES: u64 = 256 * 1024 * 1024;
static CATALOG_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Deserialize)]
struct Tag {
    name: String,
    commit: Commit,
}

#[derive(Deserialize)]
struct Commit {
    sha: String,
}

#[derive(Deserialize)]
struct Tree {
    tree: Vec<Blob>,
    truncated: bool,
}

#[derive(Deserialize)]
struct Blob {
    path: String,
    size: Option<u64>,
}

fn http_error(error: reqwest::Error) -> AppError {
    AppError::Other(format!("NVIDIA/DLSS request failed: {error}"))
}

fn api_response(response: reqwest::Response) -> AppResult<reqwest::Response> {
    if response
        .headers()
        .get("x-ratelimit-remaining")
        .is_some_and(|value| value == "0")
        && !response.status().is_success()
    {
        return Err(AppError::Other("GitHub’s public API rate limit was reached. Try refreshing NVIDIA/DLSS releases later.".into()));
    }
    response.error_for_status().map_err(http_error)
}

fn client() -> AppResult<Client> {
    Client::builder()
        .user_agent("nv-control")
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(http_error)
}

fn validate_platform(platform: &str) -> AppResult<()> {
    if matches!(platform, "windows" | "linux") {
        Ok(())
    } else {
        Err(AppError::InvalidInput(format!(
            "Unknown DLSS platform: {platform}"
        )))
    }
}

fn package_version(tag: &str) -> Option<String> {
    // These SDK tags use a different Windows DLSS FileVersion.
    match tag {
        "v3.1.10" => Some("3.1.11".into()),
        "v3.1.0" | "v3.1.0a" => Some("3.1.1".into()),
        "v2.3.3" => Some("2.3.11".into()),
        "v2.3.2" => Some("2.3.1".into()),
        "v2.2.1" => Some("2.2.16".into()),
        _ => dlss::normalized_version(tag.strip_prefix('v').unwrap_or(tag)),
    }
}

async fn tag_releases(client: &Client, tag: Tag) -> AppResult<Vec<DlssRelease>> {
    let Some(version) = package_version(&tag.name) else {
        return Ok(Vec::new());
    };
    let sha = &tag.commit.sha;
    if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(AppError::Other(
            "GitHub returned an invalid NVIDIA/DLSS commit id".into(),
        ));
    }
    let response = client
        .get(format!("{API}/git/trees/{sha}?recursive=1"))
        .send()
        .await
        .map_err(http_error)?;
    let tree: Tree = api_response(response)?.json().await.map_err(http_error)?;
    if tree.truncated {
        return Err(AppError::Other(format!(
            "GitHub truncated the NVIDIA/DLSS tree for {}",
            tag.name
        )));
    }
    Ok(releases_from_tree(tree, sha, &version))
}

fn releases_from_tree(tree: Tree, sha: &str, version: &str) -> Vec<DlssRelease> {
    tree.tree
        .into_iter()
        .filter_map(|blob| {
            let (platform, name) = blob
                .path
                .strip_prefix("lib/Windows_x86_64/rel/")
                .map(|name| ("windows", name))
                .or_else(|| {
                    blob.path
                        .strip_prefix("lib/Linux_x86_64/rel/")
                        .map(|name| ("linux", name))
                })?;
            let (kind, native_version) = dlss::identify(name)?;
            let version = match (platform, native_version) {
                ("windows", None) => version.to_owned(),
                ("linux", Some(version)) => version,
                _ => return None,
            };
            Some(DlssRelease {
                kind,
                version,
                platform: platform.into(),
                download_url: format!("{RAW}/{sha}/{}", blob.path),
                size_bytes: blob.size,
                sha256: None,
                cached: false,
                published_at: None,
            })
        })
        .collect()
}

async fn fetch_catalog(cached: &[DlssRelease]) -> AppResult<Vec<DlssRelease>> {
    let client = client()?;
    let response = client
        .get(format!("{API}/tags?per_page=100"))
        .send()
        .await
        .map_err(http_error)?;
    let tags: Vec<Tag> = api_response(response)?.json().await.map_err(http_error)?;
    // Reuse trees that were already verified for the exact commit. Fetching
    // every immutable tree on each refresh can exhaust the public API quota.
    let mut known_commits: HashMap<&str, Vec<DlssRelease>> = HashMap::new();
    for release in cached {
        if let Some((sha, _)) = release
            .download_url
            .strip_prefix(RAW)
            .and_then(|url| url.strip_prefix('/'))
            .and_then(|url| url.split_once('/'))
        {
            known_commits.entry(sha).or_default().push(release.clone());
        }
    }
    let all: Vec<Vec<_>> = stream::iter(tags.into_iter().map(|tag| {
        let known = known_commits.get(tag.commit.sha.as_str());
        let client = &client;
        async move {
            match known {
                Some(releases) => Ok(releases.clone()),
                None => tag_releases(client, tag).await,
            }
        }
    }))
    .buffered(5)
    .try_collect()
    .await?;
    // Keep duplicates from distinct tags in the disk snapshot so subsequent
    // refreshes can reuse each commit. Deduplicate within a platform on read.
    let mut releases: Vec<_> = all.into_iter().flatten().collect();
    releases.sort_by_cached_key(|release| std::cmp::Reverse(dlss::version_parts(&release.version)));
    Ok(releases)
}

async fn catalog(refresh: bool) -> AppResult<Vec<DlssRelease>> {
    let _guard = CATALOG_LOCK.lock().await;
    let path = paths::cache_dir().join("dlss-releases.json");
    let cached: Option<Vec<DlssRelease>> = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok());
    if !refresh
        && let Some(releases) = &cached
        && fs::metadata(&path)
            .and_then(|m| m.modified())
            .is_ok_and(|time| {
                time.elapsed()
                    .is_ok_and(|age| age < Duration::from_secs(6 * 3600))
            })
    {
        return Ok(releases.clone());
    }
    match fetch_catalog(cached.as_deref().unwrap_or_default()).await {
        Ok(releases) => {
            if let Err(error) = files::atomic_write(&path, &serde_json::to_vec(&releases)?) {
                log::warn!("Could not cache NVIDIA/DLSS releases: {error}");
            }
            Ok(releases)
        }
        Err(error) if !refresh && cached.is_some() => {
            log::warn!("Using cached NVIDIA/DLSS releases: {error}");
            Ok(cached.unwrap_or_default())
        }
        Err(error) => Err(error),
    }
}

pub(super) async fn list(
    kind: DlssKind,
    platform: String,
    refresh: bool,
) -> AppResult<Vec<DlssRelease>> {
    validate_platform(&platform)?;
    let mut releases = catalog(refresh).await?;
    let mut versions = HashSet::new();
    releases.retain(|release| {
        release.kind == kind
            && release.platform == platform
            && versions.insert(release.version.clone())
    });
    for release in &mut releases {
        release.cached =
            destination(release).is_ok_and(|path| matches_size(&path, release.size_bytes));
    }
    Ok(releases)
}

pub(super) fn destination(release: &DlssRelease) -> AppResult<PathBuf> {
    validate_platform(&release.platform)?;
    let (kind, dll, so) = dlss::names(release.kind);
    let version = dlss::normalized_version(&release.version).ok_or_else(|| {
        AppError::InvalidInput(format!("Invalid DLSS version: {}", release.version))
    })?;
    let file = if release.platform == "windows" {
        dll.to_owned()
    } else {
        format!("{so}{version}")
    };
    Ok(paths::dlss_library_dir()
        .join(kind)
        .join(&release.platform)
        .join(version)
        .join(file))
}

pub(super) fn native_installed_version(path: &Path) -> Option<String> {
    if fs::metadata(path).ok()?.len() > MAX_BYTES {
        return None;
    }
    let bytes = fs::read(path).ok()?;
    let file = ElfFile64::<LittleEndian>::parse(bytes.as_slice()).ok()?;
    let sections = file.elf_section_table();
    let (dynamic, strings) = sections.dynamic(LittleEndian, bytes.as_slice()).ok()??;
    let index = dynamic
        .iter()
        .find(|entry| entry.tag32(LittleEndian) == Some(elf::DT_SONAME as i32))?
        .val32(LittleEndian)?;
    let strings = sections
        .strings(LittleEndian, bytes.as_slice(), strings)
        .ok()?;
    let soname = std::str::from_utf8(strings.get(index).ok()?).ok()?;
    dlss::identify(soname)?.1
}

fn matches_size(path: &Path, size: Option<u64>) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| {
        m.is_file() && m.len() <= MAX_BYTES && size.is_none_or(|size| m.len() == size)
    })
}

async fn verified(path: &Path, release: &DlssRelease) -> AppResult<()> {
    let path = path.to_owned();
    let release = release.clone();
    tokio::task::spawn_blocking(move || {
        let version = if release.platform == "windows" {
            dlss::pe_version(&path)
        } else {
            native_installed_version(&path)
        };
        if !matches_size(&path, release.size_bytes) || version.as_deref() != Some(&release.version)
        {
            return Err(AppError::Other(format!(
                "Downloaded DLSS binary was expected to be version {}, found {}",
                release.version,
                version.as_deref().unwrap_or("no valid version")
            )));
        }
        Ok(())
    })
    .await
    .map_err(|error| AppError::Other(error.to_string()))?
}

fn emit(app: &AppHandle, progress: &DownloadProgress) {
    if let Err(error) = app.emit(EVENT_DLSS_DOWNLOAD_PROGRESS, progress) {
        log::debug!("Could not emit DLSS download progress: {error}");
    }
}

pub(super) async fn download(
    app: AppHandle,
    kind: DlssKind,
    version: String,
    platform: String,
) -> AppResult<DlssRelease> {
    let mut progress = DownloadProgress {
        kind,
        version,
        downloaded: 0,
        total: None,
        done: false,
        error: None,
    };
    let result = download_inner(&app, &mut progress, platform).await;
    progress.done = true;
    progress.error = result.as_ref().err().map(ToString::to_string);
    emit(&app, &progress);
    result
}

async fn download_inner(
    app: &AppHandle,
    progress: &mut DownloadProgress,
    platform: String,
) -> AppResult<DlssRelease> {
    let version = dlss::normalized_version(&progress.version).ok_or_else(|| {
        AppError::InvalidInput(format!("Invalid DLSS version: {}", progress.version))
    })?;
    let mut release = list(progress.kind, platform, false)
        .await?
        .into_iter()
        .find(|release| release.version == version)
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "NVIDIA/DLSS {version} is unavailable for this library and platform"
            ))
        })?;
    let path = destination(&release)?;
    progress.total = release.size_bytes;
    if release.cached && verified(&path, &release).await.is_ok() {
        progress.downloaded = fs::metadata(&path)?.len();
        return Ok(release);
    }

    let response = client()?
        .get(&release.download_url)
        .send()
        .await
        .map_err(http_error)?
        .error_for_status()
        .map_err(http_error)?;
    progress.total = release.size_bytes.or_else(|| response.content_length());
    if progress.total.is_some_and(|total| total > MAX_BYTES) {
        return Err(AppError::Other(
            "NVIDIA/DLSS download exceeds the size limit".into(),
        ));
    }
    emit(app, progress);
    let (file, temp_path) = files::staged_file(&path)?.into_parts();
    let mut file = tokio::fs::File::from_std(file);
    let mut chunks = response.bytes_stream();
    let mut last_emitted = std::time::Instant::now();
    while let Some(chunk) = chunks.try_next().await.map_err(http_error)? {
        progress.downloaded += chunk.len() as u64;
        if progress.downloaded > MAX_BYTES
            || progress
                .total
                .is_some_and(|total| progress.downloaded > total)
        {
            return Err(AppError::Other(
                "NVIDIA/DLSS download exceeds its expected size".into(),
            ));
        }
        file.write_all(&chunk).await?;
        if last_emitted.elapsed() >= Duration::from_millis(100) {
            emit(app, progress);
            last_emitted = std::time::Instant::now();
        }
    }
    file.flush().await?;
    drop(file);
    verified(&temp_path, &release).await?;
    temp_path.persist(&path).map_err(|error| error.error)?;
    release.cached = true;
    Ok(release)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_only_includes_libraries_present_in_the_tag() {
        let tree: Tree = serde_json::from_str(
            r#"{
            "tree": [
                {"path": "lib/Windows_x86_64/rel/nvngx_dlss.dll", "size": 101},
                {"path": "lib/Linux_x86_64/rel/libnvidia-ngx-dlss.so.3.1.1", "size": 102},
                {"path": "lib/Windows_x86_64/other/nvngx_dlssg.dll", "size": 103}
            ],
            "truncated": false
        }"#,
        )
        .unwrap();
        let releases = releases_from_tree(tree, "abcdef", &package_version("v3.1.10").unwrap());
        assert_eq!(releases.len(), 2);
        assert!(releases.iter().all(|release| release.kind == DlssKind::Sr));
        assert!(
            releases
                .iter()
                .any(|release| release.platform == "windows" && release.version == "3.1.11")
        );
        assert!(
            releases
                .iter()
                .any(|release| release.platform == "linux" && release.version == "3.1.1")
        );
    }

    #[tokio::test]
    #[ignore = "Requires access to the public GitHub API"]
    async fn official_catalog() {
        let releases = fetch_catalog(&[]).await.unwrap();
        for platform in ["windows", "linux"] {
            for kind in dlss::KINDS {
                assert!(
                    releases
                        .iter()
                        .any(|release| release.kind == kind && release.platform == platform)
                );
            }
        }
        assert!(
            releases
                .iter()
                .any(|release| release.platform == "windows" && release.version == "3.1.11")
        );
    }

    #[test]
    #[ignore = "Requires a path to the downloaded NVIDIA libraries"]
    fn official_binary_versions() {
        let dir = PathBuf::from(std::env::var_os("NV_CONTROL_DLSS_FIXTURES").expect(
            "Set NV_CONTROL_DLSS_FIXTURES to the directory containing the NVIDIA DLL and .so fixtures",
        ));
        assert_eq!(
            dlss::pe_version(&dir.join("v310.9.16-nvngx_dlss.dll")).as_deref(),
            Some("310.9.16")
        );
        assert_eq!(
            native_installed_version(&dir.join("libnvidia-ngx-dlss.so.310.5.3")).as_deref(),
            Some("310.5.3")
        );
    }
}
