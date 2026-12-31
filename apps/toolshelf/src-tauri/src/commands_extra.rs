//! Extra Tauri commands for Part 1 (Add by link / post), Part 2 (Link & launch
//! local agent), and Part 3 (Stack Builder pop-out side window + live watch).

use crate::{
    add_to_claude_inner, current_launch, current_tools, home_dir, read_text, remember,
    remember_recent, router_start_inner, write_own, write_text,
};
use shelf_core::{
    add_own, agents_path, autofill_request, build_launch_spec, build_manual_entry, classify_input,
    default_ai_endpoint, detect_agents, draft_from_post, export_project_files, load_agents,
    merge_own, own_path, parse_autofill_response, parse_github_repo, parse_html_meta, read_stack,
    save_agents, serialize_stack, stack_file_path, starter_stack, upsert_hermes_mcp_yaml,
    validate_public_url, AgentProfile, ExportSummary, InputKind, ProjectStack, ReminderOptions,
    Tool, ToolDraft,
};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

const MAX_FETCH_BYTES: u64 = 512 * 1024;

static STACK_PROJECT: Mutex<Option<String>> = Mutex::new(None);
static STACK_THEME: Mutex<Option<String>> = Mutex::new(None);
static WATCHER_RUNNING: AtomicBool = AtomicBool::new(false);

fn unix_stamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn desktop_dir() -> Option<PathBuf> {
    home_dir().map(|h| h.join("Desktop"))
}

fn local_appdata_str() -> Option<String> {
    std::env::var("LOCALAPPDATA").ok().filter(|s| !s.trim().is_empty())
}

fn fetch_limited(url: &str, accept: &str) -> Result<String, String> {
    let safe = validate_public_url(url)?;
    let resp = ureq::get(&safe)
        .set("User-Agent", "ToolShelf")
        .set("Accept", accept)
        .timeout(Duration::from_secs(8))
        .call()
        .map_err(|e| format!("Could not reach that link: {e}"))?;
    let mut buf = String::new();
    resp.into_reader()
        .take(MAX_FETCH_BYTES)
        .read_to_string(&mut buf)
        .map_err(|e| format!("Could not read that page: {e}"))?;
    Ok(buf)
}

// ---- Part 1: Add tool by link, website, or saved post -----------------------

#[tauri::command(async)]
pub fn fetch_tool_link(raw: String) -> Result<ToolDraft, String> {
    let parsed = classify_input(&raw);
    match parsed.kind {
        InputKind::GitHubRepo => {
            let api_url = format!("https://api.github.com/repos/{}", parsed.repo);
            let json = fetch_limited(&api_url, "application/vnd.github+json")?;
            parse_github_repo(&json, &parsed.repo)
        }
        InputKind::HuggingFace | InputKind::Website => {
            let html = fetch_limited(&parsed.primary_url, "text/html,application/xhtml+xml")?;
            Ok(parse_html_meta(&html, &parsed.primary_url))
        }
        InputKind::SavedPost => {
            let mut draft = draft_from_post(&parsed);
            if !parsed.repo.is_empty() {
                let api_url = format!("https://api.github.com/repos/{}", parsed.repo);
                if let Ok(json) = fetch_limited(&api_url, "application/vnd.github+json") {
                    if let Ok(mut gh) = parse_github_repo(&json, &parsed.repo) {
                        if !parsed.note_text.trim().is_empty() {
                            gh.source_note = "Added from saved post with GitHub link.".into();
                        }
                        return Ok(gh);
                    }
                }
            } else if !parsed.primary_url.is_empty() {
                if let Ok(html) = fetch_limited(&parsed.primary_url, "text/html,application/xhtml+xml") {
                    let mut web = parse_html_meta(&html, &parsed.primary_url);
                    if !draft.description.is_empty() {
                        web.description = format!("{}\n\n{}", web.description, draft.description)
                            .trim()
                            .to_string();
                    }
                    web.source_note = "Added from saved post.".into();
                    return Ok(web);
                }
            }
            draft.source_note = "Added from saved post.".into();
            Ok(draft)
        }
    }
}

fn discover_local_model(base_url: &str) -> String {
    let url = format!("{}/models", base_url.trim_end_matches('/'));
    let Ok(resp) = ureq::get(&url).timeout(Duration::from_secs(3)).call() else {
        return "local".into();
    };
    let Ok(text) = resp.into_string() else {
        return "local".into();
    };
    serde_json::from_str::<serde_json::Value>(&text)
        .ok()
        .and_then(|v| v.pointer("/data/0/id").and_then(|id| id.as_str()).map(str::to_string))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "local".into())
}

#[tauri::command(async)]
pub fn autofill_tool_ai(
    draft: ToolDraft,
    raw_input: String,
    endpoint: Option<String>,
    model: Option<String>,
) -> Result<ToolDraft, String> {
    let base = endpoint
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            let saved = read_text(&agents_path()).unwrap_or_default();
            load_agents(&saved)
                .into_iter()
                .find(|p| p.is_default)
                .map(|p| p.ai_endpoint)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(default_ai_endpoint)
        });
    let base_clean = base.trim().trim_end_matches('/');
    if !(base_clean.starts_with("http://") || base_clean.starts_with("https://")) {
        return Err("AI endpoint must start with http:// or https://.".into());
    }
    let chosen_model = model
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| discover_local_model(base_clean));
    let payload = autofill_request(&draft, &raw_input, &chosen_model);
    let url = format!("{base_clean}/chat/completions");
    let resp = ureq::post(&url)
        .set("Content-Type", "application/json")
        .timeout(Duration::from_secs(35))
        .send_string(&payload.to_string())
        .map_err(|e| {
            format!("Local AI did not answer at {base_clean} ({e}). Start Qwen4/Ollama or edit fields by hand.")
        })?;
    let body = resp
        .into_string()
        .map_err(|e| format!("Could not read local AI response: {e}"))?;
    parse_autofill_response(&body, &draft)
}

#[tauri::command(async)]
pub fn save_manual_tool(
    draft: ToolDraft,
    today: String,
    app: tauri::AppHandle,
) -> Result<Vec<Tool>, String> {
    if draft.name.trim().is_empty() && draft.repo.trim().is_empty() && draft.link.trim().is_empty() {
        return Err("Give the tool a name, repo, or link before saving.".into());
    }
    if draft.repo.trim().is_empty() && draft.link.trim().is_empty() {
        return Err("Include a GitHub repo or a website link so you can open it later.".into());
    }
    let mut tools = current_tools()?;
    let line = build_manual_entry(&draft, &today, &tools);
    let own = add_own(&read_text(&own_path()).unwrap_or_default(), &line);
    write_own(&own)?;
    merge_own(&mut tools, &line);
    let updated = remember(tools);
    let _ = app.emit("tools-updated", ());
    Ok(updated)
}

// ---- Part 2: Saved agent profiles, MCP link & launch ------------------------

fn current_profiles() -> Vec<AgentProfile> {
    let saved = load_agents(&read_text(&agents_path()).unwrap_or_default());
    if !saved.is_empty() {
        return saved;
    }
    let desktop = desktop_dir().unwrap_or_else(|| PathBuf::from("."));
    detect_agents(&desktop, local_appdata_str().as_deref())
}

#[tauri::command(async)]
pub fn agent_profiles_get() -> Vec<AgentProfile> {
    current_profiles()
}

#[tauri::command(async)]
pub fn agent_profiles_detect() -> Vec<AgentProfile> {
    let desktop = desktop_dir().unwrap_or_else(|| PathBuf::from("."));
    let mut detected = detect_agents(&desktop, local_appdata_str().as_deref());
    let existing = load_agents(&read_text(&agents_path()).unwrap_or_default());
    for profile in existing {
        if profile.kind == "custom" && !detected.iter().any(|d| d.id == profile.id) {
            detected.push(profile);
        }
    }
    detected
}

#[tauri::command(async)]
pub fn agent_profiles_save(profiles: Vec<AgentProfile>) -> Result<Vec<AgentProfile>, String> {
    if profiles.is_empty() {
        return Err("Keep at least one agent profile.".into());
    }
    let text = save_agents(&profiles);
    write_text(&agents_path(), &text)?;
    Ok(profiles)
}

#[tauri::command]
pub async fn pick_launcher_file(window: tauri::WebviewWindow) -> Result<Option<String>, String> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Pick your agent launcher (.cmd, .ps1, or .exe)")
        .add_filter("Launchers", &["cmd", "bat", "ps1", "exe"])
        .set_parent(&window)
        .pick_file()
        .await;
    Ok(picked.map(|f| f.path().to_string_lossy().to_string()))
}

#[tauri::command(async)]
pub fn link_agent_mcp(profile_id: String) -> Result<String, String> {
    let profiles = current_profiles();
    let profile = profiles
        .iter()
        .find(|p| p.id == profile_id)
        .or_else(|| profiles.iter().find(|p| p.is_default))
        .ok_or_else(|| "Pick an agent profile first.".to_string())?;
    let launch = current_launch()?;

    match profile.kind.as_str() {
        "hermes-qwen" => {
            let local = local_appdata_str()
                .ok_or_else(|| "LOCALAPPDATA is not set on this computer.".to_string())?;
            let qwen_cfg = PathBuf::from(&local)
                .join("hermes")
                .join("profiles")
                .join("qwen")
                .join("config.yaml");
            let fallback_cfg = PathBuf::from(&local).join("hermes").join("config.yaml");
            let target = if qwen_cfg.exists() { qwen_cfg } else { fallback_cfg };
            if let Some(parent) = target.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Could not reach Hermes folder {}: {e}", parent.display()))?;
            }
            let existing = std::fs::read_to_string(&target).unwrap_or_default();
            if target.exists() {
                let bak = target.with_file_name(format!("config.yaml.bak-toolshelf-{}", unix_stamp()));
                let _ = std::fs::copy(&target, &bak);
            }
            let updated = upsert_hermes_mcp_yaml(&existing, &launch);
            write_text(&target, &updated)?;
            Ok(format!(
                "Linked tool-shelf MCP in Hermes ({}). Old config backed up.",
                target.file_name().unwrap_or_default().to_string_lossy()
            ))
        }
        "claude-code" => add_to_claude_inner("claude-code"),
        "codex" => Ok(
            "Use Copy MCP config (Codex selected) and paste it into ~/.codex/config.toml."
                .into(),
        ),
        "cursor" => Ok(
            "Use Copy MCP config (Cursor selected) and paste it into .cursor/mcp.json."
                .into(),
        ),
        _ => Ok(format!(
            "Saved {}. Make sure the router is on (http://127.0.0.1:8792/mcp) or use Copy MCP config.",
            profile.label
        )),
    }
}

#[tauri::command(async)]
pub fn launch_agent_with_stack(profile_id: Option<String>, project: String) -> Result<String, String> {
    let project_path = Path::new(&project);
    if !project_path.is_dir() {
        return Err("Pick an existing project folder first.".into());
    }
    let _ = router_start_inner();

    let profiles = current_profiles();
    let profile = profile_id
        .as_deref()
        .and_then(|id| profiles.iter().find(|p| p.id == id))
        .or_else(|| profiles.iter().find(|p| p.is_default))
        .or_else(|| profiles.first())
        .ok_or_else(|| "No agent profile configured. Click Link agent first.".to_string())?;

    let spec = build_launch_spec(profile, project_path, None, local_appdata_str().as_deref())?;

    #[cfg(target_os = "windows")]
    {
        if profile.kind == "hermes-qwen" {
            std::process::Command::new(&spec.program)
                .args(&spec.args)
                .current_dir(&spec.cwd)
                .spawn()
                .map_err(|e| format!("Could not start {}: {e}", profile.label))?;
        } else if profile.kind == "cursor" {
            std::process::Command::new(&spec.program)
                .args(&spec.args)
                .current_dir(&spec.cwd)
                .spawn()
                .map_err(|e| format!("Could not start Cursor: {e}"))?;
        } else {
            let mut cmd = std::process::Command::new("powershell.exe");
            let prog = spec.program.replace('\'', "''");
            let quoted_args: Vec<String> = spec
                .args
                .iter()
                .map(|a| format!("'{}'", a.replace('\'', "''")))
                .collect();
            let dir = spec.cwd.replace('\'', "''");
            let inner = if quoted_args.is_empty() {
                format!("Set-Location -LiteralPath '{dir}'; & '{prog}'")
            } else {
                format!("Set-Location -LiteralPath '{dir}'; & '{prog}' {}", quoted_args.join(" "))
            };
            cmd.args(["-NoExit", "-ExecutionPolicy", "Bypass", "-Command", &inner])
                .current_dir(&spec.cwd)
                .spawn()
                .map_err(|e| format!("Could not start {}: {e}", profile.label))?;
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::process::Command::new(&spec.program)
            .args(&spec.args)
            .current_dir(&spec.cwd)
            .spawn()
            .map_err(|e| format!("Could not start {}: {e}", profile.label))?;
    }

    remember_recent(project_path);
    Ok(format!("Started {} in {}.", profile.label, project_path.display()))
}

// ---- Part 3: Stack Builder pop-out side window & live file watch ------------

fn file_signature(path: &Path) -> Option<(u64, SystemTime)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.len(), meta.modified().ok()?))
}

fn ensure_stack_watcher(app: tauri::AppHandle) {
    if WATCHER_RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let mut last_path = String::new();
        let mut last_sig: Option<(u64, SystemTime)> = None;
        loop {
            std::thread::sleep(Duration::from_millis(750));
            if app.get_webview_window("stack").is_none() {
                WATCHER_RUNNING.store(false, Ordering::SeqCst);
                break;
            }
            let current = STACK_PROJECT
                .lock()
                .ok()
                .and_then(|s| s.clone())
                .unwrap_or_default();
            if current.is_empty() {
                continue;
            }
            let path = stack_file_path(Path::new(&current));
            let sig = file_signature(&path);
            if current != last_path || sig != last_sig {
                last_path = current.clone();
                last_sig = sig;
                if sig.is_some() {
                    if let Ok(stack) = read_stack(Path::new(&current)) {
                        let _ = app.emit_to("stack", "stack-updated", stack);
                    }
                }
            }
        }
    });
}

#[tauri::command(async)]
pub fn stack_active_state() -> serde_json::Value {
    let project = STACK_PROJECT.lock().ok().and_then(|s| s.clone()).unwrap_or_default();
    let theme = STACK_THEME
        .lock()
        .ok()
        .and_then(|s| s.clone())
        .unwrap_or_else(|| "dark".into());
    serde_json::json!({ "project": project, "theme": theme })
}

#[tauri::command]
pub async fn stack_open_window(
    app: tauri::AppHandle,
    project: String,
    goal: Option<String>,
    today: Option<String>,
    theme: Option<String>,
) -> Result<String, String> {
    let project_path = Path::new(&project);
    if !project_path.exists() {
        std::fs::create_dir_all(project_path)
            .map_err(|e| format!("Could not create project folder {}: {e}", project_path.display()))?;
    }
    remember_recent(project_path);

    let stack_path = stack_file_path(project_path);
    if !stack_path.exists() {
        if let Some(g) = goal.filter(|s| !s.trim().is_empty()) {
            let tools = current_tools()?;
            let name = project_path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Project".into());
            let day = today.unwrap_or_default();
            let seeded = starter_stack(&g, &name, &day, &tools);
            write_text(&stack_path, &serialize_stack(&seeded))?;
        }
    }

    if let Ok(mut slot) = STACK_PROJECT.lock() {
        *slot = Some(project.clone());
    }
    if let Some(t) = theme {
        if let Ok(mut slot) = STACK_THEME.lock() {
            *slot = Some(t);
        }
    }

    if let Some(win) = app.get_webview_window("stack") {
        let _ = win.show();
        let _ = win.set_focus();
        let _ = app.emit_to("stack", "stack-context-changed", serde_json::json!({ "project": project }));
        ensure_stack_watcher(app);
        return Ok("focused".into());
    }

    let mut builder = WebviewWindowBuilder::new(&app, "stack", WebviewUrl::App("stack.html".into()))
        .title("Stack Builder")
        .inner_size(440.0, 860.0)
        .min_inner_size(340.0, 520.0)
        .decorations(false)
        .resizable(true)
        .shadow(true);

    if let Some(main_win) = app.get_webview_window("main") {
        if let Ok(Some(monitor)) = main_win.current_monitor() {
            let scale = monitor.scale_factor();
            let size = monitor.size();
            let pos = monitor.position();
            let logical_w = (size.width as f64) / scale;
            let logical_x = (pos.x as f64) / scale;
            let logical_y = (pos.y as f64) / scale;
            let x = (logical_x + logical_w - 460.0).max(logical_x);
            let y = logical_y + 40.0;
            builder = builder.position(x, y);
        }
    }

    builder
        .build()
        .map_err(|e| format!("Could not open Stack Builder window: {e}"))?;
    ensure_stack_watcher(app);
    Ok("opened".into())
}

#[tauri::command(async)]
pub fn stack_init(project: String, goal: String, today: String) -> Result<ProjectStack, String> {
    let tools = current_tools()?;
    let project_path = Path::new(&project);
    let name = project_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "Project".into());
    let stack = starter_stack(&goal, &name, &today, &tools);
    write_text(&stack_file_path(project_path), &serialize_stack(&stack))?;
    Ok(stack)
}

#[tauri::command(async)]
pub fn stack_read(project: String) -> Result<ProjectStack, String> {
    read_stack(Path::new(&project))
}

#[tauri::command(async)]
pub fn stack_write(project: String, stack: ProjectStack) -> Result<ProjectStack, String> {
    write_text(&stack_file_path(Path::new(&project)), &serialize_stack(&stack))?;
    Ok(stack)
}

#[tauri::command(async)]
pub fn stack_export(
    project: String,
    stack: ProjectStack,
    opts: ReminderOptions,
    today: String,
) -> Result<ExportSummary, String> {
    let tools = current_tools()?;
    export_project_files(&stack, Path::new(&project), &tools, &opts, unix_stamp(), &today)
}

#[tauri::command]
pub fn stack_open_folder(project: String) -> Result<(), String> {
    let path = Path::new(&project);
    if !path.is_dir() {
        return Err("That project folder does not exist.".into());
    }
    #[cfg(target_os = "windows")]
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("open")
        .arg(path)
        .spawn()
        .map_err(|e| e.to_string())?;
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    std::process::Command::new("xdg-open")
        .arg(path)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
