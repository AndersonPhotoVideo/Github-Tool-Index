//! Project Stack Builder model, starter stack seeding, and layered
//! anti-forget exports (`TOOL_STACK.md`, `AGENTS.md`, `CLAUDE.md`, Cursor rule,
//! Project Kit picks file, Hermes brief, and optional Claude Code hook).
//!
//! Safety rule: shared project markdown (`TOOL_STACK.md`, `AGENTS.md`,
//! `CLAUDE.md`, `.cursor/rules/toolshelf.mdc`) never contains absolute local
//! filesystem paths from this computer.

use crate::agents::ReminderOptions;
use crate::plan_stack;
use crate::project::copy_skill;
use crate::recommend::{recommend_skills, why_line};
use crate::Tool;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteDecision {
    pub area: String,
    pub choice: String,
    #[serde(default)]
    pub why: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackTool {
    pub name: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub cost: String,
    #[serde(default)]
    pub on_pc: bool,
    #[serde(default)]
    pub mine: bool,
    #[serde(default)]
    pub unchecked: bool,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub link: String,
    /// Only kept in memory / local file when needed; never rendered into shared markdown.
    #[serde(default)]
    pub local_path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackStage {
    pub name: String,
    #[serde(default)]
    pub tools: Vec<StackTool>,
    #[serde(default)]
    pub gaps: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StackSkill {
    pub name: String,
    #[serde(default)]
    pub yours: bool,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub local_path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectStack {
    #[serde(default = "one")]
    pub version: u32,
    pub goal: String,
    pub project_name: String,
    #[serde(default)]
    pub updated_at: String,
    /// `brainstorming`, `ready`, or `active`
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub routes: Vec<RouteDecision>,
    #[serde(default)]
    pub stages: Vec<StackStage>,
    #[serde(default)]
    pub skills: Vec<StackSkill>,
    #[serde(default)]
    pub reminders: ReminderOptions,
}

fn one() -> u32 {
    1
}

fn default_status() -> String {
    "brainstorming".into()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExportSummary {
    pub written: Vec<String>,
    pub backed_up: Vec<String>,
    pub skills_copied: Vec<String>,
    pub backup_dir: String,
}

/// Where the live stack state lives inside a project.
pub fn stack_file_path(project_dir: &Path) -> PathBuf {
    project_dir.join(".toolshelf").join("stack.json")
}

/// Read a project's `stack.json`, if present and valid.
pub fn read_stack(project_dir: &Path) -> Result<ProjectStack, String> {
    let path = stack_file_path(project_dir);
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
    serde_json::from_str(text.trim().trim_start_matches('\u{feff}'))
        .map_err(|e| format!("Could not parse stack.json: {e}"))
}

/// Serialize a stack to pretty JSON.
pub fn serialize_stack(stack: &ProjectStack) -> String {
    serde_json::to_string_pretty(stack).unwrap_or_else(|_| "{}".into())
}

fn find_tool<'a>(tools: &'a [Tool], name: &str) -> Option<&'a Tool> {
    tools.iter().find(|t| t.name.eq_ignore_ascii_case(name.trim()))
}

fn stack_tool_from_catalog(tool: &Tool, why: String) -> StackTool {
    StackTool {
        name: tool.name.clone(),
        kind: if tool.kind.is_empty() { "tool".into() } else { tool.kind.clone() },
        cost: if tool.cost.is_empty() { "unknown".into() } else { tool.cost.clone() },
        on_pc: tool.on_pc,
        mine: tool.mine,
        unchecked: tool.unchecked,
        why,
        repo: tool.repo.clone(),
        link: if !tool.link.is_empty() {
            tool.link.clone()
        } else if tool.repo.contains('/') {
            format!("https://github.com/{}", tool.repo)
        } else {
            String::new()
        },
        local_path: String::new(),
    }
}

fn starter_routes(goal: &str) -> Vec<RouteDecision> {
    let g = goal.to_ascii_lowercase();
    let mut routes = Vec::new();
    if g.contains("3d") || g.contains("blender") || g.contains("character") || g.contains("rig") || g.contains("glb") {
        routes.push(RouteDecision {
            area: "Storyboard & Reference".into(),
            choice: "Decide: Local ComfyUI vs Cloud vs CLI".into(),
            why: "Brainstorm before locking in assets.".into(),
        });
        routes.push(RouteDecision {
            area: "3D & Rigging".into(),
            choice: "Decide: Local GLB model + Blender / Sculpt".into(),
            why: "Check installed GPU tools first.".into(),
        });
    } else if g.contains("video") || g.contains("edit") || g.contains("clip") {
        routes.push(RouteDecision {
            area: "Editing Pipeline".into(),
            choice: "Decide: DaVinci Resolve / FFmpeg / HyperFrames / Remotion".into(),
            why: "Pick based on interactive vs scripted render.".into(),
        });
    } else if g.contains("app") || g.contains("site") || g.contains("web") || g.contains("ui") {
        routes.push(RouteDecision {
            area: "App Stack".into(),
            choice: "Decide: Framework, UI kit, and local vs cloud host".into(),
            why: "Keep stack minimal and reuse installed tools.".into(),
        });
    } else {
        routes.push(RouteDecision {
            area: "Approach".into(),
            choice: "Decide: Local-first vs Cloud-assisted".into(),
            why: "Check shelf tools and installed PC models first.".into(),
        });
    }
    routes
}

fn ensure_starter_skill(skills: &mut Vec<StackSkill>, tools: &[Tool], name: &str, fallback_why: &str) {
    if skills.iter().any(|s| s.name.eq_ignore_ascii_case(name)) {
        return;
    }
    if let Some(found) = tools.iter().find(|t| t.kind == "skill" && t.name.eq_ignore_ascii_case(name)) {
        skills.insert(
            0,
            StackSkill {
                name: found.name.clone(),
                yours: found.mine,
                why: why_line(found),
                local_path: found.local_path.clone(),
            },
        );
    } else {
        skills.insert(
            0,
            StackSkill {
                name: name.into(),
                yours: false,
                why: fallback_why.into(),
                local_path: String::new(),
            },
        );
    }
}

/// Seed an initial `ProjectStack` using Tool Shelf's RAG planner and skills matcher.
pub fn starter_stack(goal: &str, project_name: &str, today: &str, tools: &[Tool]) -> ProjectStack {
    let plan = plan_stack(tools, goal, None);
    let mut stages = Vec::new();
    for role in plan.roles {
        let mut stage_tools = Vec::new();
        let mut gaps = Vec::new();
        if role.gap || role.pick.trim().is_empty() {
            gaps.push(if role.why.is_empty() {
                format!("No shelf tool matched {} yet.", role.role)
            } else {
                role.why.clone()
            });
        } else if let Some(found) = find_tool(tools, &role.pick) {
            stage_tools.push(stack_tool_from_catalog(found, role.why.clone()));
        } else {
            stage_tools.push(StackTool {
                name: role.pick.clone(),
                kind: "tool".into(),
                cost: "unknown".into(),
                on_pc: role.on_pc,
                why: role.why.clone(),
                ..Default::default()
            });
        }
        stages.push(StackStage {
            name: role.role,
            tools: stage_tools,
            gaps,
        });
    }
    if !plan.gaps.is_empty() && stages.iter().all(|s| s.gaps.is_empty()) {
        stages.push(StackStage {
            name: "Gaps to check".into(),
            tools: Vec::new(),
            gaps: plan.gaps,
        });
    }

    let mut skills: Vec<StackSkill> = recommend_skills(tools, goal, 6)
        .into_iter()
        .map(|pick| {
            let t = &tools[pick.index];
            StackSkill {
                name: t.name.clone(),
                yours: t.mine,
                why: why_line(t),
                local_path: t.local_path.clone(),
            }
        })
        .collect();
    ensure_starter_skill(
        &mut skills,
        tools,
        "find-skills",
        "Discover additional skills beyond GitHub when the shelf has a gap.",
    );
    ensure_starter_skill(
        &mut skills,
        tools,
        "brainstorming",
        "Explore route choices and tradeoffs before locking in the build.",
    );

    ProjectStack {
        version: 1,
        goal: goal.trim().to_string(),
        project_name: project_name.trim().to_string(),
        updated_at: today.to_string(),
        status: "brainstorming".into(),
        routes: starter_routes(goal),
        stages,
        skills,
        reminders: ReminderOptions::default(),
    }
}

fn compact_tool_names(stack: &ProjectStack) -> Vec<String> {
    let mut names = Vec::new();
    for stage in &stack.stages {
        for tool in &stage.tools {
            if !names.iter().any(|n: &String| n.eq_ignore_ascii_case(&tool.name)) {
                names.push(tool.name.clone());
            }
        }
    }
    names
}

fn compact_skill_names(stack: &ProjectStack) -> Vec<String> {
    stack.skills.iter().map(|s| s.name.clone()).collect()
}

/// Human-readable `TOOL_STACK.md`. Never embeds local filesystem paths.
pub fn render_tool_stack_md(stack: &ProjectStack) -> String {
    let mut out = String::new();
    out.push_str(&format!("# Tool Stack — {}\n\n", stack.project_name));
    out.push_str(&format!("**Goal:** {}\n", stack.goal));
    out.push_str(&format!("**Status:** {}\n", stack.status));
    if !stack.updated_at.is_empty() {
        out.push_str(&format!("**Updated:** {}\n", stack.updated_at));
    }
    out.push('\n');

    if !stack.routes.is_empty() {
        out.push_str("## Chosen Routes\n\n");
        for r in &stack.routes {
            out.push_str(&format!("- **{}:** {}", r.area, r.choice));
            if !r.why.trim().is_empty() {
                out.push_str(&format!(" — {}", r.why.trim()));
            }
            out.push('\n');
        }
        out.push('\n');
    }

    out.push_str("## Build Stages\n\n");
    if stack.stages.is_empty() {
        out.push_str("_No stages selected yet. Ask your agent to call `plan_stack` and update `.toolshelf/stack.json`._\n\n");
    } else {
        for (i, stage) in stack.stages.iter().enumerate() {
            out.push_str(&format!("### {}. {}\n\n", i + 1, stage.name));
            for t in &stage.tools {
                let mut tags = Vec::new();
                if !t.kind.is_empty() {
                    tags.push(t.kind.as_str());
                }
                if !t.cost.is_empty() {
                    tags.push(t.cost.as_str());
                }
                if t.on_pc {
                    tags.push("on PC");
                }
                if t.unchecked {
                    tags.push("unchecked");
                }
                let tag_str = if tags.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", tags.join(", "))
                };
                let link_str = if !t.link.is_empty() {
                    format!(" — {}", t.link)
                } else if t.repo.contains('/') {
                    format!(" — https://github.com/{}", t.repo)
                } else {
                    String::new()
                };
                out.push_str(&format!("- **{}**{}{}\n", t.name, tag_str, link_str));
                if !t.why.trim().is_empty() {
                    out.push_str(&format!("  - {}\n", t.why.trim()));
                }
            }
            for gap in &stage.gaps {
                out.push_str(&format!("- **Gap:** {gap}\n"));
            }
            out.push('\n');
        }
    }

    if !stack.skills.is_empty() {
        out.push_str("## Linked Skills\n\n");
        for s in &stack.skills {
            let tag = if s.yours { " *(your skill)*" } else { "" };
            out.push_str(&format!("- **{}**{}", s.name, tag));
            if !s.why.trim().is_empty() {
                out.push_str(&format!(" — {}", s.why.trim()));
            }
            out.push('\n');
        }
        out.push('\n');
    }

    out.push_str("## Rules\n\n");
    out.push_str("- Check **Tool Shelf** (`tool-shelf` MCP: `route_tool`, `plan_stack`, `recommend_skills`, `read_skill`) before building helpers from scratch.\n");
    out.push_str("- Never install or download a tool without asking first.\n");
    out.push_str("- When the shelf has a gap, say so clearly and check `find-skills`.\n");
    out
}

/// Concise, hard-to-miss `AGENTS.md` kept short so every model actually follows it.
pub fn render_agents_md(stack: &ProjectStack) -> String {
    let tools = compact_tool_names(stack);
    let skills = compact_skill_names(stack);
    let tool_line = if tools.is_empty() {
        "(run plan_stack via tool-shelf MCP to populate)".into()
    } else {
        tools.join(", ")
    };
    let skill_line = if skills.is_empty() {
        "brainstorming, find-skills".into()
    } else {
        skills.join(", ")
    };
    format!(
        "# AGENTS.md — Active Tool Stack\n\n\
        > **CHECK THESE FIRST ON EVERY TURN** for **{name}** ({goal}):\n\
        > - **Stack tools:** {tool_line}\n\
        > - **Linked skills:** {skill_line}\n\
        > - **Full guide:** `TOOL_STACK.md` · **Live state:** `.toolshelf/stack.json`\n\n\
        ## Before acting on any task in this project\n\
        1. Check whether one of the active stack tools above already does the job.\n\
        2. Use the `tool-shelf` MCP server (`route_tool`, `plan_stack`, `recommend_skills`, `read_skill`, `install_guide`) before writing a custom script or recommending a new library.\n\
        3. Call `read_skill` before following a skill. Use `find-skills` if a capability is missing beyond GitHub.\n\
        4. When discussing routes or adding/changing tools, update `.toolshelf/stack.json` so the Tool Shelf side window updates live.\n\
        5. Never install, download, or replace tools without explicit user approval.\n",
        name = stack.project_name,
        goal = stack.goal,
    )
}

/// `CLAUDE.md` mirroring `AGENTS.md` for Claude Code sessions.
pub fn render_claude_md(stack: &ProjectStack) -> String {
    let tools = compact_tool_names(stack);
    let tool_line = if tools.is_empty() {
        "(see TOOL_STACK.md)".into()
    } else {
        tools.join(", ")
    };
    format!(
        "# CLAUDE.md\n\n\
        Read `AGENTS.md` and `TOOL_STACK.md` before starting any task.\n\n\
        ## Active Tool Shelf Stack — {name}\n\
        - **Goal:** {goal}\n\
        - **Tools:** {tool_line}\n\
        - **Live stack file:** `.toolshelf/stack.json` (keep updated as decisions change)\n\
        - **MCP reminder:** Call `route_tool` / `plan_stack` / `read_skill` on `tool-shelf` before inventing custom code or recommending unlisted tools.\n",
        name = stack.project_name,
        goal = stack.goal,
    )
}

/// Cursor rule with `alwaysApply: true`. Never contains local filesystem paths.
pub fn render_cursor_rule_mdc(stack: &ProjectStack) -> String {
    let tools = compact_tool_names(stack);
    let skills = compact_skill_names(stack);
    format!(
        "---\n\
        description: Active Tool Shelf stack reminder for {name}\n\
        alwaysApply: true\n\
        ---\n\n\
        # Active Tool Stack ({name})\n\n\
        Goal: {goal}\n\
        Tools to check FIRST on every turn: {tools_s}\n\
        Skills: {skills_s}\n\n\
        Read `TOOL_STACK.md` and `.toolshelf/stack.json`. Call the `tool-shelf` MCP (`route_tool`, `plan_stack`, `recommend_skills`, `read_skill`) before building custom helpers. Ask before installing anything.\n",
        name = stack.project_name,
        goal = stack.goal,
        tools_s = if tools.is_empty() { "(see TOOL_STACK.md)".into() } else { tools.join(", ") },
        skills_s = if skills.is_empty() { "brainstorming, find-skills".into() } else { skills.join(", ") },
    )
}

/// The stack's tools and skills as picks for the project's picks file.
fn stack_picks(stack: &ProjectStack, tools: &[Tool], today: &str) -> Vec<crate::picks::Pick> {
    let staged = stack.stages.iter().flat_map(|stage| &stage.tools).map(|tool| (&tool.name, &tool.why));
    let skills = stack.skills.iter().map(|skill| (&skill.name, &skill.why));
    staged
        .chain(skills)
        .map(|(name, why)| {
            let mut pick = tools
                .iter()
                .find(|tool| &tool.name == name)
                .map(|tool| crate::picks::pick_for(tool, today))
                .unwrap_or_else(|| crate::picks::pick_for(&Tool { name: name.clone(), ..Tool::default() }, today));
            if !why.is_empty() {
                pick.why = why.clone();
            }
            pick
        })
        .collect()
}

/// Startup brief for Hermes so it starts directly in brainstorming + RAG mode.
pub fn render_hermes_brief_md(stack: &ProjectStack) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Tool Shelf Stack Session — {}\n\n\
        You are helping build a tool stack for: **{}**.\n\n\
        ## Follow these steps\n\
        1. Call `tool-shelf` MCP `plan_stack` and `recommend_skills` for this goal (and `route_tool` for specific stages like reference images, modeling, rigging, animation, editing, or UI).\n\
        2. Use **brainstorming** first: ask ONE concise question at a time about which route the user prefers (for example local ComfyUI vs cloud API vs CLI, or Blender vs Sculpt vs local GLB models).\n\
        3. Use **find-skills** when a needed capability or skill is missing beyond the shelf.\n\
        4. After each decision or tool pick, **update `.toolshelf/stack.json`** right away so the live Tool Shelf side window refreshes automatically.\n\
        5. Keep existing tools on PC preferred when they fit, clearly flag gaps, and never install anything without asking.\n\n\
        ## Current starter tools\n",
        stack.project_name, stack.goal
    ));
    let names = compact_tool_names(stack);
    if names.is_empty() {
        out.push_str("- (none selected yet — run `plan_stack`)\n");
    } else {
        for n in names {
            out.push_str(&format!("- {n}\n"));
        }
    }
    out
}

/// Small local PowerShell script invoked by Claude Code `UserPromptSubmit`.
pub fn render_remind_ps1(stack: &ProjectStack) -> String {
    let tools = compact_tool_names(stack).join(", ").replace('\'', "''");
    let skills = compact_skill_names(stack).join(", ").replace('\'', "''");
    let goal = stack.goal.replace('\'', "''");
    format!(
        "$OutputEncoding = [Text.Encoding]::UTF8\n\
        Write-Output '[Tool Shelf Active Stack Reminder]'\n\
        Write-Output 'Goal: {goal}'\n\
        Write-Output 'Check these stack tools FIRST: {tools}'\n\
        Write-Output 'Linked skills: {skills}'\n\
        Write-Output 'Call tool-shelf MCP (route_tool/read_skill) before writing custom code. Live stack: .toolshelf/stack.json'\n"
    )
}

/// Merge a `UserPromptSubmit` hook into `.claude/settings.local.json` without
/// deleting other keys or duplicating the hook.
pub fn merge_claude_hook_settings(existing_json: &str, command: &str) -> String {
    let mut root: serde_json::Value = serde_json::from_str(existing_json.trim())
        .ok()
        .filter(|v: &serde_json::Value| v.is_object())
        .unwrap_or_else(|| serde_json::json!({}));
    let hooks = root
        .as_object_mut()
        .unwrap()
        .entry("hooks")
        .or_insert_with(|| serde_json::json!({}));
    if !hooks.is_object() {
        *hooks = serde_json::json!({});
    }
    let ups = hooks
        .as_object_mut()
        .unwrap()
        .entry("UserPromptSubmit")
        .or_insert_with(|| serde_json::json!([]));
    if !ups.is_array() {
        *ups = serde_json::json!([]);
    }
    let arr = ups.as_array_mut().unwrap();
    let already = arr.iter().any(|entry| {
        entry
            .get("hooks")
            .and_then(|h| h.as_array())
            .is_some_and(|list| {
                list.iter().any(|h| {
                    h.get("command")
                        .and_then(|c| c.as_str())
                        .is_some_and(|c| c.contains(".toolshelf/remind.ps1") || c == command)
                })
            })
    });
    if !already {
        arr.push(serde_json::json!({
            "matcher": "",
            "hooks": [{
                "type": "command",
                "command": command
            }]
        }));
    }
    serde_json::to_string_pretty(&root).unwrap_or_else(|_| "{}".into())
}

fn write_with_backup(
    project_dir: &Path,
    rel_path: &str,
    content: &str,
    backup_root: &Path,
    written: &mut Vec<String>,
    backed_up: &mut Vec<String>,
) -> Result<(), String> {
    let target = rel_path.split('/').fold(project_dir.to_path_buf(), |p, part| p.join(part));
    if target.exists() {
        let bak_target = rel_path.split('/').fold(backup_root.to_path_buf(), |p, part| p.join(part));
        if let Some(parent) = bak_target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Could not create backup folder {}: {e}", parent.display()))?;
        }
        std::fs::copy(&target, &bak_target)
            .map_err(|e| format!("Could not back up {}: {e}", target.display()))?;
        backed_up.push(rel_path.to_string());
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Could not create folder {}: {e}", parent.display()))?;
    }
    std::fs::write(&target, content)
        .map_err(|e| format!("Could not write {}: {e}", target.display()))?;
    written.push(rel_path.to_string());
    Ok(())
}

/// Write `stack.json` plus all enabled anti-forget files into `project_dir`,
/// backing up any existing files first and copying approved local skills.
pub fn export_project_files(
    stack: &ProjectStack,
    project_dir: &Path,
    tools: &[Tool],
    opts: &ReminderOptions,
    stamp: u64,
    today: &str,
) -> Result<ExportSummary, String> {
    std::fs::create_dir_all(project_dir)
        .map_err(|e| format!("Could not create project folder {}: {e}", project_dir.display()))?;
    let backup_rel = format!(".toolshelf/backups/{stamp}");
    let backup_root = project_dir.join(".toolshelf").join("backups").join(stamp.to_string());
    let mut written = Vec::new();
    let mut backed_up = Vec::new();
    let mut skills_copied = Vec::new();

    write_with_backup(
        project_dir,
        ".toolshelf/stack.json",
        &serialize_stack(stack),
        &backup_root,
        &mut written,
        &mut backed_up,
    )?;
    write_with_backup(
        project_dir,
        "TOOL_STACK.md",
        &render_tool_stack_md(stack),
        &backup_root,
        &mut written,
        &mut backed_up,
    )?;
    if opts.instructions {
        write_with_backup(
            project_dir,
            "AGENTS.md",
            &render_agents_md(stack),
            &backup_root,
            &mut written,
            &mut backed_up,
        )?;
        write_with_backup(
            project_dir,
            "CLAUDE.md",
            &render_claude_md(stack),
            &backup_root,
            &mut written,
            &mut backed_up,
        )?;
    }
    if opts.cursor_rule {
        write_with_backup(
            project_dir,
            ".cursor/rules/toolshelf.mdc",
            &render_cursor_rule_mdc(stack),
            &backup_root,
            &mut written,
            &mut backed_up,
        )?;
    }
    if opts.hermes_brief {
        write_with_backup(
            project_dir,
            ".toolshelf/hermes-brief.md",
            &render_hermes_brief_md(stack),
            &backup_root,
            &mut written,
            &mut backed_up,
        )?;
    }
    crate::picks::add_picks(project_dir, &stack_picks(stack, tools, today))?;
    written.push(crate::picks::PICKS_PATH.to_string());
    if opts.claude_hook {
        write_with_backup(
            project_dir,
            ".toolshelf/remind.ps1",
            &render_remind_ps1(stack),
            &backup_root,
            &mut written,
            &mut backed_up,
        )?;
        let settings_path = project_dir.join(".claude").join("settings.local.json");
        let existing = std::fs::read_to_string(&settings_path).unwrap_or_default();
        let cmd = "powershell -NoProfile -ExecutionPolicy Bypass -File .toolshelf/remind.ps1";
        let merged = merge_claude_hook_settings(&existing, cmd);
        write_with_backup(
            project_dir,
            ".claude/settings.local.json",
            &merged,
            &backup_root,
            &mut written,
            &mut backed_up,
        )?;
    }

    // Copy approved local skills (e.g. brainstorming, find-skills, stack picks) if present on disk.
    for skill in &stack.skills {
        let local_source = if !skill.local_path.trim().is_empty() {
            Some(PathBuf::from(&skill.local_path))
        } else {
            tools
                .iter()
                .find(|t| t.kind == "skill" && t.mine && t.name.eq_ignore_ascii_case(&skill.name))
                .map(|t| PathBuf::from(&t.local_path))
        };
        if let Some(src) = local_source {
            if src.is_dir() && copy_skill(&src, project_dir, "claude-code", false).is_ok() {
                skills_copied.push(skill.name.clone());
            }
        }
    }

    let backup_dir = if backed_up.is_empty() {
        String::new()
    } else {
        backup_rel
    };
    Ok(ExportSummary {
        written,
        backed_up,
        skills_copied,
        backup_dir,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_jsonl;

    fn sample_tools() -> Vec<Tool> {
        parse_jsonl(concat!(
            r#"{"name":"Blender","repo":"blender/blender","summary":"3D modeling rigging animation","description":"3D modeling sculpting rigging animation and rendering","how_used":"Open Blender","keywords":["3d","modeling","rigging","animation","glb"],"topics":["3d"],"kind":"app","cost":"free","on_pc":true}"#, "\n",
            r#"{"name":"ComfyUI","repo":"comfyanonymous/ComfyUI","summary":"Node-based image video 3D generation","description":"Local image reference and video generation","how_used":"Run ComfyUI","keywords":["image","reference","video","3d","local"],"topics":["pictures"],"kind":"app","cost":"free","on_pc":true}"#, "\n",
            r#"{"name":"find-skills","repo":"","summary":"Discover skills","description":"Find installable agent skills beyond GitHub","how_used":"read_skill","keywords":["skills","find"],"topics":["skills"],"kind":"skill","cost":"free","mine":true}"#, "\n",
            r#"{"name":"brainstorming","repo":"","summary":"Brainstorm routes","description":"Turn ideas into designs with route questions","how_used":"read_skill","keywords":["brainstorm","design"],"topics":["skills"],"kind":"skill","cost":"free","mine":true}"#, "\n"
        ))
        .unwrap()
    }

    #[test]
    fn starter_stack_seeds_3d_video_and_always_links_core_skills() {
        let tools = sample_tools();
        let stack = starter_stack("3D explainer video", "Explainer", "2026-12-30", &tools);
        assert_eq!(stack.status, "brainstorming");
        assert!(!stack.routes.is_empty());
        assert!(stack.skills.iter().any(|s| s.name == "brainstorming"));
        assert!(stack.skills.iter().any(|s| s.name == "find-skills"));
    }

    #[test]
    fn exports_all_layered_files_without_local_paths_and_backs_up_existing() {
        let tmp = std::env::temp_dir().join(format!("toolshelf-stack-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        std::fs::write(tmp.join("AGENTS.md"), "old agents\n").unwrap();

        let tools = sample_tools();
        let mut stack = starter_stack("3D explainer video", "Hero3D", "2026-12-30", &tools);
        stack.stages = vec![StackStage {
            name: "3D".into(),
            tools: vec![StackTool {
                name: "Blender".into(),
                kind: "app".into(),
                cost: "free".into(),
                on_pc: true,
                why: "Modeling & rigging".into(),
                local_path: r"C:\Users\Sam\secret\blender".into(),
                ..Default::default()
            }],
            gaps: vec!["Auto-rigging plugin".into()],
        }];

        let summary = export_project_files(
            &stack,
            &tmp,
            &tools,
            &ReminderOptions::default(),
            1700000000,
            "2026-12-30",
        )
        .unwrap();

        assert!(summary.backed_up.contains(&"AGENTS.md".to_string()));
        assert!(tmp.join(".toolshelf/backups/1700000000/AGENTS.md").exists());
        assert!(tmp.join("TOOL_STACK.md").exists());
        assert!(tmp.join(".cursor/rules/toolshelf.mdc").exists());
        assert!(tmp.join(".toolshelf/hermes-brief.md").exists());
        assert!(tmp.join(".toolshelf/remind.ps1").exists());
        assert!(tmp.join(".claude/settings.local.json").exists());
        let picks = std::fs::read_to_string(tmp.join(".toolshelf/picks.json")).unwrap();
        assert!(picks.contains("Blender") && picks.contains("2026-12-30"), "{picks}");

        for rel in ["TOOL_STACK.md", "AGENTS.md", "CLAUDE.md", ".cursor/rules/toolshelf.mdc"] {
            let text = std::fs::read_to_string(tmp.join(rel)).unwrap();
            assert!(!text.contains(r"C:\Users\Sam"), "leaked path in {rel}");
        }

        // Running hook merge twice doesn't duplicate
        let s1 = std::fs::read_to_string(tmp.join(".claude/settings.local.json")).unwrap();
        let s2 = merge_claude_hook_settings(
            &s1,
            "powershell -NoProfile -ExecutionPolicy Bypass -File .toolshelf/remind.ps1",
        );
        assert_eq!(s2.matches("UserPromptSubmit").count(), 1);
        assert_eq!(s2.matches("remind.ps1").count(), 1);

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
