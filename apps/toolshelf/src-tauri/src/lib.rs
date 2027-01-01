mod commands_extra;
mod commands_picks;
mod pc;

use shelf_core::{
    add_own, cache_dir, choose_tools, mark_on_pc, mcp_launch,
    merge_own, on_pc_path, own_entry, own_path, parse_trending, remove_own,
    render_mcp_config, Tool, TrendRow, Trending, TRENDING_URL,
};
use std::sync::Mutex;
use tauri::webview::PageLoadEvent;
use tauri::Manager;

const BUNDLED: &str = include_str!("../../../../tools.jsonl");

static LIVE: Mutex<Option<Vec<Tool>>> = Mutex::new(None);

pub(crate) fn read_text(path: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

pub(crate) fn remember(tools: Vec<Tool>) -> Vec<Tool> {
    if let Ok(mut slot) = LIVE.lock() {
        *slot = Some(tools.clone());
    }
    tools
}

fn remembered() -> Option<Vec<Tool>> {
    LIVE.lock().ok().and_then(|slot| slot.clone())
}

fn local_override() -> bool {
    if let Ok(path) = std::env::var("TOOLSHELF_JSONL") {
        if read_text(std::path::Path::new(&path)).is_some() {
            return true;
        }
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("tools.jsonl")))
        .is_some_and(|path| read_text(&path).is_some())
}

/// Lay this person's own files over the shared list: the tools they marked
/// as on their PC, the repos they added themselves, and the skills in their
/// own skills folders. With no folder set the last step changes nothing.
fn personalize(tools: &mut Vec<Tool>) {
    if let Some(mine) = read_text(&on_pc_path()) {
        mark_on_pc(tools, &mine);
    }
    if let Some(own) = read_text(&own_path()) {
        merge_own(tools, &own);
    }
    shelf_core::apply_my_skills(tools);
}

/// The list the window shows, with no network: a tools.jsonl from
/// TOOLSHELF_JSONL or beside the exe, then the last list saved from GitHub,
/// then the copy built into the app. `refresh_tools` looks for a newer one.
fn resolve_index() -> Result<Vec<Tool>, String> {
    let env_text = std::env::var("TOOLSHELF_JSONL")
        .ok()
        .and_then(|path| read_text(std::path::Path::new(&path)));
    let beside_text = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("tools.jsonl")))
        .and_then(|path| read_text(&path));
    let saved = shelf_core::list_update::saved_list(&cache_dir());
    let (mut tools, _) =
        choose_tools(BUNDLED, env_text.as_deref(), beside_text.as_deref(), saved.as_deref());
    personalize(&mut tools);
    if tools.is_empty() {
        return Err("The shelf list was empty.".into());
    }
    Ok(tools)
}

pub(crate) fn current_tools() -> Result<Vec<Tool>, String> {
    if let Some(tools) = remembered() {
        return Ok(tools);
    }
    Ok(remember(resolve_index()?))
}

#[tauri::command]
fn load_tools() -> Result<Vec<Tool>, String> {
    current_tools()
}

/// What the main list shows: the filter rules all live in shelf_core.
#[tauri::command]
fn list_view(
    cat: String,
    q: String,
    cost: String,
    meaning: Option<Vec<String>>,
) -> Result<shelf_core::ListView, String> {
    let tools = current_tools()?;
    Ok(shelf_core::list_view(&tools, &cat, &q, &cost, meaning.as_deref()))
}

#[tauri::command]
fn search_tools(q: String) -> Result<Vec<String>, String> {
    let tools = current_tools()?;
    let order = shelf_core::route_order(&tools, &q);
    Ok(order
        .into_iter()
        .map(|index| tools[index].name.clone())
        .collect())
}

/// Names the router's usable() check rejects (a deleted repo). The app's
/// Best pick card never shows them; the plain list still does, with the note.
#[tauri::command]
fn unusable_tools() -> Result<Vec<String>, String> {
    let tools = current_tools()?;
    Ok(tools
        .iter()
        .filter(|tool| !shelf_core::usable(tool))
        .map(|tool| tool.name.clone())
        .collect())
}

/// What a check for a newer list found, for the window to show.
#[derive(serde::Serialize)]
struct ListCheck {
    /// The new shelf, only when the list changed.
    tools: Option<Vec<Tool>>,
    /// One quiet line, or empty when there is nothing to say.
    note: String,
    /// Unix seconds when the list was last known to be the newest.
    as_of: Option<u64>,
}

/// "List updated: 325 tools (+2: UniRig, Mixamo)".
fn update_note(count: usize, added: &[String]) -> String {
    let named = added.iter().take(3).map(String::as_str).collect::<Vec<_>>().join(", ");
    match added.len() {
        0 => format!("List updated: {count} tools"),
        n if n > 3 => format!("List updated: {count} tools (+{n}: {named} and more)"),
        n => format!("List updated: {count} tools (+{n}: {named})"),
    }
}

#[tauri::command(async)]
fn refresh_tools() -> Result<ListCheck, String> {
    use shelf_core::list_update::{updated_at, Refresh};
    let mut check = ListCheck { tools: None, note: String::new(), as_of: updated_at(&cache_dir()) };
    if std::env::var_os("TOOLSHELF_SELF_TEST").is_some() || local_override() {
        return Ok(check);
    }
    match toolshelf_router::catalog::refresh_saved_list(std::time::Duration::from_secs(10)) {
        Refresh::Updated { count, added } => {
            let tools = remember(resolve_index()?);
            let index = tools.clone();
            // Read the new list into the search index now, not on the next search.
            std::thread::spawn(move || shelf_core::route_order(&index, "any tool"));
            check.note = update_note(count, &added);
            check.tools = Some(tools);
        }
        Refresh::NeedsNewApp => check.note = "Update the app for the newest list".into(),
        Refresh::Rejected(why) => eprintln!("The new tool list was refused: {why}"),
        Refresh::Unchanged | Refresh::Offline(_) => {}
    }
    check.as_of = updated_at(&cache_dir());
    Ok(check)
}

pub(crate) fn write_own(text: &str) -> Result<(), String> {
    let path = own_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("{}: {err}", parent.display()))?;
    }
    std::fs::write(&path, text).map_err(|err| format!("{}: {err}", path.display()))
}

/// The GitHub trending lists. A file named in TOOLSHELF_TRENDING wins, then
/// today's copy from GitHub (saved for offline), then the last saved copy.
#[tauri::command]
fn load_trending() -> Result<Trending, String> {
    if let Ok(path) = std::env::var("TOOLSHELF_TRENDING") {
        let named = read_text(std::path::Path::new(&path)).and_then(|text| parse_trending(&text));
        if let Some(lists) = named {
            return Ok(lists);
        }
    }
    let cache = cache_dir().join("trending.json");
    let fetched = ureq::get(TRENDING_URL)
        .set("User-Agent", "ToolShelf")
        .timeout(std::time::Duration::from_secs(6))
        .call()
        .ok()
        .and_then(|response| response.into_string().ok());
    if let Some(text) = fetched {
        if let Some(lists) = parse_trending(&text) {
            if let Some(parent) = cache.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&cache, &text);
            return Ok(lists);
        }
    }
    read_text(&cache)
        .and_then(|text| parse_trending(&text))
        .ok_or_else(|| {
            "Trending did not load. Check your internet connection, then open this view again."
                .to_string()
        })
}

/// Add a trending repo to this person's own list, marked as not checked.
/// Returns the whole shelf so the window can redraw.
#[tauri::command]
fn add_own_tool(row: TrendRow, today: String) -> Result<Vec<Tool>, String> {
    if !row.repo.contains('/') {
        return Err("That repo has no owner/name.".into());
    }
    let mut tools = current_tools()?;
    let line = own_entry(&row, &today, &tools);
    let own = add_own(&read_text(&own_path()).unwrap_or_default(), &line);
    write_own(&own)?;
    merge_own(&mut tools, &line);
    Ok(remember(tools))
}

/// Take a repo back off this person's own list. A checked tool is never removed.
#[tauri::command]
fn remove_own_tool(repo: String) -> Result<Vec<Tool>, String> {
    let own = remove_own(&read_text(&own_path()).unwrap_or_default(), &repo);
    write_own(&own)?;
    let mut tools = current_tools()?;
    tools.retain(|tool| !(tool.unchecked && tool.repo.eq_ignore_ascii_case(&repo)));
    Ok(remember(tools))
}

pub(crate) fn current_launch() -> Result<shelf_core::McpLaunch, String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let dir = exe.parent().ok_or("The app folder could not be found.")?;
    let router = ["ToolShelfRouter.exe", "ToolShelfRouter"]
        .into_iter()
        .map(|name| dir.join(name))
        .find(|path| path.exists())
        .map(|path| path.display().to_string());
    Ok(mcp_launch(router, exe.display().to_string()))
}

#[tauri::command]
fn mcp_config(client: String) -> Result<String, String> {
    Ok(render_mcp_config(&client, &current_launch()?))
}

/// The claude CLI: on PATH, or where its installer puts it.
fn claude_cli() -> std::path::PathBuf {
    let home = std::env::var_os("USERPROFILE").map(std::path::PathBuf::from);
    if let Some(local) = home.map(|home| home.join(".local").join("bin").join("claude.exe")) {
        if local.exists() {
            return local;
        }
    }
    std::path::PathBuf::from("claude")
}

fn run_claude(args: &[String]) -> Result<std::process::Output, String> {
    let mut cmd = std::process::Command::new(claude_cli());
    cmd.args(args);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no console window
    }
    cmd.output()
        .map_err(|err| format!("Claude Code was not found on this PC ({err}). Install it, or use Copy MCP config."))
}

/// Connect the router to Claude in one click. "claude-code" registers it at
/// user scope through the claude CLI. "claude-desktop" backs up and updates
/// claude_desktop_config.json, keeping every other server.
pub(crate) fn add_to_claude_inner(target: &str) -> Result<String, String> {
    let launch = current_launch()?;
    match target {
        "claude-code" => {
            let _ = run_claude(&shelf_core::claude_setup::claude_code_remove_args());
            let out = run_claude(&shelf_core::claude_setup::claude_code_add_args(&launch))?;
            if !out.status.success() {
                let err = String::from_utf8_lossy(&out.stderr);
                return Err(format!("Claude Code said: {}", err.trim()));
            }
            Ok("Added to Claude Code for every project. Start a new Claude Code session to use it.".into())
        }
        "claude-desktop" => {
            let appdata = std::env::var_os("APPDATA").map(std::path::PathBuf::from);
            let local = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from);
            let dirs = shelf_core::claude_setup::desktop_config_dirs(appdata.as_deref(), local.as_deref());
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let written = shelf_core::claude_setup::write_desktop_configs(&dirs, &launch, stamp)?;
            Ok(format!(
                "Added to Claude Desktop ({} file, old copy backed up). Quit and reopen Claude Desktop to use it.",
                written.len()
            ))
        }
        _ => Err("Pick Claude Code or Claude Desktop.".into()),
    }
}

#[tauri::command]
fn add_to_claude(target: String) -> Result<String, String> {
    add_to_claude_inner(&target)
}

fn router_command(launch: &shelf_core::McpLaunch) -> std::process::Command {
    let mut cmd = std::process::Command::new(&launch.command);
    cmd.args(&launch.args).arg("--http");
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no console window
    }
    cmd
}

static ROUTER: std::sync::Mutex<Option<std::process::Child>> = std::sync::Mutex::new(None);

pub(crate) fn router_start_inner() -> Result<String, String> {
    let mut slot = ROUTER.lock().map_err(|err| err.to_string())?;
    if let Some(child) = slot.as_mut() {
        if child.try_wait().map_err(|err| err.to_string())?.is_none() {
            return Ok("on".into());
        }
    }
    let launch = current_launch()?;
    let child = router_command(&launch)
        .spawn()
        .map_err(|err| format!("The router did not start: {err}"))?;
    *slot = Some(child);
    Ok("on".into())
}

#[tauri::command]
fn router_start() -> Result<String, String> {
    router_start_inner()
}

/// Stops the router this app started, if any. Routers started any other way
/// (another ToolShelfRouter.exe copy, a Claude session) are never in `ROUTER`.
fn stop_router() -> Result<(), String> {
    let child = ROUTER.lock().map_err(|err| err.to_string())?.take();
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = child.wait();
    }
    Ok(())
}

#[tauri::command]
fn router_stop() -> Result<String, String> {
    stop_router()?;
    Ok("off".into())
}

/// Closing the app must not leave its router running: an orphan keeps port
/// 8792 and locks target\release\ToolShelfRouter.exe.
fn handle_run_event(event: &tauri::RunEvent) {
    if let tauri::RunEvent::Exit = event {
        let _ = stop_router();
    }
}

#[tauri::command]
fn window_minimize(window: tauri::WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|err| err.to_string())
}

#[tauri::command]
fn window_maximize(window: tauri::WebviewWindow) -> Result<(), String> {
    if window.is_maximized().map_err(|err| err.to_string())? {
        window.unmaximize().map_err(|err| err.to_string())
    } else {
        window.maximize().map_err(|err| err.to_string())
    }
}

#[tauri::command]
fn window_close(window: tauri::WebviewWindow) -> Result<(), String> {
    window.close().map_err(|err| err.to_string())
}

#[tauri::command]
fn open_repo(repo: String) -> Result<(), String> {
    let url =
        if repo.starts_with("https://github.com/") || repo.starts_with("https://huggingface.co/") {
            if repo.contains("..") || repo.contains(' ') {
                return Err("That repo link is not usable.".into());
            }
            repo
        } else if repo.contains('/')
            && !repo.contains("..")
            && !repo.contains(' ')
            && !repo.contains(':')
        {
            format!("https://github.com/{repo}")
        } else {
            return Err("That repo link is not usable.".into());
        };
    browser_command(&url).spawn().map(|_| ()).map_err(|err| err.to_string())
}

/// The command that opens a link in the person's own browser.
fn browser_command(url: &str) -> std::process::Command {
    #[cfg(target_os = "windows")]
    let (program, before): (&str, &[&str]) = ("rundll32", &["url.dll,FileProtocolHandler"]);
    #[cfg(target_os = "macos")]
    let (program, before): (&str, &[&str]) = ("open", &[]);
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let (program, before): (&str, &[&str]) = ("xdg-open", &[]);
    let mut cmd = std::process::Command::new(program);
    cmd.args(before).arg(url);
    cmd
}

// ---- My skills and Project kit ------------------------------------------------
// The logic lives in shelf_core::kit and is tested there. These commands only
// read and write the person's own files and pass the answer to the window.

/// The folder the person's own files live in, for a path that is not set up.
pub(crate) fn home_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(std::path::PathBuf::from)
}

pub(crate) fn write_text(path: &std::path::Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("The disk refused {}: {err}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|err| format!("The disk refused {}: {err}", path.display()))
}

fn my_skills_snapshot() -> shelf_core::kit::MySkillsState {
    let env = std::env::var("TOOLSHELF_SKILLS_DIR").ok();
    let file = read_text(&shelf_core::my_skills_path()).unwrap_or_default();
    shelf_core::kit::my_skills_state(env.as_deref(), &file)
}

/// Read the shelf again so a changed skills folder shows up. The shared list
/// is not fetched again: the saved copy is used.
pub(crate) fn rescan_tools() -> Result<(), String> {
    remember(resolve_index()?);
    Ok(())
}

/// Which skills folders are in use, how many skills each holds, and the total.
#[tauri::command(async)]
fn my_skills_state() -> shelf_core::kit::MySkillsState {
    my_skills_snapshot()
}

/// Ask the person for a folder, save it, and read the shelf again. Returns
/// nothing when they cancel the picker.
#[tauri::command]
async fn my_skills_add_folder(
    window: tauri::WebviewWindow,
) -> Result<Option<shelf_core::kit::MySkillsState>, String> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Pick a folder that holds your skills")
        .set_parent(&window)
        .pick_folder()
        .await;
    let Some(folder) = picked else {
        return Ok(None);
    };
    let path = shelf_core::my_skills_path();
    let text = shelf_core::add_folder(&read_text(&path).unwrap_or_default(), folder.path());
    write_text(&path, &text)?;
    rescan_tools()?;
    Ok(Some(my_skills_snapshot()))
}

/// Add one of the suggested folders. Only called from a click on that suggestion.
#[tauri::command(async)]
fn my_skills_add_suggested(path: String) -> Result<shelf_core::kit::MySkillsState, String> {
    let folder = std::path::PathBuf::from(&path);
    if !folder.is_dir() {
        return Err("That folder is not there any more.".into());
    }
    let file = shelf_core::my_skills_path();
    let text = shelf_core::add_folder(&read_text(&file).unwrap_or_default(), &folder);
    write_text(&file, &text)?;
    rescan_tools()?;
    Ok(my_skills_snapshot())
}

/// Stop reading one saved folder. The folder and its skills are not touched.
#[tauri::command(async)]
fn my_skills_remove_folder(path: String) -> Result<shelf_core::kit::MySkillsState, String> {
    let file = shelf_core::my_skills_path();
    let text = shelf_core::remove_folder(&read_text(&file).unwrap_or_default(), std::path::Path::new(&path));
    write_text(&file, &text)?;
    rescan_tools()?;
    Ok(my_skills_snapshot())
}

#[tauri::command(async)]
fn my_skills_rescan() -> Result<shelf_core::kit::MySkillsState, String> {
    rescan_tools()?;
    Ok(my_skills_snapshot())
}

/// The usual skills folders that exist and hold a skill, and are not in use.
/// Offered only: nothing is added until the person clicks.
#[tauri::command(async)]
fn my_skills_suggestions() -> Vec<shelf_core::kit::FolderSuggestion> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };
    let in_use: Vec<std::path::PathBuf> = my_skills_snapshot()
        .folders
        .iter()
        .map(|folder| std::path::PathBuf::from(&folder.path))
        .collect();
    shelf_core::kit::folder_suggestions(&home, &in_use)
}

/// The agents a skill can be added for, with their names and skills folders.
#[tauri::command]
fn agent_choices() -> Vec<shelf_core::kit::AgentChoice> {
    shelf_core::kit::agent_choices()
}

pub(crate) fn remember_recent(project: &std::path::Path) {
    let path = shelf_core::kit::projects_path();
    let text = shelf_core::kit::remember_project(&read_text(&path).unwrap_or_default(), project);
    let _ = write_text(&path, &text);
}

/// The projects used lately that are still there, newest first.
#[tauri::command(async)]
fn recent_projects() -> Vec<String> {
    let text = read_text(&shelf_core::kit::projects_path()).unwrap_or_default();
    shelf_core::kit::existing_recent(&text)
        .iter()
        .map(|path| path.to_string_lossy().to_string())
        .collect()
}

/// Ask the person for a project folder and remember it. Nothing when they cancel.
#[tauri::command]
async fn pick_project(window: tauri::WebviewWindow) -> Result<Option<String>, String> {
    let picked = rfd::AsyncFileDialog::new()
        .set_title("Pick the project folder")
        .set_parent(&window)
        .pick_folder()
        .await;
    Ok(picked.map(|folder| {
        remember_recent(folder.path());
        folder.path().to_string_lossy().to_string()
    }))
}

/// Copy one skill into a project and record it. A different copy already there
/// comes back as status "conflict" and nothing changes until `replace` is true.
#[tauri::command(async)]
fn add_skill_to_project(
    name: String,
    project: String,
    agent: String,
    replace: bool,
) -> Result<shelf_core::kit::AddResult, String> {
    let tools = current_tools()?;
    let folder = std::path::Path::new(&project);
    let result = shelf_core::kit::add_skill(&tools, &name, folder, &agent, replace)?;
    remember_recent(folder);
    Ok(result)
}

/// Every skill in the project's skills folder for one agent, with its state.
#[tauri::command(async)]
fn project_status(project: String, agent: String) -> Result<Vec<shelf_core::project::ProjectSkill>, String> {
    let tools = current_tools()?;
    Ok(shelf_core::project::project_status(std::path::Path::new(&project), &agent, &tools))
}

/// Bring one out-of-date skill in the project up to the shelf's copy. The old
/// copy is kept.
#[tauri::command(async)]
fn update_project_skill(
    name: String,
    project: String,
    agent: String,
) -> Result<shelf_core::kit::AddResult, String> {
    let tools = current_tools()?;
    shelf_core::kit::update_project_skill(&tools, &name, std::path::Path::new(&project), &agent)
}

/// Skills that fit what the project is, from the same ranking the router uses.
#[tauri::command(async)]
fn project_suggestions(goal: String, project: Option<String>) -> Result<Vec<shelf_core::kit::Suggestion>, String> {
    let tools = current_tools()?;
    let project = project.filter(|path| !path.trim().is_empty());
    Ok(shelf_core::kit::suggest(
        &tools,
        &goal,
        project.as_deref().map(std::path::Path::new),
    ))
}

/// The picks an agent saved in the project, or nothing when it saved none.
#[tauri::command(async)]
fn project_picks(project: String) -> Result<Option<shelf_core::kit::PicksView>, String> {
    let tools = current_tools()?;
    Ok(shelf_core::kit::read_picks(std::path::Path::new(&project), &tools))
}

/// The Send to Claude text for one skill. The window copies it.
#[tauri::command(async)]
fn skill_prompt(name: String, project: Option<String>) -> Result<String, String> {
    let tools = current_tools()?;
    let tool = shelf_core::kit::find_skill(&tools, &name)
        .ok_or_else(|| format!("'{name}' is not a skill on your shelf."))?;
    let project = project.filter(|path| !path.trim().is_empty());
    Ok(shelf_core::kit::skill_prompt(tool, project.as_deref().map(std::path::Path::new)))
}

/// The Ask Claude text for the Project kit. The window copies it.
#[tauri::command]
fn ask_claude_prompt(project: Option<String>, goal: String) -> String {
    let project = project.filter(|path| !path.trim().is_empty());
    shelf_core::kit::ask_claude_prompt(project.as_deref().map(std::path::Path::new), &goal)
}

// ---- Clipboard from Rust ------------------------------------------------------
// The window's own clipboard call fails whenever the window is not focused, so
// copyText falls back to these. clipboard_read and clipboard_restore exist only
// so the self-test can prove the Rust path; outside it they refuse, because the
// window has no business reading what the person copied elsewhere.

/// Put text on the clipboard. Used when the window's own clipboard call failed.
#[tauri::command(async)]
fn clipboard_write(text: String) -> Result<(), String> {
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(text))
        .map_err(|err| format!("The clipboard refused: {err}"))
}

fn self_test_only() -> Result<(), String> {
    if std::env::var_os("TOOLSHELF_SELF_TEST").is_some() {
        Ok(())
    } else {
        Err("That command only runs in the self-test.".into())
    }
}

/// The clipboard's text, or nothing when it holds something else. Self-test only.
#[tauri::command(async)]
fn clipboard_read() -> Result<Option<String>, String> {
    self_test_only()?;
    Ok(arboard::Clipboard::new().ok().and_then(|mut clipboard| clipboard.get_text().ok()))
}

/// Put back what the clipboard held before the self-test: its text, or empty.
#[tauri::command(async)]
fn clipboard_restore(text: Option<String>) -> Result<(), String> {
    self_test_only()?;
    let mut clipboard = arboard::Clipboard::new().map_err(|err| err.to_string())?;
    match text {
        Some(text) => clipboard.set_text(text),
        None => clipboard.clear(),
    }
    .map_err(|err| err.to_string())
}

#[tauri::command]
fn shelf_self_test_result(ok: bool, detail: String, app: tauri::AppHandle) {
    if std::env::var_os("TOOLSHELF_SELF_TEST").is_none() {
        return;
    }
    let path = std::env::temp_dir().join("toolshelf-shelf-self-test.txt");
    let _ = std::fs::write(&path, format!("ok={ok}\n{detail}\n"));
    app.exit(if ok { 0 } else { 2 });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .on_page_load(|webview, payload| {
            if std::env::var_os("TOOLSHELF_SELF_TEST").is_none() {
                return;
            }
            if payload.event() != PageLoadEvent::Finished {
                return;
            }
            let _ = webview.eval(include_str!("../shelf_self_test.js"));
        })
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                if let Ok(icon) =
                    tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png"))
                {
                    let _ = window.set_icon(icon);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_tools,
            list_view,
            search_tools,
            unusable_tools,
            refresh_tools,
            load_trending,
            add_own_tool,
            remove_own_tool,
            mcp_config,
            add_to_claude,
            router_start,
            router_stop,
            window_minimize,
            window_maximize,
            window_close,
            open_repo,
            my_skills_state,
            my_skills_add_folder,
            my_skills_add_suggested,
            my_skills_remove_folder,
            my_skills_rescan,
            my_skills_suggestions,
            agent_choices,
            recent_projects,
            pick_project,
            add_skill_to_project,
            project_status,
            update_project_skill,
            project_suggestions,
            project_picks,
            skill_prompt,
            ask_claude_prompt,
            clipboard_write,
            clipboard_read,
            clipboard_restore,
            shelf_self_test_result,
            pc::pc_scan,
            pc::pc_save,
            commands_picks::project_add_picks,
            commands_picks::project_remove_picks,
            commands_picks::agent_prompt,
            commands_picks::project_stack_prompt,
            commands_picks::install_guide_text,
            commands_extra::fetch_tool_link,
            commands_extra::autofill_tool_ai,
            commands_extra::save_manual_tool,
            commands_extra::agent_profiles_get,
            commands_extra::agent_profiles_detect,
            commands_extra::agent_profiles_save,
            commands_extra::agent_from_launcher,
            commands_extra::pick_launcher_file,
            commands_extra::pick_mcp_config,
            commands_extra::link_agent_mcp,
            commands_extra::launch_agent_with_stack,
            commands_extra::stack_active_state,
            commands_extra::stack_open_window,
            commands_extra::stack_init,
            commands_extra::stack_read,
            commands_extra::stack_write,
            commands_extra::stack_export,
            commands_extra::stack_open_folder
        ])
        .build(tauri::generate_context!())
        .expect("ToolShelf failed to start")
        .run(|_app, event| handle_run_event(&event));
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn pid_alive(pid: u32) -> bool {
        let out = std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .expect("tasklist runs");
        String::from_utf8_lossy(&out.stdout).contains(&pid.to_string())
    }

    #[test]
    fn router_command_falls_back_to_app_exe_with_router_and_http() {
        let standalone = shelf_core::mcp_launch(
            Some(r"C:\Tools\ToolShelfRouter.exe".into()),
            r"C:\Tools\ToolShelf.exe".into(),
        );
        let cmd = router_command(&standalone);
        assert_eq!(cmd.get_program(), r"C:\Tools\ToolShelfRouter.exe");
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), vec!["--http"]);

        let merged = shelf_core::mcp_launch(None, r"C:\Tools\ToolShelf.exe".into());
        let cmd = router_command(&merged);
        assert_eq!(cmd.get_program(), r"C:\Tools\ToolShelf.exe");
        assert_eq!(cmd.get_args().collect::<Vec<_>>(), vec!["--router", "--http"]);
    }

    /// `cmd /C start` ends a link at `&` and runs the rest as a command.
    #[test]
    fn a_link_reaches_the_browser_whole() {
        let url = "https://github.com/owner/repo/issues/new?template=a.yml&title=Add%3A+X";
        let cmd = browser_command(url);
        assert_ne!(cmd.get_program(), "cmd");
        assert_eq!(cmd.get_args().last().unwrap(), url);
    }

    #[test]
    fn app_exit_stops_the_router_it_started() {
        let child = std::process::Command::new("ping")
            .args(["-n", "120", "127.0.0.1"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .expect("stand-in router starts");
        let pid = child.id();
        *ROUTER.lock().unwrap() = Some(child);
        assert!(pid_alive(pid));

        handle_run_event(&tauri::RunEvent::Exit);

        assert!(ROUTER.lock().unwrap().is_none());
        assert!(!pid_alive(pid), "router {pid} still running after the app exited");
    }
}
