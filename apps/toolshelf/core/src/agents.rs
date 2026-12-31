//! Saved local agent profiles, Qwen4/Hermes `.cmd` launcher detection, safe
//! launch command building, and backup-friendly Hermes YAML MCP updates.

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentProfile {
    pub id: String,
    pub label: String,
    /// `hermes-qwen`, `claude-code`, `codex`, `cursor`, or `custom`
    pub kind: String,
    #[serde(default)]
    pub launcher_path: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub is_default: bool,
    #[serde(default = "default_ai_endpoint")]
    pub ai_endpoint: String,
    #[serde(default)]
    pub ai_model: String,
    #[serde(default)]
    pub reminders: ReminderOptions,
}

pub fn default_ai_endpoint() -> String {
    "http://127.0.0.1:8080/v1".into()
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

/// Extract `open-hermes-qwen.ps1` launch flags from a `Desktop\Qwen4\*.cmd` file.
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

/// Detect local Qwen4/Hermes `.cmd` launchers plus standard agent CLIs.
pub fn detect_agents(desktop_dir: &Path, local_appdata: Option<&str>) -> Vec<AgentProfile> {
    let mut found = Vec::new();
    let qwen_dir = desktop_dir.join("Qwen4");
    if qwen_dir.is_dir() {
        if let Ok(entries) = std::fs::read_dir(&qwen_dir) {
            let mut cmds: Vec<PathBuf> = entries
                .filter_map(|e| e.ok().map(|x| x.path()))
                .filter(|p| {
                    p.is_file()
                        && p.extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("cmd"))
                })
                .collect();
            cmds.sort_by(|a, b| {
                let a_heretic = a.to_string_lossy().to_ascii_lowercase().contains("heretic");
                let b_heretic = b.to_string_lossy().to_ascii_lowercase().contains("heretic");
                b_heretic.cmp(&a_heretic).then_with(|| a.cmp(b))
            });
            for path in cmds {
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                if parse_qwen_cmd(&text, &path, local_appdata).is_some() {
                    let label = path
                        .file_stem()
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Qwen4 + Hermes".into());
                    found.push(AgentProfile {
                        id: format!("qwen-{}", slug_id(&label)),
                        label,
                        kind: "hermes-qwen".into(),
                        launcher_path: path.to_string_lossy().to_string(),
                        args: Vec::new(),
                        is_default: found.is_empty(),
                        ai_endpoint: default_ai_endpoint(),
                        ai_model: String::new(),
                        reminders: ReminderOptions::default(),
                    });
                }
            }
        }
    }

    let has_default = !found.is_empty();
    found.push(AgentProfile {
        id: "claude-code".into(),
        label: "Claude Code".into(),
        kind: "claude-code".into(),
        launcher_path: "claude".into(),
        args: Vec::new(),
        is_default: !has_default,
        ai_endpoint: default_ai_endpoint(),
        ai_model: String::new(),
        reminders: ReminderOptions::default(),
    });
    found.push(AgentProfile {
        id: "codex".into(),
        label: "Codex".into(),
        kind: "codex".into(),
        launcher_path: "codex".into(),
        args: Vec::new(),
        is_default: false,
        ai_endpoint: default_ai_endpoint(),
        ai_model: String::new(),
        reminders: ReminderOptions::default(),
    });
    found.push(AgentProfile {
        id: "cursor".into(),
        label: "Cursor".into(),
        kind: "cursor".into(),
        launcher_path: "cursor".into(),
        args: Vec::new(),
        is_default: false,
        ai_endpoint: default_ai_endpoint(),
        ai_model: String::new(),
        reminders: ReminderOptions::default(),
    });
    found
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
        let p = Path::new(r"C:\Users\Tyler\Desktop\Qwen4\Heretic Basalt + Hermes.cmd");
        let parsed = parse_qwen_cmd(HERETIC_CMD, p, Some(r"C:\Users\Tyler\AppData\Local")).unwrap();
        assert_eq!(parsed.engine, "basalt");
        assert!(parsed.script_path.ends_with(r"hermes\local-models\open-hermes-qwen.ps1"));
        assert_eq!(parsed.qwen_dir, r"C:\Users\Tyler\Desktop\Qwen4");
        assert_eq!(
            parsed.basalt_config,
            r"C:\Users\Tyler\Desktop\Qwen4\settings\basalt_config_heretic.json"
        );

        let stop = Path::new(r"C:\Users\Tyler\Desktop\Qwen4\Stop Qwen (free memory).cmd");
        assert!(parse_qwen_cmd(HERETIC_CMD, stop, None).is_none());
    }

    #[test]
    fn builds_hermes_launch_spec_with_folder_arg() {
        let profile = AgentProfile {
            id: "qwen-heretic".into(),
            label: "Heretic Basalt + Hermes".into(),
            kind: "hermes-qwen".into(),
            launcher_path: r"C:\Users\Tyler\Desktop\Qwen4\Heretic Basalt + Hermes.cmd".into(),
            args: vec![],
            is_default: true,
            ai_endpoint: default_ai_endpoint(),
            ai_model: String::new(),
            reminders: ReminderOptions::default(),
        };
        let spec = build_launch_spec(
            &profile,
            Path::new(r"C:\Projects\3D Hero"),
            Some(HERETIC_CMD),
            Some(r"C:\Users\Tyler\AppData\Local"),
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
            ai_endpoint: default_ai_endpoint(),
            ai_model: String::new(),
            reminders: ReminderOptions::default(),
        }];
        let json = save_agents(&list);
        assert_eq!(load_agents(&json), list);
        assert!(load_agents("not json").is_empty());
    }
}
