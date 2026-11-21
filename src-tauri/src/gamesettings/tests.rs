//! Integration tests: discovery + generic editing + curated descriptors against copies of
//! real (sanitised) config files from `fixtures/`. Nothing here touches real game files.

use super::*;
use crate::models::{DlssSummary, GameRuntime, GameSource};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};

struct Fx {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    game: Game,
    env: Env,
}

fn copy_tree(from: &Path, to: &Path) {
    for e in walkdir::WalkDir::new(from).into_iter().flatten() {
        let rel = e.path().strip_prefix(from).unwrap();
        let dest = to.join(rel);
        if e.file_type().is_dir() {
            fs::create_dir_all(&dest).unwrap();
        } else {
            fs::copy(e.path(), &dest).unwrap();
        }
    }
}

/// Copies `fixtures/<fixture>` into a temp "compatdata/<app_id>" and builds a Game for it.
fn fx(fixture: &str, app_id: &str, name: &str) -> Fx {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().to_path_buf();
    let prefix = root.join("compatdata").join(app_id);
    fs::create_dir_all(&prefix).unwrap();
    if !fixture.is_empty() {
        copy_tree(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/gamesettings/fixtures").join(fixture), &prefix);
    }
    let install = root.join("common").join(name);
    fs::create_dir_all(&install).unwrap();
    fs::create_dir_all(root.join("home")).unwrap();
    let game = Game {
        id: format!("steam:{app_id}:{}", root.display()),
        source: GameSource::Steam,
        app_id: Some(app_id.into()),
        name: name.into(),
        install_dir: install.to_string_lossy().into(),
        prefix_dir: Some(prefix.to_string_lossy().into()),
        runtime: GameRuntime::Proton { version: None },
        cover_url: None,
        hero_url: None,
        size_bytes: None,
        last_played: None,
        dlss: DlssSummary::default(),
        launch_wrapper_installed: false,
        has_profile: false,
        has_known_settings: false,
    };
    let env = Env::for_home(&root.join("home"));
    Fx { _tmp: tmp, root, game, env }
}

fn find_file(fx: &Fx, suffix: &str) -> PathBuf {
    walkdir::WalkDir::new(fx.root.join("compatdata"))
        .into_iter()
        .flatten()
        .map(|e| e.into_path())
        .find(|p| p.to_string_lossy().ends_with(suffix))
        .unwrap_or_else(|| panic!("no fixture file ending in {suffix}"))
}

fn control(controls: &[Control], id: &str) -> Control {
    controls.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("no control {id}")).clone()
}

fn bak(p: &Path) -> PathBuf {
    backup::backup_path(p)
}

// ───────────────────────────── RDR2 (XML) ─────────────────────────────

#[test]
fn rdr2_read_set_preset_restore() {
    let f = fx("rdr2", "1174180", "Red Dead Redemption 2");
    let sys = find_file(&f, "Settings/system.xml");
    let orig = fs::read_to_string(&sys).unwrap();

    assert!(known::has_known_settings(Some("1174180"), "anything"));
    assert!(known::has_known_settings(None, "Red Dead Redemption 2"));
    assert!(!known::has_known_settings(Some("1"), "Some Other Game"));

    let cs = known::game_controls(&f.game, &f.env);
    assert!(cs.iter().all(|c| c.available), "{:?}", cs.iter().filter(|c| !c.available).map(|c| (&c.id, &c.unavailable_reason)).collect::<Vec<_>>());
    assert!(cs.iter().all(|c| c.apply_timing == crate::models::ApplyTiming::Restart));
    assert_eq!(control(&cs, "game.rdr2.vsync").value, json!(true));
    assert_eq!(control(&cs, "game.rdr2.texture").value, json!("ultra"));
    assert_eq!(control(&cs, "game.rdr2.particles").value, json!("medium"));
    assert_eq!(control(&cs, "game.rdr2.anisotropic").value, json!(4));
    assert_eq!(control(&cs, "game.rdr2.api").value, json!("vulkan"));
    assert_eq!(control(&cs, "game.rdr2.reflex").value, json!("on"));
    assert_eq!(control(&cs, "game.rdr2.motionBlur").value, json!(true));
    // "kSettingLevel_Custom" is not a standard option => value preserved + custom option offered.
    let water = control(&cs, "game.rdr2.waterRefraction");
    assert_eq!(water.value, json!("high"));

    // set a toggle: exactly the one attribute changes, backup is the pristine original.
    let c = known::set_setting(&f.game, &f.env, "game.rdr2.vsync", &json!(false)).unwrap();
    assert_eq!(c.value, json!(false));
    let after = fs::read_to_string(&sys).unwrap();
    assert_eq!(after, orig.replace("<vSync value=\"1\" />", "<vSync value=\"0\" />"));
    assert_eq!(fs::read_to_string(bak(&sys)).unwrap(), orig);

    // second write must not replace the original backup
    known::set_setting(&f.game, &f.env, "game.rdr2.texture", &json!("low")).unwrap();
    assert!(fs::read_to_string(&sys).unwrap().contains("<textureQuality>kSettingLevel_Low</textureQuality>"));
    assert_eq!(fs::read_to_string(bak(&sys)).unwrap(), orig);

    // validation
    assert!(known::set_setting(&f.game, &f.env, "game.rdr2.vsync", &json!("yes")).is_err());
    assert!(known::set_setting(&f.game, &f.env, "game.rdr2.texture", &json!("potato")).is_err());
    assert!(known::set_setting(&f.game, &f.env, "game.rdr2.nope", &json!(1)).is_err());

    // presets
    assert_eq!(known::preset_names(&f.game, &f.env), vec!["low", "medium", "high", "ultra"]);
    let cs = known::apply_preset(&f.game, &f.env, "medium").unwrap();
    assert_eq!(control(&cs, "game.rdr2.shadow").value, json!("medium"));
    assert_eq!(control(&cs, "game.rdr2.texture").value, json!("medium"));
    let txt = fs::read_to_string(&sys).unwrap();
    assert!(txt.contains("<anisotropicFiltering value=\"4\" />"), "preset must not touch non-preset keys");
    assert!(known::apply_preset(&f.game, &f.env, "bogus").is_err());

    // restore through the generic API
    let files = list_files(&f.game, &f.env);
    let file = files.iter().find(|x| x.path.ends_with("system.xml")).unwrap();
    assert!(file.known && file.has_backup && file.relevance == 100);
    restore(&f.game, &f.env, &file.id).unwrap();
    assert_eq!(fs::read_to_string(&sys).unwrap(), orig);
}

#[test]
fn rdr2_generic_entries_and_edit() {
    let f = fx("rdr2", "1174180", "Red Dead Redemption 2");
    let files = list_files(&f.game, &f.env);
    let sys: Vec<_> = files.iter().filter(|x| x.format == ConfigFormat::Xml).collect();
    assert_eq!(sys.len(), 1);
    assert_eq!(sys[0].display_path, "~/Documents/Rockstar Games/Red Dead Redemption 2/Settings/system.xml");
    let e = read(&f.game, &f.env, &sys[0].id).unwrap();
    let get = |s: &str, k: &str| e.iter().find(|x| x.section == s && x.key == k).unwrap().clone();
    assert_eq!(get("video", "screenWidth").value, "1280");
    assert_eq!(get("video", "screenWidth").value_type, "int");
    assert_eq!(get("graphics", "dlssSharpen").value_type, "float");
    assert_eq!(get("graphics", "hdr").value_type, "bool");
    assert_eq!(get("graphics", "textureQuality").value, "kSettingLevel_Ultra");
    assert_eq!(get("", "version").value, "37");
    let out = write(&f.game, &f.env, &sys[0].id, &[ConfigEdit { section: "video".into(), key: "screenWidth".into(), value: "1920".into() }]).unwrap();
    assert_eq!(out.iter().find(|x| x.key == "screenWidth" && x.section == "video").unwrap().value, "1920");
    // bad edit: unknown key must fail and leave the file alone
    let before = fs::read(&sys[0].path).unwrap();
    assert!(write(&f.game, &f.env, &sys[0].id, &[ConfigEdit { section: "video".into(), key: "nope".into(), value: "1".into() }]).is_err());
    assert_eq!(fs::read(&sys[0].path).unwrap(), before);
}

// ───────────────────────────── Rocket League (INI, CRLF) ─────────────────────────────

#[test]
fn rocket_league_ini_crlf_and_composite_resolution() {
    let f = fx("rocketleague", "252950", "Rocket League");
    let ini = find_file(&f, "TASystemSettings.ini");
    let orig = fs::read(&ini).unwrap();
    assert!(String::from_utf8_lossy(&orig).contains("\r\n"));

    let cs = known::game_controls(&f.game, &f.env);
    assert!(cs.iter().all(|c| c.available), "{:?}", cs.iter().filter(|c| !c.available).map(|c| (&c.id, &c.unavailable_reason)).collect::<Vec<_>>());
    assert_eq!(control(&cs, "game.rocketleague.resolution").value, json!("2560x1440"));
    assert_eq!(control(&cs, "game.rocketleague.fullscreen").value, json!(false));
    assert_eq!(control(&cs, "game.rocketleague.borderless").value, json!(true));
    assert_eq!(control(&cs, "game.rocketleague.anisotropy").value, json!(4));
    assert_eq!(control(&cs, "game.rocketleague.worldDetail").value, json!(0));

    known::set_setting(&f.game, &f.env, "game.rocketleague.resolution", &json!("1920x1080")).unwrap();
    known::set_setting(&f.game, &f.env, "game.rocketleague.vsync", &json!(true)).unwrap();
    let new = String::from_utf8(fs::read(&ini).unwrap()).unwrap();
    let old = String::from_utf8(orig.clone()).unwrap();
    // Same number of lines, CRLF everywhere, and exactly three lines differ.
    assert_eq!(new.matches("\r\n").count(), old.matches("\r\n").count());
    assert_eq!(new.matches('\n').count(), old.matches('\n').count());
    let diff: Vec<(&str, &str)> = old.split("\r\n").zip(new.split("\r\n")).filter(|(a, b)| a != b).collect();
    assert_eq!(diff, vec![("UseVsync=False", "UseVsync=True"), ("ResX=2560", "ResX=1920"), ("ResY=1440", "ResY=1080")]);
    assert!(new.contains("\r\nResX=1920\r\n") && new.contains("\r\nResY=1080\r\n") && new.contains("\r\nUseVsync=True\r\n"));
    // Other sections' ResX (SystemSettingsSplitScreen2 etc.) untouched.
    assert!(new.contains("\r\nResX=1280\r\nResY=720\r\n"));
    assert_eq!(fs::read(bak(&ini)).unwrap(), orig);

    let cs = known::game_controls(&f.game, &f.env);
    assert_eq!(control(&cs, "game.rocketleague.resolution").value, json!("1920x1080"));
    // A resolution not in the option list is still presented.
    known::set_setting(&f.game, &f.env, "game.rocketleague.resolution", &json!("2560x1440")).unwrap();
    known::set_setting(&f.game, &f.env, "game.rocketleague.vsync", &json!(false)).unwrap();
    assert_eq!(fs::read(&ini).unwrap(), orig, "reverting the edits restores the exact original bytes");
    // preset
    let cs = known::apply_preset(&f.game, &f.env, "performance").unwrap();
    assert_eq!(control(&cs, "game.rocketleague.worldDetail").value, json!(0));
    assert_eq!(control(&cs, "game.rocketleague.motionBlur").value, json!(false));
}

#[test]
fn rocket_league_native_location_fallback() {
    // Native Linux build: only ~/.local/share/Rocket League/TAGame/Config/Linux-TASystemSettings.ini
    let mut f = fx("", "252950", "Rocket League");
    f.game.prefix_dir = None;
    f.game.runtime = GameRuntime::Native;
    let dir = f.root.join("home/.local/share/Rocket League/TAGame/Config");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("Linux-TASystemSettings.ini"), "[SystemSettings]\nResX=1920\nResY=1080\nUseVsync=False\n").unwrap();
    let cs = known::game_controls(&f.game, &f.env);
    assert_eq!(control(&cs, "game.rocketleague.resolution").value, json!("1920x1080"));
    // Controls whose key isn't in this file are unavailable with a reason.
    let fs_ = control(&cs, "game.rocketleague.fullscreen");
    assert!(!fs_.available && fs_.unavailable_reason.is_some());
    // discovery finds the native file, flagged known
    let files = list_files(&f.game, &f.env);
    assert!(files.iter().any(|x| x.known && x.path.ends_with("Linux-TASystemSettings.ini")));
}

// ───────────────────────────── Trackmania (JSON) ─────────────────────────────

#[test]
fn trackmania_json_preserves_layout() {
    let f = fx("trackmania", "2225070", "Trackmania");
    let p = find_file(&f, "Config/Default.json");
    let orig = fs::read_to_string(&p).unwrap();
    let cs = known::game_controls(&f.game, &f.env);
    assert!(cs.iter().all(|c| c.available), "{:?}", cs.iter().filter(|c| !c.available).map(|c| (&c.id, &c.unavailable_reason)).collect::<Vec<_>>());
    assert_eq!(control(&cs, "game.trackmania.displayMode").value, json!("windowedfull"));
    assert_eq!(control(&cs, "game.trackmania.fullscreenSize").value, json!("2560x1440"));
    assert_eq!(control(&cs, "game.trackmania.windowSize").value, json!("1920x1080"));
    assert_eq!(control(&cs, "game.trackmania.maxFps").value, json!(200));
    assert_eq!(control(&cs, "game.trackmania.antialiasing").value, json!("8"));

    known::set_setting(&f.game, &f.env, "game.trackmania.maxFps", &json!(144)).unwrap();
    known::set_setting(&f.game, &f.env, "game.trackmania.fullscreenSize", &json!("1920x1080")).unwrap();
    known::set_setting(&f.game, &f.env, "game.trackmania.antialiasing", &json!("4")).unwrap();
    let new = fs::read_to_string(&p).unwrap();
    // "Display" comes first in the file, "DisplaySafe" later: only the first block changes.
    let expected = orig.replacen("\"MaxFps\" : 200", "\"MaxFps\" : 144", 1).replacen("\"ScreenSizeFS\" : \"2560 1440\"", "\"ScreenSizeFS\" : \"1920 1080\"", 1).replacen("\"Antialiasing\" : \"_8_samples\"", "\"Antialiasing\" : \"_4_samples\"", 1);
    assert_eq!(new, expected);
    assert!(serde_json::from_str::<serde_json::Value>(&new).is_ok());
    assert_eq!(fs::read_to_string(bak(&p)).unwrap(), orig);
    // out-of-range slider rejected
    assert!(known::set_setting(&f.game, &f.env, "game.trackmania.maxFps", &json!(100000)).is_err());
}

// ───────────────────────────── Farmer Was Replaced (key = value) ─────────────────────────────

#[test]
fn farmer_options_txt() {
    let f = fx("farmer", "2060160", "The Farmer Was Replaced");
    let p = find_file(&f, "options.txt");
    let orig = fs::read_to_string(&p).unwrap();
    let cs = known::game_controls(&f.game, &f.env);
    assert!(cs.iter().all(|c| c.available), "{:?}", cs.iter().filter(|c| !c.available).map(|c| (&c.id, &c.unavailable_reason)).collect::<Vec<_>>());
    assert_eq!(control(&cs, "game.farmer.frames").value, json!("full vsync"));
    assert_eq!(control(&cs, "game.farmer.resolution").value, json!("2560x1440"));
    assert_eq!(control(&cs, "game.farmer.musicVolume").value, json!(0.14));
    assert_eq!(control(&cs, "game.farmer.codeHighlights").value, json!(true));
    known::set_setting(&f.game, &f.env, "game.farmer.musicVolume", &json!(0.5)).unwrap();
    known::set_setting(&f.game, &f.env, "game.farmer.codeHighlights", &json!(false)).unwrap();
    known::set_setting(&f.game, &f.env, "game.farmer.frames", &json!("no vsync")).unwrap();
    let new = fs::read_to_string(&p).unwrap();
    assert_eq!(new, orig.replace("music volume = 0.14", "music volume = 0.5").replace("code highlights = enabled", "code highlights = disabled").replace("frames = full vsync", "frames = no vsync"));
    // generic discovery treats the .txt as INI-like
    let files = list_files(&f.game, &f.env);
    let o = files.iter().find(|x| x.path.ends_with("options.txt")).unwrap();
    assert_eq!(o.format, ConfigFormat::Ini);
}

// ───────────────────────────── Mini Motorways (UTF-16 JSON) ─────────────────────────────

#[test]
fn mini_motorways_utf16_roundtrip() {
    let f = fx("minimotorways", "1127500", "Mini Motorways");
    let p = find_file(&f, ".json");
    let orig = fs::read(&p).unwrap();
    assert_eq!(&orig[..4], b"{\0\"\0", "fixture is UTF-16LE without BOM");
    let cs = known::game_controls(&f.game, &f.env);
    assert!(cs.iter().all(|c| c.available), "{:?}", cs.iter().filter(|c| !c.available).map(|c| (&c.id, &c.unavailable_reason)).collect::<Vec<_>>());
    assert_eq!(control(&cs, "game.minimotorways.nightMode").value, json!(false));
    known::set_setting(&f.game, &f.env, "game.minimotorways.nightMode", &json!(true)).unwrap();
    let new = fs::read(&p).unwrap();
    let decode = |b: &[u8]| backup::decode(b).unwrap();
    assert_eq!(decode(&new).encoding, backup::Encoding::Utf16Le { bom: false });
    assert_eq!(decode(&new).text, decode(&orig).text.replace("\"NightMode\":false", "\"NightMode\":true"));
    assert_eq!(new.len(), orig.len() - 2, "false→true is one char shorter");
    assert_eq!(fs::read(bak(&p)).unwrap(), orig);
}

// ───────────────────────────── Unreal Engine generic ─────────────────────────────

#[test]
fn unreal_generic_descriptor() {
    let f = fx("unreal", "999999", "Some Random UE Game");
    let p = find_file(&f, "GameUserSettings.ini");
    let orig = fs::read_to_string(&p).unwrap();
    // static check can't know; file-aware check does
    assert!(!known::has_known_settings(Some("999999"), "Some Random UE Game"));
    assert!(known::has_known_settings_for(&f.game, &f.env));
    let cs = known::game_controls(&f.game, &f.env);
    assert!(cs.iter().all(|c| c.available), "{:?}", cs.iter().filter(|c| !c.available).map(|c| (&c.id, &c.unavailable_reason)).collect::<Vec<_>>());
    assert_eq!(control(&cs, "game.ue.resolution").value, json!("2560x1440"));
    assert_eq!(control(&cs, "game.ue.fullscreenMode").value, json!(1));
    assert_eq!(control(&cs, "game.ue.vsync").value, json!(false));
    assert_eq!(control(&cs, "game.ue.sg_shadows").value, json!(3));
    assert_eq!(control(&cs, "game.ue.resScale").value, json!(100));

    known::set_setting(&f.game, &f.env, "game.ue.resolution", &json!("1920x1080")).unwrap();
    known::set_setting(&f.game, &f.env, "game.ue.fullscreenMode", &json!(0)).unwrap();
    known::set_setting(&f.game, &f.env, "game.ue.fpsLimit", &json!(144)).unwrap();
    known::set_setting(&f.game, &f.env, "game.ue.vsync", &json!(true)).unwrap();
    let new = fs::read_to_string(&p).unwrap();
    let expected = orig
        .replace("ResolutionSizeX=2560", "ResolutionSizeX=1920")
        .replace("ResolutionSizeY=1440", "ResolutionSizeY=1080")
        .replace("FullscreenMode=1", "FullscreenMode=0")
        .replace("FrameRateLimit=0.000000", "FrameRateLimit=144.000000")
        .replace("bUseVSync=False", "bUseVSync=True");
    assert_eq!(new, expected);
    assert!(new.contains("LastConfirmedFullscreenMode=0") && new.contains("PreferredFullscreenMode=0"));
    assert_eq!(fs::read_to_string(bak(&p)).unwrap(), orig);

    // scalability preset touches all sg.* groups (not ResolutionQuality) and nothing else
    assert_eq!(known::preset_names(&f.game, &f.env), vec!["low", "medium", "high", "epic", "cinematic"]);
    known::apply_preset(&f.game, &f.env, "low").unwrap();
    let low = fs::read_to_string(&p).unwrap();
    assert!(low.contains("sg.ShadowQuality=0\r\n") && low.contains("sg.ShadingQuality=0\r\n"));
    assert!(low.contains("sg.ResolutionQuality=100.000000"));
    assert!(low.contains("; synthetic fixture mirroring"));
    // discovery ranks it top
    let files = list_files(&f.game, &f.env);
    assert!(files[0].path.ends_with("GameUserSettings.ini") && files[0].known && files[0].relevance == 100);
}

#[test]
fn unavailable_when_file_missing() {
    let f = fx("", "1174180", "Red Dead Redemption 2");
    let cs = known::game_controls(&f.game, &f.env);
    assert!(!cs.is_empty());
    for c in &cs {
        assert!(!c.available);
        assert_eq!(c.unavailable_reason.as_deref(), Some("Launch the game once to create its settings file"));
        assert_eq!(c.apply_timing, crate::models::ApplyTiming::Restart);
    }
    assert!(known::set_setting(&f.game, &f.env, "game.rdr2.vsync", &json!(true)).is_err());
    assert!(known::apply_preset(&f.game, &f.env, "low").is_err());
}

#[test]
fn unknown_game_has_no_controls() {
    let f = fx("", "42", "Totally Unknown Game");
    assert!(known::game_controls(&f.game, &f.env).is_empty());
    assert!(known::preset_names(&f.game, &f.env).is_empty());
}

#[test]
fn missing_key_marks_control_unavailable() {
    let f = fx("rdr2", "1174180", "Red Dead Redemption 2");
    let sys = find_file(&f, "Settings/system.xml");
    let s = fs::read_to_string(&sys).unwrap().replace("<motionBlur value=\"true\" />\r\n", "");
    fs::write(&sys, s).unwrap();
    let cs = known::game_controls(&f.game, &f.env);
    let mb = control(&cs, "game.rdr2.motionBlur");
    assert!(!mb.available && mb.unavailable_reason.is_some());
    assert!(control(&cs, "game.rdr2.vsync").available);
}

// ───────────────────────────── discovery ─────────────────────────────

#[test]
fn discovery_rules_and_file_id_validation() {
    let f = fx("rocketleague", "252950", "Rocket League");
    // install dir: config.ini found, huge/log/crash files skipped, noise dirs skipped
    let mut f = f;
    f.game.source = GameSource::Lutris; // shared prefix: only name-matching folders are searched
    let inst = PathBuf::from(&f.game.install_dir);
    fs::create_dir_all(inst.join("data/sub")).unwrap();
    fs::create_dir_all(inst.join("logs")).unwrap();
    fs::write(inst.join("config.ini"), "[Video]\nFullscreen=1\n").unwrap();
    fs::write(inst.join("data/sub/strings.json"), "{\"hello\": \"world\"}").unwrap();
    fs::write(inst.join("logs/settings.ini"), "[a]\nb=1\n").unwrap();
    fs::write(inst.join("crash_settings.ini"), "[a]\nb=1\n").unwrap();
    fs::write(inst.join("big_settings.ini"), format!("[a]\n{}", "k=1\n".repeat(700_000))).unwrap();
    fs::write(inst.join("binary.ini"), [0u8, 1, 2, 3, 0, 0, 9]).unwrap();
    fs::write(inst.join("notes.txt"), "this is some prose\nwithout structure\n").unwrap();
    fs::write(inst.join("settings.ini.nvctl-bak"), "[a]\nb=1\n").unwrap();
    // the other-game prefix folder must not match
    let user = locate::prefix_user_dir(&f.game).unwrap();
    fs::create_dir_all(user.join("Documents/Some Other Game")).unwrap();
    fs::write(user.join("Documents/Some Other Game/settings.ini"), "[a]\nb=1\n").unwrap();

    let files = list_files(&f.game, &f.env);
    let names: Vec<String> = files.iter().map(|x| x.display_path.clone()).collect();
    assert!(names.contains(&"(game folder)/config.ini".to_string()), "{names:?}");
    assert!(names.iter().any(|n| n.ends_with("TASystemSettings.ini")));
    for bad in ["logs/settings.ini", "crash_settings", "big_settings", "binary.ini", "notes.txt", ".nvctl-bak", "Some Other Game"] {
        assert!(!names.iter().any(|n| n.contains(bad)), "{bad} should be skipped: {names:?}");
    }
    // sorted: known first
    assert!(files[0].known);
    // ids resolve for this game, and are rejected for another game
    let id = files[0].id.clone();
    assert!(read(&f.game, &f.env, &id).is_ok());
    let other = fx("", "7", "Other");
    assert!(read(&other.game, &other.env, &id).is_err());
    assert!(read(&f.game, &f.env, "../../etc/passwd").is_err());
    assert!(write(&f.game, &f.env, "deadbeefdeadbeef", &[]).is_err());
    // restore without backup
    let cfg = files.iter().find(|x| x.path.ends_with("config.ini")).unwrap();
    assert!(!cfg.has_backup);
    assert!(restore(&f.game, &f.env, &cfg.id).is_err());
    write(&f.game, &f.env, &cfg.id, &[ConfigEdit { section: "Video".into(), key: "Fullscreen".into(), value: "0".into() }]).unwrap();
    assert!(list_files(&f.game, &f.env).iter().find(|x| x.path.ends_with("config.ini")).unwrap().has_backup);
    restore(&f.game, &f.env, &cfg.id).unwrap();
    assert_eq!(fs::read_to_string(inst.join("config.ini")).unwrap(), "[Video]\nFullscreen=1\n");
}

#[test]
fn discovery_native_unity_and_config_dirs() {
    let mut f = fx("", "5", "Cool Game");
    f.game.prefix_dir = None;
    f.game.runtime = GameRuntime::Native;
    let h = f.root.join("home");
    fs::create_dir_all(h.join(".config/unity3d/Studio/Cool Game")).unwrap();
    fs::write(h.join(".config/unity3d/Studio/Cool Game/prefs"), "<unity_prefs version_major=\"1\" version_minor=\"1\">\n  <pref name=\"Screenmanager Resolution Width\" type=\"int\">1920</pref>\n  <pref name=\"UnityGraphicsQuality\" type=\"int\">2</pref>\n</unity_prefs>").unwrap();
    fs::create_dir_all(h.join(".config/CoolGame")).unwrap();
    fs::write(h.join(".config/CoolGame/settings.conf"), "fullscreen=true\nvsync=false\n").unwrap();
    fs::create_dir_all(h.join(".local/share/Cool Game/save")).unwrap();
    fs::write(h.join(".local/share/Cool Game/save/slot.json"), "{\"a\": 1}").unwrap();
    fs::create_dir_all(h.join(".config/unrelated")).unwrap();
    fs::write(h.join(".config/unrelated/settings.ini"), "[a]\nb=1\n").unwrap();
    let files = list_files(&f.game, &f.env);
    let names: Vec<_> = files.iter().map(|x| x.display_path.clone()).collect();
    assert!(names.iter().any(|n| n.ends_with("unity3d/Studio/Cool Game/prefs")), "{names:?}");
    assert!(names.iter().any(|n| n.ends_with("CoolGame/settings.conf")), "{names:?}");
    assert!(!names.iter().any(|n| n.contains("unrelated")), "{names:?}");
    let prefs = files.iter().find(|x| x.path.ends_with("/prefs")).unwrap();
    assert_eq!(prefs.format, ConfigFormat::Xml);
    let e = read(&f.game, &f.env, &prefs.id).unwrap();
    let w = e.iter().find(|x| x.key == "Screenmanager Resolution Width").unwrap();
    assert_eq!(w.value, "1920");
    let conf = files.iter().find(|x| x.path.ends_with("settings.conf")).unwrap();
    assert_eq!(conf.format, ConfigFormat::Ini);
}

#[test]
fn write_refuses_unparseable_file_and_keeps_original() {
    let f = fx("", "9", "Broken Game");
    let inst = PathBuf::from(&f.game.install_dir);
    fs::write(inst.join("settings.json"), "{\"a\": 1}").unwrap();
    let files = list_files(&f.game, &f.env);
    let id = files[0].id.clone();
    // now the game rewrites it as garbage between our read and write
    fs::write(inst.join("settings.json"), "{\"a\": ").unwrap();
    let r = write(&f.game, &f.env, &id, &[ConfigEdit { section: "".into(), key: "a".into(), value: "2".into() }]);
    assert!(r.is_err());
    assert_eq!(fs::read_to_string(inst.join("settings.json")).unwrap(), "{\"a\": ");
    assert!(!bak(&inst.join("settings.json")).exists(), "no backup/write for a refused edit");
}

/// Read-only smoke test against this machine's real Steam library
/// (`cargo test -- --ignored real_machine --nocapture`). Never writes.
#[test]
#[ignore]
fn real_machine_smoke() {
    let env = Env::real();
    let steam = env.data_dir.join("Steam/steamapps");
    for (app, name, dir) in [
        ("1174180", "Red Dead Redemption 2", "Red Dead Redemption 2"),
        ("252950", "Rocket League", "rocketleague"),
        ("2225070", "Trackmania", "Trackmania"),
        ("2060160", "The Farmer Was Replaced", "The Farmer Was Replaced"),
        ("1127500", "Mini Motorways", "Mini Motorways"),
        ("3769130", "Keep on Mining!", "Keep on Mining!"),
    ] {
        let mut f = fx("", app, name);
        f.game.install_dir = steam.join("common").join(dir).to_string_lossy().into();
        f.game.prefix_dir = Some(steam.join("compatdata").join(app).to_string_lossy().into());
        f.env = env.clone();
        let t = std::time::Instant::now();
        let files = list_files(&f.game, &f.env);
        println!("== {name}: {} files in {:?}", files.len(), t.elapsed());
        for x in files.iter().take(8) {
            println!("   [{:3}] {}{} {:?} {}", x.relevance, if x.known { "*" } else { " " }, x.display_path, x.format, x.size_bytes);
        }
        let cs = known::game_controls(&f.game, &f.env);
        let avail = cs.iter().filter(|c| c.available).count();
        println!("   controls: {avail}/{} available", cs.len());
        for c in cs.iter().filter(|c| !c.available).take(5) {
            println!("   - unavailable {}: {:?}", c.id, c.unavailable_reason);
        }
        for c in cs.iter().filter(|c| c.available).take(4) {
            println!("   - {} = {}", c.id, c.value);
        }
    }
}
