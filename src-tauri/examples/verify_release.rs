//! Verify the release directory with the same embedded key and updater as the app.
//! Does not start a desktop session, download, or install anything.
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{env, fs, path::PathBuf};
use tauri::test::{mock_builder, mock_context, noop_assets};
use tauri_plugin_updater::UpdaterExt;

fn main() -> Result<()> {
    let dir = PathBuf::from(
        env::args_os()
            .nth(1)
            .context("expected release directory")?,
    );
    let manifest: Value = serde_json::from_slice(&fs::read(dir.join("latest.json"))?)?;
    let config: Value = serde_json::from_str(include_str!("../tauri.conf.json"))?;
    let version = env!("CARGO_PKG_VERSION");
    ensure!(manifest["version"] == version && config["version"] == version);
    let updater = &config["plugins"]["updater"];
    ensure!(updater["requireSignedVersion"] == true);

    let mut context = mock_context(noop_assets());
    context
        .config_mut()
        .plugins
        .0
        .insert("updater".into(), updater.clone());
    context.package_info_mut().version = version.parse()?;
    let app = mock_builder()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .build(context)?;
    // The current release must never prompt to reinstall itself.
    ensure!(app.updater()?.restore_update(manifest.clone())?.is_none());
    for (format, extension) in [("appimage", ".AppImage"), ("deb", ".deb"), ("rpm", ".rpm")] {
        let update = app
            .updater_builder()
            .target(format!("linux-x86_64-{format}"))
            .version_comparator(|_, _| true)
            .build()?
            .restore_update(manifest.clone())?
            .context("missing update")?;
        let url = update.download_url.as_str();
        let prefix =
            format!("https://github.com/Steez-47/linux-nv-app/releases/download/v{version}/");
        let name = url
            .strip_prefix(&prefix)
            .context("unexpected release URL")?;
        ensure!(!name.contains('/') && name.ends_with(extension));
        let mut bytes = fs::read(dir.join(name))?;
        update
            .verify(&bytes)
            .with_context(|| format!("invalid signature for {name}"))?;
        ensure!(!bytes.is_empty());
        bytes[0] ^= 1;
        ensure!(update.verify(&bytes).is_err(), "tampered {name} accepted");
        println!("Verified {name}");
    }
    Ok(())
}
