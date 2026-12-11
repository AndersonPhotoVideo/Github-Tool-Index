//! One-click setup of the Tool Shelf router in Claude Code and Claude Desktop.
//! Claude Code is set up through its own CLI (`claude mcp add-json`). Claude
//! Desktop reads `claude_desktop_config.json`; the Store build keeps it under
//! `%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude`, the classic
//! build under `%APPDATA%\Claude`.

use crate::McpLaunch;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

pub const SERVER_NAME: &str = "tool-shelf";

/// The JSON one stdio server entry needs.
pub fn server_entry(launch: &McpLaunch) -> Value {
    let mut server = Map::new();
    server.insert("type".into(), json!("stdio"));
    server.insert("command".into(), json!(launch.command));
    if !launch.args.is_empty() {
        server.insert("args".into(), json!(launch.args));
    }
    Value::Object(server)
}

/// Put the tool-shelf entry into a Claude Desktop config and keep every other
/// setting and server. A file that is not valid JSON is an error, so a broken
/// config is never replaced by a fresh one.
pub fn merge_desktop_config(existing: Option<&str>, launch: &McpLaunch) -> Result<String, String> {
    // Notepad and PowerShell often save JSON with a byte-order mark.
    let existing = existing.map(|text| text.trim_start_matches('\u{feff}'));
    let mut root = match existing.map(str::trim).filter(|text| !text.is_empty()) {
        None => Value::Object(Map::new()),
        Some(text) => serde_json::from_str::<Value>(text)
            .map_err(|err| format!("The Claude Desktop config is not valid JSON, so it was left alone: {err}"))?,
    };
    let Some(object) = root.as_object_mut() else {
        return Err("The Claude Desktop config is not a JSON object, so it was left alone.".into());
    };
    let servers = object
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));
    let Some(servers) = servers.as_object_mut() else {
        return Err("mcpServers in the Claude Desktop config is not an object, so it was left alone.".into());
    };
    let mut entry = server_entry(launch);
    // Claude Desktop does not need the type field.
    if let Some(map) = entry.as_object_mut() {
        map.remove("type");
    }
    servers.insert(SERVER_NAME.into(), entry);
    serde_json::to_string_pretty(&root).map_err(|err| err.to_string())
}

/// Folders Claude Desktop may read its config from, best first. The Store
/// build's folder is used when the app is installed from the Store.
pub fn desktop_config_dirs(appdata: Option<&Path>, local_appdata: Option<&Path>) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(local) = local_appdata {
        if let Ok(entries) = std::fs::read_dir(local.join("Packages")) {
            let mut store: Vec<PathBuf> = entries
                .filter_map(Result::ok)
                .filter(|entry| entry.file_name().to_string_lossy().starts_with("Claude_"))
                .map(|entry| entry.path().join("LocalCache").join("Roaming").join("Claude"))
                .filter(|dir| dir.is_dir())
                .collect();
            store.sort();
            dirs.extend(store);
        }
    }
    if let Some(roaming) = appdata {
        let classic = roaming.join("Claude");
        if classic.is_dir() || dirs.is_empty() {
            dirs.push(classic);
        }
    }
    dirs
}

/// Back up and update `claude_desktop_config.json` in each folder. Returns
/// the files written.
pub fn write_desktop_configs(dirs: &[PathBuf], launch: &McpLaunch, stamp: u64) -> Result<Vec<PathBuf>, String> {
    let mut written = Vec::new();
    for dir in dirs {
        let path = dir.join("claude_desktop_config.json");
        let existing = std::fs::read_to_string(&path).ok();
        let merged = merge_desktop_config(existing.as_deref(), launch)?;
        std::fs::create_dir_all(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
        if existing.is_some() {
            let backup = dir.join(format!("claude_desktop_config.json.bak-{stamp}"));
            std::fs::copy(&path, &backup).map_err(|err| format!("Backup failed, nothing changed: {err}"))?;
        }
        std::fs::write(&path, merged).map_err(|err| format!("{}: {err}", path.display()))?;
        written.push(path);
    }
    Ok(written)
}

/// Arguments for `claude mcp add-json` at user scope, so every project sees it.
pub fn claude_code_add_args(launch: &McpLaunch) -> Vec<String> {
    vec![
        "mcp".into(),
        "add-json".into(),
        "--scope".into(),
        "user".into(),
        SERVER_NAME.into(),
        server_entry(launch).to_string(),
    ]
}

/// Arguments that remove an earlier tool-shelf entry before adding it again.
pub fn claude_code_remove_args() -> Vec<String> {
    vec![
        "mcp".into(),
        "remove".into(),
        "--scope".into(),
        "user".into(),
        SERVER_NAME.into(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launch() -> McpLaunch {
        McpLaunch {
            command: r"C:\Tools\ToolShelfRouter.exe".into(),
            args: Vec::new(),
        }
    }

    #[test]
    fn merge_keeps_other_servers_and_settings() {
        let existing = r#"{"globalShortcut":"Ctrl+Space","mcpServers":{"other":{"command":"x.exe"}}}"#;
        let merged = merge_desktop_config(Some(existing), &launch()).unwrap();
        let value: Value = serde_json::from_str(&merged).unwrap();
        assert_eq!(value["globalShortcut"], "Ctrl+Space");
        assert_eq!(value["mcpServers"]["other"]["command"], "x.exe");
        assert_eq!(value["mcpServers"]["tool-shelf"]["command"], r"C:\Tools\ToolShelfRouter.exe");
        assert!(value["mcpServers"]["tool-shelf"].get("type").is_none());
    }

    #[test]
    fn merge_creates_a_config_and_replaces_an_old_entry() {
        let fresh: Value = serde_json::from_str(&merge_desktop_config(None, &launch()).unwrap()).unwrap();
        assert_eq!(fresh["mcpServers"]["tool-shelf"]["command"], r"C:\Tools\ToolShelfRouter.exe");
        let old = r#"{"mcpServers":{"tool-shelf":{"command":"D:\\old.exe","args":["--router"]}}}"#;
        let again: Value = serde_json::from_str(&merge_desktop_config(Some(old), &launch()).unwrap()).unwrap();
        assert_eq!(again["mcpServers"]["tool-shelf"]["command"], r"C:\Tools\ToolShelfRouter.exe");
        assert!(again["mcpServers"]["tool-shelf"].get("args").is_none());
    }

    #[test]
    fn a_config_saved_with_a_byte_order_mark_is_read() {
        let existing = "\u{feff}{\"mcpServers\":{\"other\":{\"command\":\"x\"}}}";
        let value: Value = serde_json::from_str(&merge_desktop_config(Some(existing), &launch()).unwrap()).unwrap();
        assert_eq!(value["mcpServers"]["other"]["command"], "x");
        assert!(value["mcpServers"]["tool-shelf"].is_object());
    }

    #[test]
    fn a_broken_config_is_left_alone() {
        assert!(merge_desktop_config(Some("{not json"), &launch()).is_err());
        assert!(merge_desktop_config(Some("[1,2]"), &launch()).is_err());
        assert!(merge_desktop_config(Some(r#"{"mcpServers":[]}"#), &launch()).is_err());
    }

    #[test]
    fn writes_with_a_backup_and_finds_the_store_folder() {
        let root = std::env::temp_dir().join(format!("toolshelf-claude-setup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let store = root.join("Local/Packages/Claude_abc123/LocalCache/Roaming/Claude");
        std::fs::create_dir_all(&store).unwrap();
        std::fs::write(store.join("claude_desktop_config.json"), r#"{"mcpServers":{"other":{"command":"x"}}}"#).unwrap();
        let dirs = desktop_config_dirs(Some(&root.join("Roaming")), Some(&root.join("Local")));
        assert_eq!(dirs, vec![store.clone()]);
        let written = write_desktop_configs(&dirs, &launch(), 42).unwrap();
        assert_eq!(written, vec![store.join("claude_desktop_config.json")]);
        assert!(store.join("claude_desktop_config.json.bak-42").exists());
        let value: Value = serde_json::from_str(&std::fs::read_to_string(&written[0]).unwrap()).unwrap();
        assert_eq!(value["mcpServers"]["other"]["command"], "x");
        assert!(value["mcpServers"]["tool-shelf"].is_object());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn claude_code_gets_a_user_scope_stdio_entry() {
        let args = claude_code_add_args(&launch());
        assert_eq!(&args[..5], &["mcp", "add-json", "--scope", "user", "tool-shelf"]);
        let entry: Value = serde_json::from_str(&args[5]).unwrap();
        assert_eq!(entry["type"], "stdio");
        assert_eq!(entry["command"], r"C:\Tools\ToolShelfRouter.exe");
    }
}
