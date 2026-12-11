/// How a desktop client should launch the router.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct McpLaunch {
    pub command: String,
    pub args: Vec<String>,
}

/// Prefer the router exe when it sits next to the app. When the person only
/// has ToolShelf.exe, that exe is the command and `--router` starts the MCP
/// server instead of the window.
pub fn mcp_launch(router_exe: Option<String>, app_exe: String) -> McpLaunch {
    if let Some(command) = router_exe.filter(|path| !path.trim().is_empty()) {
        McpLaunch {
            command,
            args: Vec::new(),
        }
    } else {
        McpLaunch {
            command: app_exe,
            args: vec!["--router".into()],
        }
    }
}

fn toml_string(value: &str) -> String {
    if !value.contains('\'') && !value.contains('\n') {
        format!("'{value}'")
    } else {
        format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
    }
}

fn toml_config(launch: &McpLaunch) -> String {
    let mut body = String::from("# Streamable HTTP, if the router is already on: http://127.0.0.1:8792/mcp\n\n[mcp_servers.tool-shelf]\n");
    body.push_str(&format!("command = {}\n", toml_string(&launch.command)));
    if !launch.args.is_empty() {
        let args = launch
            .args
            .iter()
            .map(|arg| toml_string(arg))
            .collect::<Vec<_>>()
            .join(", ");
        body.push_str(&format!("args = [{args}]\n"));
    }
    body
}

fn json_config(launch: &McpLaunch, claude_code: bool) -> String {
    let mut server = serde_json::Map::new();
    if claude_code {
        server.insert("type".into(), serde_json::json!("stdio"));
    }
    server.insert("command".into(), serde_json::json!(launch.command));
    if !launch.args.is_empty() {
        server.insert("args".into(), serde_json::json!(launch.args));
    }
    let body = serde_json::json!({ "mcpServers": { "tool-shelf": server } });
    serde_json::to_string_pretty(&body).unwrap_or_else(|_| "{}".into())
}

/// Clipboard text for one client. Codex reads TOML. Claude Desktop, Claude
/// Code, and Cursor read JSON. The command is always a full path.
pub fn render_mcp_config(client: &str, launch: &McpLaunch) -> String {
    match client.trim().to_lowercase().as_str() {
        "claude-code" | "claude code" => json_config(launch, true),
        "claude" | "claude-desktop" | "claude desktop" => json_config(launch, false),
        "cursor" => json_config(launch, false),
        _ => toml_config(launch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn router() -> McpLaunch {
        mcp_launch(
            Some(r"C:\Tools\ToolShelfRouter.exe".into()),
            r"C:\Tools\ToolShelf.exe".into(),
        )
    }

    fn app_only() -> McpLaunch {
        mcp_launch(None, r"C:\Tools\ToolShelf.exe".into())
    }

    #[test]
    fn each_client_gets_a_full_path() {
        let launch = router();
        let codex = render_mcp_config("codex", &launch);
        assert!(codex.contains("[mcp_servers.tool-shelf]"), "{codex}");
        assert!(
            codex.contains(r"command = 'C:\Tools\ToolShelfRouter.exe'"),
            "{codex}"
        );
        assert!(!codex.contains("args"), "{codex}");

        let desktop = render_mcp_config("claude-desktop", &launch);
        assert!(
            desktop.contains(r"C:\\Tools\\ToolShelfRouter.exe"),
            "{desktop}"
        );
        assert!(desktop.contains("\"mcpServers\""), "{desktop}");
        assert!(!desktop.contains("\"type\""), "{desktop}");
        serde_json::from_str::<serde_json::Value>(&desktop).expect("claude desktop json");

        let code = render_mcp_config("claude-code", &launch);
        assert!(code.contains("\"stdio\""), "{code}");
        serde_json::from_str::<serde_json::Value>(&code).expect("claude code json");

        let cursor = render_mcp_config("cursor", &launch);
        assert!(
            cursor.contains(r"C:\\Tools\\ToolShelfRouter.exe"),
            "{cursor}"
        );
        serde_json::from_str::<serde_json::Value>(&cursor).expect("cursor json");

        let fallback = app_only();
        assert_eq!(fallback.args, vec!["--router".to_string()]);
        let codex_app = render_mcp_config("codex", &fallback);
        assert!(
            codex_app.contains(r"command = 'C:\Tools\ToolShelf.exe'"),
            "{codex_app}"
        );
        assert!(codex_app.contains(r#"args = ['--router']"#), "{codex_app}");
        let cursor_app = render_mcp_config("cursor", &fallback);
        assert!(cursor_app.contains("\"--router\""), "{cursor_app}");
        serde_json::from_str::<serde_json::Value>(&cursor_app).expect("cursor args json");
    }
}
