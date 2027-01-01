//! The On this PC page: read the names of what is installed, and save the
//! person's answers. Reading changes nothing, and nothing is run or sent.

use crate::{current_tools, home_dir, read_text, rescan_tools};
use shelf_core::pc_scan::{connector_names, plugin_names, save_file, scan_pc, PcScan, Seen};
use shelf_core::{on_pc_path, Tool};
use std::path::PathBuf;

/// The programs in Windows' own list, the one Settings shows under Apps.
#[cfg(windows)]
fn installed_apps() -> Vec<String> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    const LISTS: [(winreg::HKEY, &str); 3] = [
        (HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_LOCAL_MACHINE, r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
    ];
    let mut names = Vec::new();
    for (root, path) in LISTS {
        let Ok(list) = winreg::RegKey::predef(root).open_subkey(path) else { continue };
        for key in list.enum_keys().flatten() {
            if let Ok(name) = list.open_subkey(key).and_then(|app| app.get_value::<String, _>("DisplayName")) {
                names.push(name);
            }
        }
    }
    names
}

#[cfg(not(windows))]
fn installed_apps() -> Vec<String> {
    Vec::new()
}

fn look() -> Seen {
    let home = home_dir().unwrap_or_default();
    let folder = |name| std::env::var_os(name).map(PathBuf::from);
    let desktop = shelf_core::claude_setup::desktop_config_dirs(
        folder("APPDATA").as_deref(),
        folder("LOCALAPPDATA").as_deref(),
    );
    Seen {
        apps: installed_apps(),
        path_dirs: std::env::var_os("PATH").map(|path| std::env::split_paths(&path).collect()).unwrap_or_default(),
        extensions: std::env::var("PATHEXT")
            .map(|list| list.split(';').filter(|ext| !ext.is_empty()).map(str::to_string).collect())
            .unwrap_or_default(),
        connectors: connector_names(&home, &desktop),
        plugins: plugin_names(&home),
    }
}

#[tauri::command(async)]
pub fn pc_scan() -> Result<PcScan, String> {
    let saved = read_text(&on_pc_path()).unwrap_or_default();
    Ok(scan_pc(&current_tools()?, &look(), &saved))
}

/// Save the answers to the person's own file, keeping a copy of the old one
/// beside it. Returns the whole shelf so the window can redraw.
#[tauri::command(async)]
pub fn pc_save(yes: Vec<String>, no: Vec<String>) -> Result<Vec<Tool>, String> {
    save_file(&on_pc_path(), &yes, &no)?;
    rescan_tools()?;
    current_tools()
}
