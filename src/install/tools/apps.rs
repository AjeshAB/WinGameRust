use super::*;

pub(crate) fn st_install() -> Result<(), String> {
    let r = tool_install("rust-settings.exe", &st_dir(), Some("WinRust Settings"));
    // WinRust also put its video-wallpaper player here; WinGameRust does not ship it, so an install from WinRust loses it
    let player = st_dir().join("rs-wallpaper.exe");
    if player.is_file() {
        let _ = run("taskkill", &["/f", "/im", "rs-wallpaper.exe"]);
        let _ = reg_del_val(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "WinRustWallpaper");
        soft("rs-wallpaper", super::owned::remove_file(&player));
    }
    // replacing the exe ended the night-light helper (same exe), and the filter then went away for good at the next game or
    // sleep. Only while it is on: a helper started with the filter off puts neutral colours over a calibrated screen.
    let exe = st_dir().join("rust-settings.exe");
    if exe.is_file() && reg_dword(r"HKCU\Software\WinRust\NightLight", "Kelvin").is_some_and(|k| k > 0) {
        let _ = winrust_common::launch::executable_args(&exe, &["--nightlight"]);
    }
    r
}

pub(crate) fn st_uninstall() -> Result<(), String> {
    soft("Windows Terminal", i18n::terminal::disable().map_err(|e| e.to_string()));
    let _ = reg_del_val(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "WinRustWallpaper");
    let removed = tool_remove("rust-settings"); // also ends the night-light helper (same exe)
    // what the night-light switch left for the user: its autostart value and its setting
    let _ = reg_del_val(r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "WinRustNightLight");
    let _ = reg_del_tree(r"HKCU\Software\WinRust\NightLight");
    i18n::adaptive_brightness::restore();
    i18n::ipv4_backup::restore();
    // right-click menu entries turned off in Settings (data "WinRust") come back; the user's own blocks stay
    let blocked = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Shell Extensions\Blocked";
    for (id, ty, data) in i18n::reg::values(blocked) {
        if id.starts_with('{') && i18n::reg::text(ty, &data).as_deref() == Some("WinRust") {
            let _ = reg_del_val(blocked, &id);
        }
    }
    removed
}

pub(crate) fn ks_install() -> Result<(), String> {
    tool_install("rust-shortcuts.exe", &ks_dir(), Some("WinRust Shortcuts"))
}

pub(crate) fn ks_uninstall() -> Result<(), String> {
    tool_remove("rust-shortcuts")
}

/// rust-explorer as a plain file manager next to the Windows taskbar (#196): nothing replaced, no topbar needed.
/// The copy has its own name: installing or removing it must not end the rust-explorer that is the shell.
pub(crate) fn files_dir() -> PathBuf {
    program_files().join("winrust-files")
}

pub(crate) const FILES_EXE: &str = "rs-files.exe";

pub(crate) fn files_install() -> Result<(), String> {
    with_payload(&["rust-explorer.exe"], |d| {
        let dst = files_dir().join(FILES_EXE);
        i18n::proc::kill_exe(&dst);
        fs::create_dir_all(files_dir()).map_err(|e| e.to_string())?;
        put(&d.join("rust-explorer.exe"), &dst)?;
        soft("WinRust Explorer", shortcut(&start_lnk("WinRust Explorer"), &dst, ""));
        Ok(())
    })
}

pub(crate) fn files_uninstall() -> Result<(), String> {
    tool_remove("rust-explorer-app")
}

/// Installing = applying: debloat.exe --apply writes an undo file first, uninstalling plays it back.
pub(crate) fn db_install() -> Result<(), String> {
    tool_install("debloat.exe", &db_dir(), None)?;
    out(&db_dir().join("debloat.exe").display().to_string(), &["--apply"]).map(|_| ())
}

pub(crate) fn db_uninstall() -> Result<(), String> {
    let exe = db_dir().join("debloat.exe");
    if exe.is_file() {
        out(&exe.display().to_string(), &["--undo"])?; // on failure the exe and the undo file stay, so it can be repeated
    }
    tool_remove("debloat")
}
