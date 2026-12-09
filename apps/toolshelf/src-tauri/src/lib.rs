use shelf_core::{filter_entries, group_entries, parse_jsonl, Tool};
use tauri::webview::PageLoadEvent;
use tauri::Manager;

const BUNDLED: &str = include_str!("../../../../tools.jsonl");
const REFRESH_URL: &str =
    "https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/cursor/shelf-viewer-6ae9/tools.jsonl";

fn tools_from(text: &str) -> Result<Vec<Tool>, String> {
    parse_jsonl(text)
}

#[tauri::command]
fn load_tools() -> Result<Vec<Tool>, String> {
    tools_from(BUNDLED)
}

#[tauri::command]
fn filter_tools(cats: Vec<String>, q: String) -> Result<Vec<Tool>, String> {
    let tools = tools_from(BUNDLED)?;
    Ok(filter_entries(&tools, &cats, &q))
}

#[tauri::command]
fn search_tools(q: String) -> Result<Vec<String>, String> {
    let tools = tools_from(BUNDLED)?;
    let order = shelf_core::fused_search(&tools, &q);
    Ok(order.into_iter().map(|index| tools[index].name.clone()).collect())
}

#[tauri::command]
fn group_tools(cats: Vec<String>) -> Result<Vec<shelf_core::Group>, String> {
    let tools = tools_from(BUNDLED)?;
    Ok(group_entries(&tools, &cats, &[]))
}

#[tauri::command]
fn refresh_tools() -> Result<Vec<Tool>, String> {
    let response = ureq::get(REFRESH_URL)
        .timeout(std::time::Duration::from_secs(8))
        .call()
        .map_err(|err| format!("Using the copy in the app. Refresh did not connect: {err}"))?;
    let text = response
        .into_string()
        .map_err(|err| format!("Using the copy in the app. Refresh did not read: {err}"))?;
    let tools = tools_from(&text)?;
    if tools.is_empty() {
        return Err("Using the copy in the app. Refresh came back empty.".into());
    }
    Ok(tools)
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

#[tauri::command]
fn router_stop() -> Result<String, String> {
    let mut slot = ROUTER.lock().map_err(|err| err.to_string())?;
    if let Some(mut child) = slot.take() {
        let _ = child.kill();
    }
    Ok("off".into())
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
    let url = if repo.starts_with("https://github.com/") || repo.starts_with("https://huggingface.co/") {
        if repo.contains("..") || repo.contains(' ') {
            return Err("That repo link is not usable.".into());
        }
        repo
    } else if repo.contains('/') && !repo.contains("..") && !repo.contains(' ') && !repo.contains(':') {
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
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/32x32.png")) {
                    let _ = window.set_icon(icon);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load_tools,
            filter_tools,
            search_tools,
            group_tools,
            refresh_tools,
            router_start,
            router_stop,
            window_minimize,
            window_maximize,
            window_close,
            open_repo,
            shelf_self_test_result
        ])
        .run(tauri::generate_context!())
        .expect("ToolShelf failed to start");
}
