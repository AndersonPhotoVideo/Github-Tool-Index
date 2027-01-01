//! The person's own agent profiles: how each one starts, its AI gateway and its
//! MCP config file. All of it is saved in their own app folder. Nothing here
//! knows a path or an address from anyone's computer.

use crate::{cache_dir, McpLaunch};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReminderOptions {
    #[serde(default = "yes")]
    pub instructions: bool,
    #[serde(default = "yes")]
    pub cursor_rule: bool,
    #[serde(default = "yes")]
    pub claude_hook: bool,
    #[serde(default = "yes")]
    pub hermes_brief: bool,
}

fn yes() -> bool {
    true
}

impl Default for ReminderOptions {
    fn default() -> Self {
        Self {
            instructions: true,
            cursor_rule: true,
            claude_hook: true,
            hermes_brief: true,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentProfile {
    pub id: String,
    pub label: String,
    /// `hermes-qwen`, `claude-code`, `codex`, `cursor`, or `custom`
    pub kind: String,
    #[serde(default)]
    pub launcher_path: String,
    /// `{project}` in an argument becomes the project folder.
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub is_default: bool,
    /// An OpenAI-compatible base URL. Empty until the person sets one.
    #[serde(default)]
    pub ai_endpoint: String,
    #[serde(default)]
    pub ai_model: String,
    /// Name of the environment variable that holds the gateway key. The key
    /// itself is never saved.
    #[serde(default)]
    pub api_key_env: String,
    /// The agent's own MCP config file, `.json` or `.yaml`.
    #[serde(default)]
    pub mcp_config_path: String,
    #[serde(default)]
    pub reminders: ReminderOptions,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QwenLauncher {
    pub script_path: String,
    pub qwen_dir: String,
    pub engine: String,
    pub basalt_config: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchSpec {
    pub program: String,
    pub args: Vec<String>,
    pub cwd: String,
}

/// Where saved agent profiles live. Personal: never committed or shared.
pub fn agents_path() -> PathBuf {
    cache_dir().join("agents.json")
}

/// Parse saved agent profiles. Bad or empty text returns an empty list.
pub fn load_agents(text: &str) -> Vec<AgentProfile> {
    let trimmed = text.trim().trim_start_matches('\u{feff}');
    if trimmed.is_empty() {
        return Vec::new();
    }
    serde_json::from_str(trimmed).unwrap_or_default()
}

/// Serialize agent profiles cleanly.
pub fn save_agents(profiles: &[AgentProfile]) -> String {
    serde_json::to_string_pretty(profiles).unwrap_or_else(|_| "[]".into())
}

fn unquote(raw: &str) -> String {
    raw.trim().trim_matches('"').trim_matches('\'').to_string()
}

fn extract_flag_value(line: &str, flag: &str) -> Option<String> {
    let lower = line.to_ascii_lowercase();
    let needle = flag.to_ascii_lowercase();
    let idx = lower.find(&needle)?;
    let after = line[idx + needle.len()..].trim_start();
    if let Some(rest) = after.strip_prefix('"') {
        let end = rest.find('"')?;
        return Some(rest[..end].to_string());
    }
    if let Some(rest) = after.strip_prefix('\'') {
        let end = rest.find('\'')?;
        return Some(rest[..end].to_string());
    }
    after.split_whitespace().next().map(str::to_string)
}

fn expand_cmd_vars(raw: &str, cmd_dir: &Path, local_appdata: Option<&str>) -> String {
    let dir_str = cmd_dir.to_string_lossy().trim_end_matches(['\\', '/']).to_string();
    let mut out = raw
        .replace("%~dp0.", &dir_str)
        .replace("%~dp0\\", &format!("{dir_str}\\"))
        .replace("%~dp0", &format!("{dir_str}\\"));
    if let Some(la) = local_appdata {
        out = out.replace("%LOCALAPPDATA%", la).replace("%localappdata%", la);
    }
    out
}

/// Extract `open-hermes-qwen.ps1` launch flags from a launcher file.
pub fn parse_qwen_cmd(cmd_text: &str, cmd_path: &Path, local_appdata: Option<&str>) -> Option<QwenLauncher> {
    let file_name = cmd_path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if file_name.starts_with("stop ") || file_name.contains("engine only") {
        return None;
    }
    let line = cmd_text
        .lines()
        .find(|l| l.to_ascii_lowercase().contains("open-hermes-qwen.ps1"))?;
    let cmd_dir = cmd_path.parent().unwrap_or_else(|| Path::new("."));
    let script_raw = extract_flag_value(line, "-File")?;
    let script_path = expand_cmd_vars(&unquote(&script_raw), cmd_dir, local_appdata);
    let qwen_dir = extract_flag_value(line, "-QwenDir")
        .map(|v| expand_cmd_vars(&unquote(&v), cmd_dir, local_appdata))
        .unwrap_or_else(|| cmd_dir.to_string_lossy().to_string());
    let engine = extract_flag_value(line, "-Engine")
        .map(|v| unquote(&v).to_ascii_lowercase())
        .unwrap_or_else(|| "strata".into());
    let basalt_config = extract_flag_value(line, "-BasaltConfig")
        .map(|v| expand_cmd_vars(&unquote(&v), cmd_dir, local_appdata))
        .unwrap_or_default();
    Some(QwenLauncher {
        script_path,
        qwen_dir,
        engine,
        basalt_config,
    })
}

fn slug_id(raw: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

/// The agents this computer can start, told apart by a caller that knows what
/// is installed. A fresh computer gets no gateway and no path that is a guess.
pub fn detect_agents(installed: impl Fn(&str) -> bool) -> Vec<AgentProfile> {
    let known = [("claude-code", "Claude Code", "claude"), ("codex", "Codex", "codex"), ("cursor", "Cursor", "cursor")];
    let mut found: Vec<AgentProfile> = known
        .into_iter()
        .filter(|(_, _, command)| installed(command))
        .map(|(id, label, command)| AgentProfile {
            id: id.into(),
            label: label.into(),
            kind: id.into(),
            launcher_path: command.into(),
            ..AgentProfile::default()
        })
        .collect();
    if let Some(first) = found.first_mut() {
        first.is_default = true;
    }
    found
}

/// Saved agents first, exactly as they are, then any newly found one.
pub fn merge_detected(saved: &[AgentProfile], detected: Vec<AgentProfile>) -> Vec<AgentProfile> {
    let mut all = saved.to_vec();
    for mut profile in detected {
        if all.iter().any(|have| have.id == profile.id) {
            continue;
        }
        profile.is_default = profile.is_default && saved.is_empty();
        all.push(profile);
    }
    all
}

/// True when `name` is a program in one of the PATH folders.
pub fn on_path(name: &str, path: &std::ffi::OsStr, extensions: &str) -> bool {
    std::env::split_paths(path).any(|dir| {
        dir.join(name).is_file()
            || extensions
                .split(';')
                .filter(|ext| !ext.is_empty())
                .any(|ext| dir.join(format!("{name}{ext}")).is_file())
    })
}

/// An agent for a launcher file the person picked, from any folder. What the
/// file runs decides its kind, not where it is or what it is called.
pub fn profile_from_launcher(path: &Path, text: &str, existing: &[AgentProfile]) -> AgentProfile {
    let label = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "My agent".into());
    let kind = if parse_qwen_cmd(text, path, None).is_some() { "hermes-qwen" } else { "custom" };
    let base = format!("custom-{}", slug_id(&label));
    let mut id = base.clone();
    let mut n = 2;
    while existing.iter().any(|have| have.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    AgentProfile {
        id,
        label,
        kind: kind.into(),
        launcher_path: path.to_string_lossy().to_string(),
        ..AgentProfile::default()
    }
}

/// Where AI auto-fill sends its question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gateway {
    pub base: String,
    pub model: String,
    pub api_key_env: String,
}

fn is_http(url: &str) -> bool {
    url.starts_with("http://") || url.starts_with("https://")
}

/// The default agent's gateway. Never a guess: with none set, say where to set it.
pub fn gateway(profiles: &[AgentProfile]) -> Result<Gateway, String> {
    let profile = profiles.iter().find(|p| p.is_default).or_else(|| profiles.first());
    let base = profile.map(|p| p.ai_endpoint.trim().trim_end_matches('/')).unwrap_or_default();
    let Some(profile) = profile.filter(|_| !base.is_empty()) else {
        return Err("No AI gateway is set. Open Agent configuration, pick your default agent and fill in its AI gateway URL.".into());
    };
    if !is_http(base) {
        return Err("The AI gateway URL must start with http:// or https://.".into());
    }
    Ok(Gateway {
        base: base.into(),
        model: profile.ai_model.trim().into(),
        api_key_env: profile.api_key_env.trim().into(),
    })
}

fn config_extension(path: &Path) -> String {
    path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default()
}

/// Say what is wrong with an agent before it is saved.
pub fn check_profile(profile: &AgentProfile) -> Result<(), String> {
    let label = profile.label.trim();
    if label.is_empty() {
        return Err("Give every agent a name.".into());
    }
    if matches!(profile.kind.as_str(), "custom" | "hermes-qwen") && profile.launcher_path.trim().is_empty() {
        return Err(format!("{label}: pick the program or launcher file that starts it."));
    }
    let url = profile.ai_endpoint.trim();
    if !url.is_empty() && !is_http(url) {
        return Err(format!("{label}: the AI gateway URL must start with http:// or https://."));
    }
    let key = profile.api_key_env.trim();
    if !key.is_empty()
        && (key.starts_with(|c: char| c.is_ascii_digit()) || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
    {
        return Err(format!("{label}: enter the name of the environment variable that holds the key, not the key itself."));
    }
    let config = profile.mcp_config_path.trim();
    if !config.is_empty() && !matches!(config_extension(Path::new(config)).as_str(), "json" | "yaml" | "yml") {
        return Err(format!("{label}: the MCP config file must be .json, .yaml or .yml."));
    }
    Ok(())
}

/// The person's own MCP config with the tool-shelf server in it and every
/// other server kept.
pub fn link_config_text(path: &Path, existing: &str, launch: &McpLaunch) -> Result<String, String> {
    match config_extension(path).as_str() {
        "yaml" | "yml" => Ok(upsert_hermes_mcp_yaml(existing, launch)),
        "json" => crate::claude_setup::merge_desktop_config(Some(existing), launch)
            .map_err(|err| err.replace("The Claude Desktop config", "That file").replace("the Claude Desktop config", "that file")),
        _ => Err("The MCP config file must be .json, .yaml or .yml.".into()),
    }
}

fn yaml_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

fn format_tool_shelf_yaml_block(launch: &McpLaunch) -> Vec<String> {
    let mut lines = vec![
        "  tool-shelf:".to_string(),
        format!("    command: {}", yaml_quote(&launch.command)),
    ];
    if !launch.args.is_empty() {
        let args = launch
            .args
            .iter()
            .map(|a| yaml_quote(a))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("    args: [{args}]"));
    }
    lines
}

/// Non-destructively insert or update `mcp_servers.tool-shelf` in a Hermes YAML
/// config while preserving comments and all other servers/settings.
pub fn upsert_hermes_mcp_yaml(yaml: &str, launch: &McpLaunch) -> String {
    let newline = if yaml.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = if yaml.is_empty() {
        Vec::new()
    } else {
        yaml.lines().map(str::to_string).collect()
    };
    let block = format_tool_shelf_yaml_block(launch);

    let mcp_idx = lines.iter().position(|l| {
        let t = l.trim();
        !l.starts_with(' ')
            && !l.starts_with('\t')
            && (t == "mcp_servers:" || t == "mcp_servers: {}" || t.starts_with("mcp_servers: "))
    });

    match mcp_idx {
        None => {
            if !lines.is_empty() && !lines.last().unwrap().trim().is_empty() {
                lines.push(String::new());
            }
            lines.push("mcp_servers:".into());
            lines.extend(block);
        }
        Some(start) => {
            if lines[start].trim() == "mcp_servers: {}" {
                lines[start] = "mcp_servers:".into();
            }
            // Find end of top-level mcp_servers block
            let mut end = start + 1;
            while end < lines.len() {
                let l = &lines[end];
                let t = l.trim();
                if !t.is_empty() && !t.starts_with('#') && !l.starts_with(' ') && !l.starts_with('\t') {
                    break;
                }
                end += 1;
            }
            // Look for existing `tool-shelf:` child inside mcp_servers
            let existing = (start + 1..end).find(|&i| {
                let t = lines[i].trim_start();
                lines[i].starts_with("  ")
                    && !lines[i].starts_with("    ")
                    && (t.starts_with("tool-shelf:") || t.starts_with("\"tool-shelf\":") || t.starts_with("'tool-shelf':"))
            });
            if let Some(ts_start) = existing {
                let mut ts_end = ts_start + 1;
                while ts_end < end {
                    let l = &lines[ts_end];
                    let t = l.trim();
                    if !t.is_empty() && !t.starts_with('#') && !l.starts_with("    ") && !l.starts_with('\t') {
                        break;
                    }
                    ts_end += 1;
                }
                lines.splice(ts_start..ts_end, block);
            } else {
                // Insert right after `mcp_servers:` so comments at the bottom remain neat
                let insert_at = start + 1;
                lines.splice(insert_at..insert_at, block);
            }
        }
    }

    let mut out = lines.join(newline);
    if !out.is_empty() {
        out.push_str(newline);
    }
    out
}

/// Build safe, argument-array launch settings for an agent in `project_dir`.
pub fn build_launch_spec(
    profile: &AgentProfile,
    project_dir: &Path,
    cmd_text_override: Option<&str>,
    local_appdata: Option<&str>,
) -> Result<LaunchSpec, String> {
    let cwd = project_dir.to_string_lossy().to_string();
    let profile = &AgentProfile {
        args: profile.args.iter().map(|arg| arg.replace("{project}", &cwd)).collect(),
        ..profile.clone()
    };
    match profile.kind.as_str() {
        "hermes-qwen" => {
            let cmd_path = Path::new(&profile.launcher_path);
            let cmd_text = match cmd_text_override {
                Some(t) => t.to_string(),
                None => std::fs::read_to_string(cmd_path)
                    .map_err(|e| format!("Could not read launcher {}: {e}", cmd_path.display()))?,
            };
            let parsed = parse_qwen_cmd(&cmd_text, cmd_path, local_appdata)
                .ok_or_else(|| "That .cmd file does not call open-hermes-qwen.ps1.".to_string())?;
            let mut args = vec![
                "-NoProfile".into(),
                "-ExecutionPolicy".into(),
                "Bypass".into(),
                "-File".into(),
                parsed.script_path,
                "-QwenDir".into(),
                parsed.qwen_dir,
                "-Engine".into(),
                parsed.engine,
            ];
            if !parsed.basalt_config.is_empty() {
                args.push("-BasaltConfig".into());
                args.push(parsed.basalt_config);
            }
            args.push("-Folder".into());
            args.push(cwd.clone());
            Ok(LaunchSpec {
                program: "powershell.exe".into(),
                args,
                cwd,
            })
        }
        "claude-code" => Ok(LaunchSpec {
            program: if profile.launcher_path.trim().is_empty() {
                "claude".into()
            } else {
                profile.launcher_path.clone()
            },
            args: profile.args.clone(),
            cwd,
        }),
        "codex" => Ok(LaunchSpec {
            program: if profile.launcher_path.trim().is_empty() {
                "codex".into()
            } else {
                profile.launcher_path.clone()
            },
            args: profile.args.clone(),
            cwd,
        }),
        "cursor" => {
            let mut args = profile.args.clone();
            if args.is_empty() {
                args.push(cwd.clone());
            }
            Ok(LaunchSpec {
                program: if profile.launcher_path.trim().is_empty() {
                    "cursor".into()
                } else {
                    profile.launcher_path.clone()
                },
                args,
                cwd,
            })
        }
        _ => {
            if profile.launcher_path.trim().is_empty() {
                return Err("Custom launcher has no program path.".into());
            }
            let lower = profile.launcher_path.to_ascii_lowercase();
            if lower.ends_with(".ps1") {
                let mut args = vec![
                    "-NoProfile".into(),
                    "-ExecutionPolicy".into(),
                    "Bypass".into(),
                    "-File".into(),
                    profile.launcher_path.clone(),
                ];
                args.extend(profile.args.clone());
                Ok(LaunchSpec {
                    program: "powershell.exe".into(),
                    args,
                    cwd,
                })
            } else if lower.ends_with(".cmd") || lower.ends_with(".bat") {
                let mut args = vec!["/K".into(), profile.launcher_path.clone()];
                args.extend(profile.args.clone());
                Ok(LaunchSpec {
                    program: "cmd.exe".into(),
                    args,
                    cwd,
                })
            } else {
                Ok(LaunchSpec {
                    program: profile.launcher_path.clone(),
                    args: profile.args.clone(),
                    cwd,
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERETIC_CMD: &str = r#"@echo off
title Heretic Basalt + Hermes
powershell -NoProfile -ExecutionPolicy Bypass -File "%LOCALAPPDATA%\hermes\local-models\open-hermes-qwen.ps1" -QwenDir "%~dp0." -Engine basalt -BasaltConfig "%~dp0settings\basalt_config_heretic.json"
"#;

    #[test]
    fn parses_qwen_heretic_cmd_and_skips_stop_helpers() {
        let p = Path::new(r"D:\Models\Launchers\Heretic Basalt + Hermes.cmd");
        let parsed = parse_qwen_cmd(HERETIC_CMD, p, Some(r"C:\Users\Sam\AppData\Local")).unwrap();
        assert_eq!(parsed.engine, "basalt");
        assert!(parsed.script_path.ends_with(r"hermes\local-models\open-hermes-qwen.ps1"));
        assert_eq!(parsed.qwen_dir, r"D:\Models\Launchers");
        assert_eq!(
            parsed.basalt_config,
            r"D:\Models\Launchers\settings\basalt_config_heretic.json"
        );

        let stop = Path::new(r"D:\Models\Launchers\Stop Qwen (free memory).cmd");
        assert!(parse_qwen_cmd(HERETIC_CMD, stop, None).is_none());
    }

    #[test]
    fn builds_hermes_launch_spec_with_folder_arg() {
        let profile = AgentProfile {
            id: "qwen-heretic".into(),
            label: "Heretic Basalt + Hermes".into(),
            kind: "hermes-qwen".into(),
            launcher_path: r"D:\Models\Launchers\Heretic Basalt + Hermes.cmd".into(),
            args: vec![],
            is_default: true,
            ..AgentProfile::default()
        };
        let spec = build_launch_spec(
            &profile,
            Path::new(r"C:\Projects\3D Hero"),
            Some(HERETIC_CMD),
            Some(r"C:\Users\Sam\AppData\Local"),
        )
        .unwrap();
        assert_eq!(spec.program, "powershell.exe");
        assert!(spec.args.windows(2).any(|w| w[0] == "-Folder" && w[1] == r"C:\Projects\3D Hero"));
    }

    #[test]
    fn upserts_hermes_mcp_yaml_without_losing_other_servers() {
        let launch = McpLaunch {
            command: r"C:\Tools\ToolShelfRouter.exe".into(),
            args: vec![],
        };
        let existing = "model: qwen\nmcp_servers:\n  blender:\n    command: 'uvx'\n    args: ['blender-mcp']\nother_setting: true\n";
        let updated = upsert_hermes_mcp_yaml(existing, &launch);
        assert!(updated.contains("blender:"));
        assert!(updated.contains("other_setting: true"));
        assert!(updated.contains("tool-shelf:"));
        assert!(updated.contains(r"command: 'C:\Tools\ToolShelfRouter.exe'"));

        // Running twice updates cleanly instead of duplicating tool-shelf.
        let again = upsert_hermes_mcp_yaml(&updated, &launch);
        assert_eq!(again.matches("tool-shelf:").count(), 1);

        // Missing section adds one.
        let fresh = upsert_hermes_mcp_yaml("model: qwen\n", &launch);
        assert!(fresh.contains("mcp_servers:\n  tool-shelf:"));
    }

    #[test]
    fn saves_and_loads_agent_profiles_round_trip() {
        let list = vec![AgentProfile {
            id: "a".into(),
            label: "Heretic".into(),
            kind: "hermes-qwen".into(),
            launcher_path: r"C:\Qwen4\Heretic.cmd".into(),
            args: vec![],
            is_default: true,
            ..AgentProfile::default()
        }];
        let json = save_agents(&list);
        assert_eq!(load_agents(&json), list);
        assert!(load_agents("not json").is_empty());
    }

    /// The file the first release saved, before gateways had a
    /// key or a config path. It must keep loading as it is.
    const FIRST_RELEASE: &str = r#"[
      {"id":"qwen-mine","label":"Mine + Hermes","kind":"hermes-qwen","launcher_path":"D:\\Models\\Launchers\\Mine.cmd","args":[],"is_default":true,"ai_endpoint":"http://127.0.0.1:8080/v1","ai_model":"","reminders":{"instructions":true,"cursor_rule":false,"claude_hook":true,"hermes_brief":true}},
      {"id":"codex","label":"Codex","kind":"codex","launcher_path":"codex","args":[],"is_default":false,"ai_endpoint":"http://127.0.0.1:8080/v1","ai_model":"","reminders":{"instructions":true,"cursor_rule":true,"claude_hook":true,"hermes_brief":true}}
    ]"#;

    #[test]
    fn a_fresh_computer_lists_only_the_agents_it_has_and_no_gateway() {
        let found = detect_agents(|name| name == "codex");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "codex");
        assert!(found[0].is_default);
        assert_eq!(found[0].ai_endpoint, "");
        assert!(detect_agents(|_| false).is_empty());
    }

    #[test]
    fn settings_saved_by_the_first_release_still_load_unchanged() {
        let saved = load_agents(FIRST_RELEASE);
        assert_eq!(saved.len(), 2);
        assert_eq!(saved[0].launcher_path, r"D:\Models\Launchers\Mine.cmd");
        assert_eq!(saved[0].ai_endpoint, "http://127.0.0.1:8080/v1");
        assert!(!saved[0].reminders.cursor_rule);
        assert_eq!(saved[0].api_key_env, "");
    }

    #[test]
    fn a_rescan_keeps_every_saved_agent_and_only_adds_new_ones() {
        let saved = load_agents(FIRST_RELEASE);
        let merged = merge_detected(&saved, detect_agents(|_| true));
        assert_eq!(merged[..2], saved[..]);
        let ids: Vec<&str> = merged.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, ["qwen-mine", "codex", "claude-code", "cursor"]);
        assert_eq!(merged.iter().filter(|p| p.is_default).count(), 1);
    }

    #[test]
    fn a_picked_launcher_from_any_folder_is_recognised_by_what_it_runs() {
        let hermes = profile_from_launcher(Path::new(r"E:\ai\Night Owl.cmd"), HERETIC_CMD, &[]);
        assert_eq!((hermes.kind.as_str(), hermes.label.as_str()), ("hermes-qwen", "Night Owl"));
        let other = profile_from_launcher(Path::new(r"E:\ai\Night Owl.cmd"), "echo hi", &[hermes.clone()]);
        assert_eq!(other.kind, "custom");
        assert_ne!(other.id, hermes.id);
        assert_eq!(other.launcher_path, r"E:\ai\Night Owl.cmd");
        assert_eq!(other.ai_endpoint, "");
    }

    #[test]
    fn launch_arguments_can_name_the_project_folder() {
        let profile = AgentProfile {
            kind: "custom".into(),
            launcher_path: r"E:\ai\agent.exe".into(),
            args: vec!["--dir={project}".into(), "--fast".into()],
            ..AgentProfile::default()
        };
        let spec = build_launch_spec(&profile, Path::new(r"C:\My App"), None, None).unwrap();
        assert_eq!(spec.program, r"E:\ai\agent.exe");
        assert_eq!(spec.args, [r"--dir=C:\My App", "--fast"]);
    }

    #[test]
    fn the_gateway_comes_from_the_default_agent_and_is_never_guessed() {
        let mut list = load_agents(FIRST_RELEASE);
        list[0].ai_endpoint = " https://gateway.example.com/v1/ ".into();
        list[0].ai_model = "big-model".into();
        list[0].api_key_env = "MY_KEY".into();
        assert_eq!(
            gateway(&list).unwrap(),
            Gateway { base: "https://gateway.example.com/v1".into(), model: "big-model".into(), api_key_env: "MY_KEY".into() }
        );
        list[0].ai_endpoint.clear();
        assert!(gateway(&list).unwrap_err().contains("Agent configuration"));
        assert!(gateway(&[]).is_err());
    }

    #[test]
    fn a_profile_that_cannot_work_is_refused_with_its_name() {
        let good = AgentProfile {
            label: "Mine".into(),
            kind: "custom".into(),
            launcher_path: "x.exe".into(),
            ..AgentProfile::default()
        };
        assert!(check_profile(&good).is_ok());
        let bad = [
            AgentProfile { label: " ".into(), ..good.clone() },
            AgentProfile { launcher_path: "".into(), ..good.clone() },
            AgentProfile { ai_endpoint: "localhost:8080".into(), ..good.clone() },
            AgentProfile { api_key_env: "sk-abc.123".into(), ..good.clone() },
            AgentProfile { mcp_config_path: "config.toml".into(), ..good.clone() },
        ];
        for profile in bad {
            assert!(check_profile(&profile).is_err(), "{profile:?}");
        }
    }

    #[test]
    fn the_users_own_config_file_gets_the_shelf_and_keeps_its_servers() {
        let launch = McpLaunch { command: r"C:\T\R.exe".into(), args: vec![] };
        let yaml = link_config_text(Path::new("a.yml"), "mcp_servers:\n  mine:\n    command: x\n", &launch).unwrap();
        assert!(yaml.contains("mine:") && yaml.contains("tool-shelf:"));
        let json = link_config_text(Path::new("a.JSON"), r#"{"mcpServers":{"mine":{"command":"x"}}}"#, &launch).unwrap();
        assert!(json.contains("mine") && json.contains("tool-shelf"));
        assert!(link_config_text(Path::new("a.json"), "{broken", &launch).is_err());
        assert!(link_config_text(Path::new("a.toml"), "", &launch).is_err());
    }

    #[test]
    fn an_installed_command_is_found_on_the_path() {
        let dir = std::env::temp_dir().join(format!("toolshelf-path-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("codex.cmd"), "").unwrap();
        let path = std::env::join_paths([&dir]).unwrap();
        assert!(on_path("codex", &path, ".EXE;.CMD"));
        assert!(!on_path("claude", &path, ".EXE;.CMD"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
