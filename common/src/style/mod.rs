//! The UI look shared by the WinGameRust programs: one style (WinRust's other styles, saved looks and per-program looks
//! are gone), the user's colours, bar settings, fonts and menus. Programs repaint at once on the broadcast `broadcast` sends (`msg()`).
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows_sys::Win32::UI::WindowsAndMessaging::{HWND_BROADCAST, PostMessageW, RegisterWindowMessageW};

mod aurora;
mod backdrop;
mod bar;
mod cache;
mod corners;
mod dwm;
mod font_probe;
mod fonts;
mod glass;
mod menus;
mod palette;
mod storage;

pub use aurora::{argb, argb_u8, aurora_pixels, colorref_to_rgb};
pub use backdrop::set_glass;
pub use bar::{
    AUTOHIDES, AutoHide, BAR_SIZES, ICON_SIZES, OPACITIES, SIDES, Side, align_left,
    alttab_per_monitor, autohide, autohide_mode, bar_opacity, bar_size, floating, icon_size,
    reset_all, reset_side, set_align_left, set_alttab_per_monitor, set_autohide_mode, set_bar_opacity, set_bar_size,
    set_floating, set_icon_size, set_side, set_start_left, set_tray_all, side, start_left,
    tray_all, try_set_align_left, try_set_autohide_mode, try_set_bar_opacity, try_set_bar_size,
    try_set_icon_size, try_set_side, try_set_start_left,
};
pub use corners::{CORNERS, Corners, corners, try_set_corners};
pub use dwm::{dark_title_bar_attr, set_dark_title_bar};
pub use font_probe::icon_face_for;
pub use fonts::{
    custom_ui_font, icon_face, load_private_fonts, mac_face, sans_face,
    set_custom_ui_font, system_font_substitute, ui_face, ui_face_for,
};
pub use glass::{
    DOCK_HEIGHTS, DOCK_ICONS, GLASS_DEFAULT, GlassCfg, START_LINKS, START_LINKS_DEFAULT,
    dock_apps, dock_seen, dock_side, dock_sizes, glass_cfg, glass_file, glass_text, mac_light,
    nearest_size, parse_glass, save_glass, set_dock_apps, set_dock_seen, start_links, welcome_due,
    welcome_due_of, welcome_file, welcome_seen,
};
pub use menus::{
    MENU_CORNER_D, MENU_GLYPH_PX, MENU_HOVER_R, MENU_ICON_PX, MENU_ICON_SLOT, MENU_INNER_PAD,
    MENU_OUTER_MARGIN, MENU_RIGHT_SLOT, MENU_ROW_H, MENU_SEP_H, MENU_SEP_INSET, MenuMetrics,
    high_contrast, menu_metrics, menu_metrics_for, menus, set_menu_theme, uxtheme_mode,
};
pub use palette::{
    BAD, COLOR_NAMES, GOOD, PAL, Pal, WARN, card, custom_colors, icon_ink, mix, on_accent, pal,
    reset_custom, rgb, set_custom_color, try_reset_custom, try_set_custom_color,
};
pub use storage::{SHARED_FILES, data_dir, data_file, is_writable, write_atomic_bytes};

use bar::invalidate_all as invalidate_bar;
use cache::{Cached, CachedU8, Flag, now_ms};
use corners::{invalidate_corners, square_with};
use fonts::invalidate_fonts;
use glass::invalidate_glass;
use palette::invalidate_colors;
#[cfg(test)]
use palette::{colors_text, parse_colors};
pub use storage::read_or_missing;
pub(crate) use storage::{read_file, write_atomic, write_file};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    Normal,
}

pub const ALL: [Style; 1] = [Style::Normal];

impl Style {
    pub fn name(self) -> &'static str {
        "normal"
    }
    /// The name the user sees.
    pub fn title(self) -> &'static str {
        crate::t!("Обычный", "Normal", ar: "عادي", ja: "通常", pt: "Normal", zh: "正常", es: "Normal", tw: "標準", ko: "기본", uk: "Звичайний", de: "Normal", pl: "Zwykły")
    }
    /// WinGameRust has one look. Any name (one of WinRust's styles left in style.txt, a hand edit, no file yet) is it.
    pub fn parse(_s: &str) -> Style {
        Style::Normal
    }
    /// Square corners everywhere: the user's choice, else the style's own (round).
    pub fn square(self) -> bool {
        square_with(self, corners())
    }
}

/// Re-read every cached value on the next call (invoked when another program broadcasts a look change).
pub fn reload() {
    crate::reload_lang(); // the same broadcast also announces a language switch
    invalidate_bar();
    invalidate_glass();
    invalidate_colors();
    invalidate_fonts();
    invalidate_corners();
}

/// The style every program shows.
pub fn style() -> Style {
    Style::Normal
}

/// Notify windows after the effective look changes.
pub fn broadcast() {
    crate::terminal::sync();
    unsafe { PostMessageW(HWND_BROADCAST, msg(), 0, 0) };
}

/// The broadcast message a window gets when the style changed: call `reload()` and repaint.
pub fn msg() -> u32 {
    static M: AtomicU32 = AtomicU32::new(0);
    match M.load(Relaxed) {
        0 => {
            let n: Vec<u16> = "WinRustStyleChanged\0".encode_utf16().collect();
            let m = unsafe { RegisterWindowMessageW(n.as_ptr()) };
            M.store(m, Relaxed);
            m
        }
        m => m,
    }
}

/// The message that opens the bar's settings window, for WinRust Settings (#2177). 0 when Windows gave none.
pub fn bar_settings_msg() -> u32 {
    static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *M.get_or_init(|| unsafe { RegisterWindowMessageW("WinRustBarSettings\0".encode_utf16().collect::<Vec<u16>>().as_ptr()) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::bar::valid_icon_size;
    use std::io;
    use super::fonts::{message_face, parse_font_substitute, set_custom_ui_font_in};
    use super::storage::{is_writable_in, keep_tmp_on_replace_error, split_atomic_target, write_file_in};
    use std::path::Path;

    #[test]
    fn icons_have_a_colour_of_their_own() {
        let c = parse_colors("text=FF0000;icon=00FF00");
        assert_eq!((c[5], c[7]), (rgb(255, 0, 0), rgb(0, 255, 0)));
        assert_eq!(colors_text(&c, ";"), "text=FF0000;icon=00FF00;");
        assert_eq!(parse_colors("text=FF0000")[7], u32::MAX); // a look saved before this: its icons still follow the text
    }

    #[test]
    fn starts_links_and_recent_apps_are_kept_in_the_settings_file() {
        let on: Vec<&str> = start_links(GLASS_DEFAULT.links).into_iter().map(|i| START_LINKS[i].2).collect();
        assert_eq!(on, ["File Explorer", "Downloads", "Documents", "Settings", "Microsoft Store", "Installed apps", "Terminal", "Task Manager"]);
        // a file from before these settings existed has them as a new install does
        let old = parse_glass("liquid=0\nappearance=1\n");
        assert_eq!((old.recent, old.links, old.store), (6, START_LINKS_DEFAULT, false));
        let mine = GlassCfg { recent: 8, links: 0b101, store: true, ..GLASS_DEFAULT };
        assert_eq!(parse_glass(&glass_text(&mine)), mine);
        // a bit past the table is dropped, the list switched off stays off
        assert_eq!(parse_glass("links=4294967295\n").links, (1 << START_LINKS.len()) - 1);
        assert_eq!(parse_glass("links=0\nrecent=99\n").links, 0);
        assert_eq!(parse_glass("recent=99\n").recent, 12);
        // the glass looks behind itself every other second unless told otherwise; never less often than every ten
        assert_eq!((old.look, parse_glass("look=0\n").look, parse_glass("look=1\n").look, parse_glass("look=60\n").look), (2, 0, 1, 10));
        assert_eq!(parse_glass(&glass_text(&GlassCfg { look: 5, ..GLASS_DEFAULT })).look, 5);
        // the most opened apps fill Start's grid unless switched off
        assert!(old.mostused && !parse_glass(&glass_text(&GlassCfg { mostused: false, ..GLASS_DEFAULT })).mostused);
        // the on-screen keyboard button defaults to Auto (0) and clamps out-of-range values to Never (2)
        assert_eq!((old.kbd, parse_glass("kbd=1\n").kbd, parse_glass("kbd=99\n").kbd), (0, 1, 2));
        assert_eq!(parse_glass(&glass_text(&GlassCfg { kbd: 2, ..GLASS_DEFAULT })).kbd, 2);
    }


    #[test]
    fn every_style_name_is_the_one_style() {
        for name in ["normal", "", "oxid", "macos", "caelestia", "win98", "neon", " Tiling\r\n"] {
            assert_eq!(Style::parse(name), Style::Normal, "{name:?}");
        }
        assert_eq!(Style::Normal.name(), "normal");
    }

    #[test]
    fn side_parses_and_defaults_to_bottom() {
        assert_eq!(Side::parse(" Left
"), Side::Left);
        assert_eq!(Side::parse("right"), Side::Right);
        assert_eq!(Side::parse("TOP"), Side::Top);
        assert_eq!(Side::Top.name(), "top");
        assert_eq!(Side::parse(""), Side::Bottom);
        assert_eq!(Side::parse("unknown"), Side::Bottom);
    }

    #[test]
    fn icon_size_accepts_menu_choices_only() {
        assert_eq!(valid_icon_size(50), Some(50));
        assert_eq!(valid_icon_size(60), Some(60));
        assert_eq!(valid_icon_size(100), Some(100));
        assert_eq!(valid_icon_size(55), None);
        assert_eq!(valid_icon_size(0), None);
    }

    #[test]
    fn shared_files_and_option_tables_are_complete() {
        let mut seen = std::collections::HashSet::new();
        for &name in SHARED_FILES {
            assert!(seen.insert(name), "duplicate shared file {name}");
        }
        for required in ["icons.txt", "windows-looks.txt", "tray-all.txt", "alttab-monitor.txt", "style.txt", "colors.txt", "ui-font.txt"] {
            assert!(seen.contains(required), "missing shared file {required}");
        }
        assert!(ICON_SIZES.iter().all(|&v| valid_icon_size(v) == Some(v)));
        assert!(OPACITIES.iter().all(|&v| v <= 100));
        assert_eq!(SIDES.len(), 4);
        assert_eq!(AUTOHIDES.len(), 3);
    }

    #[test]
    fn cached_flag_and_u8_round_trip_invalidate_and_propagate_errors() {
        let dir = std::env::temp_dir().join(format!("winrust-style-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let flag = Flag::new("test-flag.txt");
        assert!(!flag.get_in(Some(&dir), || false));
        flag.set_in(Some(&dir), true).unwrap();
        assert!(flag.get_in(Some(&dir), || false));
        // Disk edit is cached until invalidated.
        std::fs::write(dir.join("test-flag.txt"), "0").unwrap();
        assert!(flag.get_in(Some(&dir), || false));
        flag.invalidate();
        assert!(!flag.get_in(Some(&dir), || false));
        // Missing root propagates error and leaves cached state untouched.
        assert!(flag.set_in(None, true).is_err());
        assert!(!flag.get_in(Some(&dir), || false));

        let num = CachedU8::new("test-num.txt", 60);
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 60);
        num.set_in(Some(&dir), 80, "80").unwrap();
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 80);
        std::fs::write(dir.join("test-num.txt"), "90").unwrap();
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 80);
        num.invalidate();
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 90);
        assert!(num.set_in(None, 50, "50").is_err());
        assert_eq!(num.get_in(Some(&dir), |s| s.and_then(|v| v.trim().parse().ok()).unwrap_or(60)), 90);

        assert!(is_writable_in(Some(&dir), "new-file.txt"));
        assert!(is_writable_in(Some(&dir), "test-flag.txt"));
        assert!(!is_writable_in(None, "test-flag.txt"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn message_face_reads_horizontal_logfont_names_up_to_the_first_nul() {
        let face = |s: &str| message_face(&s.encode_utf16().collect::<Vec<_>>());
        assert_eq!(face("DejaVu Sans Mono\0old name").as_deref(), Some("DejaVu Sans Mono"));
        assert_eq!(face("微软雅黑").as_deref(), Some("微软雅黑"));
        assert_eq!(face("@微软雅黑"), None);
        assert_eq!(face(" \0stale"), None);
        assert_eq!(message_face(&[0xd800, 0]), None);
    }

    #[test]
    fn parse_font_substitute_handles_custom_names_and_defaults() {
        assert_eq!(parse_font_substitute(""), None);
        assert_eq!(parse_font_substitute("   "), None);
        assert_eq!(parse_font_substitute("Segoe UI"), None);
        assert_eq!(parse_font_substitute("segoe ui,0"), None);
        assert_eq!(parse_font_substitute("Pacifico"), Some("Pacifico"));
        assert_eq!(parse_font_substitute("  JetBrains Mono, 0 "), Some("JetBrains Mono"));
    }

    #[test]
    fn a_font_change_leaves_an_unreadable_glass_file_alone() {
        let dir = std::env::temp_dir().join(format!("winrust-style-glass-unreadable-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let other = b"\xff\xfel\0"; // UTF-16
        std::fs::write(dir.join("glass.txt"), other).unwrap();
        let (font_cache, glass_cache) = (Cached::new("ui-font.txt", None), Cached::new("glass.txt", GLASS_DEFAULT));
        let res = set_custom_ui_font_in(Some(&dir), &font_cache, &glass_cache, "JetBrains Mono");
        let (left, font) = (std::fs::read(dir.join("glass.txt")).unwrap(), std::fs::read_to_string(dir.join("ui-font.txt")));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(left, other);
        assert!(res.is_ok());
        assert_eq!(font.unwrap(), "JetBrains Mono");
    }

    #[test]
    fn cached_and_custom_ui_font_sync_glass_and_leave_no_temp_files() {
        let dir = std::env::temp_dir().join(format!("winrust-style-font-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let font_cache = Cached::new("ui-font.txt", None);
        let glass_cache = Cached::new("glass.txt", GLASS_DEFAULT);

        set_custom_ui_font_in(Some(&dir), &font_cache, &glass_cache, "JetBrains Mono").unwrap();
        assert_eq!(font_cache.get_in(Some(&dir), |t| t.and_then(|s| parse_font_substitute(s).map(str::to_string))).as_deref(), Some("JetBrains Mono"));
        assert_eq!(glass_cache.get_in(Some(&dir), |t| parse_glass(t.unwrap_or_default())).font, 3);
        assert_eq!(std::fs::read_to_string(dir.join("ui-font.txt")).unwrap(), "JetBrains Mono");

        // Disk change is cached until invalidated.
        std::fs::write(dir.join("ui-font.txt"), "Fira Code").unwrap();
        assert_eq!(font_cache.get_in(Some(&dir), |t| t.and_then(|s| parse_font_substitute(s).map(str::to_string))).as_deref(), Some("JetBrains Mono"));
        font_cache.invalidate();
        assert_eq!(font_cache.get_in(Some(&dir), |t| t.and_then(|s| parse_font_substitute(s).map(str::to_string))).as_deref(), Some("Fira Code"));

        // Clearing removes ui-font.txt and resets glass.txt font 3 -> 0.
        set_custom_ui_font_in(Some(&dir), &font_cache, &glass_cache, "").unwrap();
        assert!(!dir.join("ui-font.txt").exists());
        assert_eq!(font_cache.get_in(Some(&dir), |t| t.and_then(|s| parse_font_substitute(s).map(str::to_string))), None);
        assert_eq!(glass_cache.get_in(Some(&dir), |t| parse_glass(t.unwrap_or_default())).font, 0);

        // Clearing when glass.txt already chose another built-in font (e.g. 1) keeps it intact.
        let mut custom_g = GLASS_DEFAULT;
        custom_g.font = 1;
        write_file_in(Some(&dir), "glass.txt", &glass_text(&custom_g)).unwrap();
        glass_cache.invalidate();
        write_file_in(Some(&dir), "ui-font.txt", "Inter").unwrap();
        set_custom_ui_font_in(Some(&dir), &font_cache, &glass_cache, "").unwrap();
        assert!(!dir.join("ui-font.txt").exists());
        assert_eq!(glass_cache.get_in(Some(&dir), |t| parse_glass(t.unwrap_or_default())).font, 1);

        // Atomic writes must leave no sibling .tmp files behind.
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "leftover tmp files: {leftovers:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[test]
    fn keep_tmp_only_on_replace_move_errors() {
        use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, ERROR_UNABLE_TO_MOVE_REPLACEMENT, ERROR_UNABLE_TO_MOVE_REPLACEMENT_2, ERROR_UNABLE_TO_REMOVE_REPLACED};
        assert!(keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_UNABLE_TO_MOVE_REPLACEMENT as i32)));
        assert!(keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_UNABLE_TO_MOVE_REPLACEMENT_2 as i32)));
        assert!(!keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_UNABLE_TO_REMOVE_REPLACED as i32)));
        assert!(!keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_SHARING_VIOLATION as i32)));
        assert!(!keep_tmp_on_replace_error(&io::Error::from_raw_os_error(ERROR_ACCESS_DENIED as i32)));
    }

    #[test]
    fn write_atomic_bytes_validates_targets_and_supports_non_utf8_names() {
        assert_eq!(split_atomic_target(Path::new("bare.txt")).unwrap(), (Path::new("."), std::ffi::OsStr::new("bare.txt")));
        assert_eq!(split_atomic_target(Path::new("sub/file.txt")).unwrap(), (Path::new("sub"), std::ffi::OsStr::new("file.txt")));
        for bad in ["", ".", "sub/dir/", "dir/.", "/"] {
            assert_eq!(write_atomic_bytes(Path::new(bad), b"x").unwrap_err().kind(), io::ErrorKind::InvalidInput, "bad={bad:?}");
        }
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStringExt;
            for bad in ["C:\\", "sub\\dir\\", "dir\\."] {
                assert_eq!(write_atomic_bytes(Path::new(bad), b"x").unwrap_err().kind(), io::ErrorKind::InvalidInput, "bad={bad:?}");
            }
            let dir = std::env::temp_dir().join(format!("winrust-atomic-nonutf8-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            let name = std::ffi::OsString::from_wide(&[b'a' as u16, 0xD800, b'.' as u16, b't' as u16, b'x' as u16, b't' as u16]);
            let target = dir.join(&name);
            write_atomic_bytes(&target, b"first").unwrap();
            assert_eq!(std::fs::read(&target).unwrap(), b"first");
            write_atomic_bytes(&target, b"second").unwrap();
            assert_eq!(std::fs::read(&target).unwrap(), b"second");
            let leftovers: Vec<_> = std::fs::read_dir(&dir)
                .unwrap()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_name().as_encoded_bytes().ends_with(b".tmp"))
                .collect();
            assert!(leftovers.is_empty(), "leftover tmp files: {leftovers:?}");
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}
