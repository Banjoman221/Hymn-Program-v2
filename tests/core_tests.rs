use hymnos::config::{
    AppSettings, ConfigError, MAX_CONFIG_BYTES, load_settings_from, parse_absolute_env_dir,
    validate_settings, write_settings_to,
};
use hymnos::hymns::{
    DEFAULT_HYMNLIST_CSV, Hymn, HymnLoadError, MAX_HYMNS, MAX_TITLE_CHARS, SlideContent,
    load_hymns_from_path, parse_entry, parse_hymns_from_bytes,
};
use hymnos::media::{
    DEFAULT_BACKGROUND_PNG, MediaError, decode_image_bytes, load_image_from_path,
};
use hymnos::monitors::{MonitorInfo, default_monitor_name, resolve_monitor};
use hymnos::state::{CoreState, slide_typography};
use serde_json::json;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

#[test]
fn config_recovers_from_corrupt_json_and_validates_types() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("HymnOS").join("Setting.json");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "{not valid json").unwrap();

    let defaults = AppSettings::defaults(dir.path(), "HDMI-1".to_string());
    let loaded = load_settings_from(&target, None, dir.path(), &defaults);
    assert_eq!(loaded, defaults);

    let bad_raw = json!({
        "background": 12345,
        "monitor": "DP-1\0evil",
        "csvFile": "/valid/hymns.csv",
        "powerpoint": null,
        "darkmode": "yes"
    });
    let validated = validate_settings(&bad_raw, &defaults);
    assert_eq!(validated.background, defaults.background);
    assert_eq!(validated.monitor, defaults.monitor);
    assert_eq!(validated.csv_file, "/valid/hymns.csv");
    assert_eq!(validated.powerpoint, defaults.powerpoint);
}

#[test]
fn config_atomic_write_permissions_and_rejects_oversized() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("HymnOS").join("Setting.json");
    let defaults = AppSettings::defaults(dir.path(), "DP-1".to_string());

    let mut custom = defaults.clone();
    custom.monitor = "HDMI-2".to_string();
    let saved = write_settings_to(&target, &custom, &defaults).unwrap();
    assert_eq!(saved.monitor, "HDMI-2");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let file_mode = fs::metadata(&target).unwrap().permissions().mode() & 0o777;
        let dir_mode = fs::metadata(target.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(file_mode, 0o600);
        assert_eq!(dir_mode, 0o700);
    }

    // Oversized settings file falls back cleanly to defaults.
    fs::write(&target, vec![b' '; (MAX_CONFIG_BYTES + 64) as usize]).unwrap();
    let fallback = load_settings_from(&target, None, dir.path(), &defaults);
    assert_eq!(fallback, defaults);
}

#[cfg(unix)]
#[test]
fn config_refuses_symlinks() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let real_file = dir.path().join("real.json");
    fs::write(&real_file, "{}").unwrap();
    let link_target = dir.path().join("Setting.json");
    symlink(&real_file, &link_target).unwrap();

    let defaults = AppSettings::defaults(dir.path(), "DP-1".to_string());
    let err = write_settings_to(&link_target, &defaults, &defaults).unwrap_err();
    assert!(matches!(err, ConfigError::UnsafePath(_)));
}

#[test]
fn config_legacy_migration_keeps_paths_inside_app_root() {
    let dir = TempDir::new().unwrap();
    let app_root = dir.path().join("app");
    let outside = dir.path().join("outside.png");
    fs::create_dir_all(app_root.join("backend")).unwrap();
    fs::create_dir_all(app_root.join("resources")).unwrap();
    let inside_bg = app_root.join("resources").join("custom.png");
    fs::write(&inside_bg, b"png").unwrap();
    fs::write(&outside, b"png").unwrap();

    let legacy = app_root.join("backend").join("Setting.json");
    let legacy_json = json!({
        "background": inside_bg.to_string_lossy(),
        "csvFile": outside.to_string_lossy(),
        "monitor": "HDMI-2",
        "darkmode": true
    });
    fs::write(&legacy, serde_json::to_string(&legacy_json).unwrap()).unwrap();

    let target = dir.path().join("user_cfg").join("Setting.json");
    let defaults = AppSettings::defaults(&app_root, "DP-1".to_string());
    let migrated = load_settings_from(&target, Some(&legacy), &app_root, &defaults);

    assert_eq!(migrated.background, inside_bg.to_string_lossy());
    // Outside path was reset to default during legacy migration.
    assert_eq!(migrated.csv_file, defaults.csv_file);
    assert_eq!(migrated.monitor, "HDMI-2");
}

#[test]
fn hymns_csv_parsing_handles_bom_blank_rows_html_and_parens() {
    let raw = "\u{FEFF}\n<b>Amazing Grace (Part 1)</b>\n   \n\"Peace, Perfect Peace\"\n";
    let hymns = parse_hymns_from_bytes(raw.as_bytes()).unwrap();
    assert_eq!(hymns.len(), 2);
    assert_eq!(hymns[0].number, 1);
    assert_eq!(hymns[0].title, "<B>AMAZING GRACE (PART 1)</B>");
    assert_eq!(hymns[1].title, "PEACE, PERFECT PEACE");

    let displayed = hymns[0].display();
    let (num, title) = parse_entry(&displayed);
    assert_eq!(num, "1");
    assert_eq!(title, " <B>AMAZING GRACE (PART 1)</B>");

    // Bundled default CSV parses cleanly.
    let bundled = parse_hymns_from_bytes(DEFAULT_HYMNLIST_CSV).unwrap();
    assert!(bundled.len() > 400);
}

#[test]
fn hymns_enforces_row_count_and_title_length_limits() {
    // Oversized title is cleanly bounded to MAX_TITLE_CHARS
    let long_title = "A".repeat(MAX_TITLE_CHARS + 100);
    let parsed = parse_hymns_from_bytes(long_title.as_bytes()).unwrap();
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].title.chars().count(), MAX_TITLE_CHARS);

    // Exceeding MAX_HYMNS is rejected
    let too_many = "Hymn\n".repeat(MAX_HYMNS + 1);
    let err = parse_hymns_from_bytes(too_many.as_bytes()).unwrap_err();
    assert!(matches!(err, HymnLoadError::TooManyRows(MAX_HYMNS)));
}

#[test]
fn env_config_dir_rejects_relative_and_nul_paths() {
    assert_eq!(parse_absolute_env_dir(None), None);
    assert_eq!(parse_absolute_env_dir(Some("")), None);
    assert_eq!(parse_absolute_env_dir(Some("relative/path")), None);
    assert_eq!(parse_absolute_env_dir(Some("./config")), None);
    assert_eq!(parse_absolute_env_dir(Some("/tmp/bad\0dir")), None);
    #[cfg(unix)]
    assert_eq!(
        parse_absolute_env_dir(Some("/tmp/valid-config")),
        Some(std::path::PathBuf::from("/tmp/valid-config"))
    );
}

#[cfg(unix)]
#[test]
fn hymns_and_media_refuse_symlinks() {
    use std::os::unix::fs::symlink;

    let dir = TempDir::new().unwrap();
    let real_csv = dir.path().join("real.csv");
    fs::write(&real_csv, "Amazing Grace\n").unwrap();
    let link_csv = dir.path().join("link.csv");
    symlink(&real_csv, &link_csv).unwrap();
    assert!(matches!(
        load_hymns_from_path(&link_csv),
        Err(HymnLoadError::UnsafePath(_))
    ));

    let real_img = dir.path().join("real.png");
    fs::write(&real_img, DEFAULT_BACKGROUND_PNG).unwrap();
    let link_img = dir.path().join("link.png");
    symlink(&real_img, &link_img).unwrap();
    assert!(matches!(
        load_image_from_path(&link_img),
        Err(MediaError::UnsafePath(_))
    ));
}

#[test]
fn media_decodes_bundled_png_and_rejects_disallowed_formats() {
    let decoded = decode_image_bytes(DEFAULT_BACKGROUND_PNG).unwrap();
    assert!(decoded.width > 0 && decoded.height > 0);
    assert_eq!(
        decoded.rgba.len(),
        (decoded.width as usize) * (decoded.height as usize) * 4
    );

    // GIF header should be rejected by allowlist (only PNG, JPEG, BMP permitted).
    let fake_gif = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;";
    let err = decode_image_bytes(fake_gif).unwrap_err();
    assert!(matches!(err, MediaError::UnsupportedFormat));
}

#[test]
fn monitor_resolution_and_typography_match_python_behavior() {
    let mons = vec![
        MonitorInfo {
            name: "eDP-1".into(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            is_primary: true,
        },
        MonitorInfo {
            name: "HDMI-1".into(),
            x: 1920,
            y: 0,
            width: 1280,
            height: 720,
            is_primary: false,
        },
    ];
    assert_eq!(default_monitor_name(&mons), "HDMI-1");
    assert_eq!(resolve_monitor(&mons, "eDP-1").width, 1920);
    assert_eq!(resolve_monitor(&mons, "MISSING").name, "HDMI-1");
    assert_eq!(resolve_monitor(&[], "").width, 1920);

    let short = slide_typography("SHORT TITLE", 1920.0);
    assert_eq!(short.title_size, 230.0);
    assert_eq!(short.number_size, 275.0);
    assert_eq!(short.top_margin, 40.0);

    let long = slide_typography("THIS IS A VERY LONG HYMN TITLE OVER 25 CHARS", 1920.0);
    assert_eq!(long.title_size, 200.0);
}

#[test]
fn state_machine_search_queue_and_navigation() {
    let defaults = AppSettings::defaults(Path::new("/app"), "HDMI-1".into());
    let hymns = vec![
        Hymn {
            number: 1,
            title: "AMAZING GRACE".into(),
        },
        Hymn {
            number: 2,
            title: "HOW GREAT THOU ART".into(),
        },
        Hymn {
            number: 3,
            title: "BLESSED ASSURANCE".into(),
        },
    ];
    let mut state = CoreState::new(defaults, hymns, vec![]);

    // Search auto-previews first match
    state.set_search_query("grace".into());
    assert_eq!(state.filtered_indices, vec![0]);
    assert_eq!(
        state.preview,
        Some(SlideContent {
            title: "AMAZING GRACE".into(),
            label: "1".into()
        })
    );
    state.add_to_queue().unwrap();

    // Select another hymn and add it too
    state.set_search_query(String::new());
    state.select_hymn(1);
    state.add_to_queue().unwrap();
    state.select_hymn(2);
    state.add_to_queue().unwrap();
    assert_eq!(state.queue.len(), 3);

    // Start plays queue[0], Next advances to queue[1]
    let first = state.start_presentation().unwrap();
    assert_eq!(first.title, "AMAZING GRACE");
    assert_eq!(state.queue_index, Some(0));

    let second = state.next_in_queue().unwrap();
    assert_eq!(second.title, "HOW GREAT THOU ART");
    assert_eq!(state.queue_index, Some(1));

    // Removing item before active index shifts queue_index down without closing slide
    assert!(!state.remove_from_queue(0));
    assert_eq!(state.queue_index, Some(0));
    assert_eq!(state.queue.len(), 2);

    // Removing active item closes slide
    assert!(state.remove_from_queue(0));
    assert_eq!(state.queue_index, None);
    assert!(!state.is_presenting());

    // Special pages set preview & active slide
    let fp = state.show_special_page(SlideContent::fp_top_song());
    assert_eq!(fp.title, "Heaven's Jubilee");
    assert!(state.is_presenting());

    // Inline add and queue reordering preserve active queue_index
    state.clear_queue();
    state.add_hymn_to_queue(0);
    state.add_hymn_to_queue(1);
    state.add_hymn_to_queue(2);
    state.play_queue_index(1);
    assert_eq!(state.queue[1].title, "HOW GREAT THOU ART");

    state.move_queue_item_up(1);
    assert_eq!(state.queue[0].title, "HOW GREAT THOU ART");
    assert_eq!(state.queue_index, Some(0));

    state.move_queue_item_down(0);
    assert_eq!(state.queue[1].title, "HOW GREAT THOU ART");
    assert_eq!(state.queue_index, Some(1));
}
