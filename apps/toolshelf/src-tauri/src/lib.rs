use shelf_core::{
    add_own, cache_dir, choose_tools, group_entries, mark_on_pc, mcp_launch,
    merge_own, on_pc_path, own_entry, own_path, parse_jsonl, parse_trending, remove_own,
    render_mcp_config, Tool, TrendRow, Trending, REFRESH_URL, TRENDING_URL,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::webview::PageLoadEvent;
use tauri::Manager;

const BUNDLED: &str = include_str!("../../../../tools.jsonl");

static LIVE: Mutex<Option<Vec<Tool>>> = Mutex::new(None);
static FRESH: AtomicBool = AtomicBool::new(false);

fn read_text(path: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

fn remember(tools: Vec<Tool>) -> Vec<Tool> {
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

fn fetch_remote() -> Result<String, String> {
    let response = ureq::get(REFRESH_URL)
        .set("User-Agent", "ToolShelf")
        .timeout(std::time::Duration::from_secs(6))
        .call()
        .map_err(|err| format!("Using the copy in the app. Refresh did not connect: {err}"))?;
    response
        .into_string()
        .map_err(|err| format!("Using the copy in the app. Refresh did not read: {err}"))
}

fn write_cache(text: &str) {
    let path = cache_dir().join("tools.jsonl");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, text);
}

/// Lay this person's own files over the shared list: the tools they marked
/// as on their PC, and the repos they added themselves.
fn personalize(tools: &mut Vec<Tool>) {
    if let Some(mine) = read_text(&on_pc_path()) {
        mark_on_pc(tools, &mine);
    }
    if let Some(own) = read_text(&own_path()) {
        merge_own(tools, &own);
    }
}

/// The list the window shows. A tools.jsonl from TOOLSHELF_JSONL or beside
/// the exe wins. Otherwise GitHub main is fetched (and cached for offline),
/// then the cache, then the copy built into the app.
fn resolve_index(allow_network: bool) -> Result<Vec<Tool>, String> {
    let env_text = std::env::var("TOOLSHELF_JSONL")
        .ok()
        .and_then(|path| read_text(std::path::Path::new(&path)));
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("tools.jsonl")));
    let beside_text = beside.as_ref().and_then(|path| read_text(path));
    let remote_text = if allow_network && env_text.is_none() && beside_text.is_none() {
        fetch_remote().ok()
    } else {
        None
    };
    let cache_text = read_text(&cache_dir().join("tools.jsonl"));
    let (mut tools, origin) = choose_tools(
        BUNDLED,
        env_text.as_deref(),
        beside_text.as_deref(),
        remote_text.as_deref(),
        cache_text.as_deref(),
    );
    personalize(&mut tools);
    if origin == "remote" {
        if let Some(text) = &remote_text {
            write_cache(text);
        }
        FRESH.store(true, Ordering::Relaxed);
    }
    if tools.is_empty() {
        return Err("The shelf list was empty.".into());
    }
    Ok(tools)
}

fn current_tools() -> Result<Vec<Tool>, String> {
    if let Some(tools) = remembered() {
        return Ok(tools);
    }
    let self_test = std::env::var_os("TOOLSHELF_SELF_TEST").is_some();
    Ok(remember(resolve_index(!self_test)?))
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

#[tauri::command]
fn group_tools(cats: Vec<String>) -> Result<Vec<shelf_core::Group>, String> {
    let tools = current_tools()?;
    Ok(group_entries(&tools, &cats, &[]))
}

#[tauri::command]
fn refresh_tools() -> Result<Vec<Tool>, String> {
    if std::env::var_os("TOOLSHELF_SELF_TEST").is_some()
        || local_override()
        || FRESH.load(Ordering::Relaxed)
    {
        return current_tools();
    }
    let text = fetch_remote()?;
    let mut tools = parse_jsonl(&text)
        .map_err(|err| format!("Using the copy in the app. Refresh did not parse: {err}"))?;
    personalize(&mut tools);
    if tools.is_empty() {
        return Err("Using the copy in the app. Refresh came back empty.".into());
    }
    write_cache(&text);
    FRESH.store(true, Ordering::Relaxed);
    Ok(remember(tools))
}

fn write_own(text: &str) -> Result<(), String> {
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

fn current_launch() -> Result<shelf_core::McpLaunch, String> {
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
#[tauri::command]
fn add_to_claude(target: String) -> Result<String, String> {
    let launch = current_launch()?;
    match target.as_str() {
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

fn router_binary() -> Result<std::path::PathBuf, String> {
    let exe = std::env::current_exe().map_err(|err| err.to_string())?;
    let dir = exe.parent().ok_or("The app folder could not be found.")?;
    for name in ["ToolShelfRouter.exe", "ToolShelfRouter"] {
        let path = dir.join(name);
        if path.exists() {
            return Ok(path);
        }
    }
    Err("ToolShelfRouter is not next to ToolShelf.exe.".into())
}

static ROUTER: std::sync::Mutex<Option<std::process::Child>> = std::sync::Mutex::new(None);

#[tauri::command]
fn router_start() -> Result<String, String> {
    let mut slot = ROUTER.lock().map_err(|err| err.to_string())?;
    if let Some(child) = slot.as_mut() {
        if child.try_wait().map_err(|err| err.to_string())?.is_none() {
            return Ok("on".into());
        }
    }
    let child = std::process::Command::new(router_binary()?)
        .arg("--http")
        .spawn()
        .map_err(|err| format!("The router did not start: {err}"))?;
    *slot = Some(child);
    Ok("on".into())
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
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut cmd = std::process::Command::new("cmd");
        cmd.args(["/C", "start", "", &url]);
        cmd
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut cmd = std::process::Command::new("open");
        cmd.arg(&url);
        cmd
    };
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let mut cmd = {
        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(&url);
        cmd
    };
    cmd.spawn().map(|_| ()).map_err(|err| err.to_string())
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
            group_tools,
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
            shelf_self_test_result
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
