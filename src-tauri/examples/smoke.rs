//! Read-only smoke test of the real backend commands the UI calls.
//! `cargo run --manifest-path src-tauri/Cargo.toml --example smoke`
use nv_control_lib::{games, gamesettings, gpu, overlay};

fn summary(c: &[nv_control_lib::models::Control]) -> String {
    let avail = c.iter().filter(|c| c.available).count();
    let ids: Vec<_> = c.iter().map(|c| c.id.as_str()).collect();
    format!("{}/{} available: {}", avail, c.len(), ids.join(", "))
}

#[tokio::main]
async fn main() {
    let gpus = gpu::gpu_list().await.expect("gpu_list");
    println!("GPU: {} / driver {}", gpus[0].name, gpus[0].driver_version);
    let t = gpu::gpu_telemetry(0).await.expect("telemetry");
    println!("Telemetry: {:?}C {:?}% {:?}W {:?}", t.temperature_c, t.gpu_util_pct, t.power_draw_w, t.pstate);
    println!("GPU controls: {}", summary(&gpu::gpu_controls(0).await.expect("gpu_controls")));

    let list = games::games_list(true).await.expect("games_list");
    println!("Games ({}):", list.len());
    for g in &list {
        println!("  {} [{}] dlss={:?} known={} wrapper={}", g.name, g.id, g.dlss.sr_version, g.has_known_settings, g.launch_wrapper_installed);
    }
    let rdr = "steam:1174180";
    println!("Global profile: {}", summary(&games::profile_controls("global".into()).await.expect("global")));
    println!("RDR2 profile: {}", summary(&games::profile_controls(rdr.into()).await.expect("rdr profile")));
    println!("RDR2 DLSS libs: {:?}", games::dlss_scan(rdr.into()).await.map(|v| v.iter().map(|l| (l.file_name.clone(), l.version.clone(), l.origin.clone())).collect::<Vec<_>>()));
    println!("RDR2 launch preview: {:?}", games::launch_preview(rdr.into()).await.map(|p| p.steam_launch_options));
    println!("RDR2 game settings: {}", summary(&gamesettings::game_settings(rdr.into()).await.expect("game_settings")));
    println!("RDR2 presets: {:?}", gamesettings::game_presets(rdr.into()).await);
    println!("RDR2 config files: {:?}", gamesettings::game_config_files(rdr.into()).await.map(|v| v.into_iter().take(4).map(|f| f.display_path).collect::<Vec<_>>()));
    println!("Launcher: {:?}", games::launcher_status().await);
    println!("Active game: {:?}", games::active_game().await);
    let si = overlay::system_info().await.expect("system_info");
    println!("System: {} | {} | {:?} | protons {:?}", si.distro, si.session_type, si.desktop, si.proton_versions);
}
