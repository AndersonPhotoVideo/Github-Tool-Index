use shelf_core::{parse_jsonl, Tool};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const BUNDLED: &str = include_str!("../../../../tools.jsonl");
const REFRESH_URL: &str =
    "https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/main/tools.jsonl";

fn usable(text: &str) -> Option<Vec<Tool>> {
    let tools = parse_jsonl(text).ok()?;
    if tools.is_empty() { None } else { Some(tools) }
}

fn read_file(path: &std::path::Path) -> Option<Vec<Tool>> {
    let text = std::fs::read_to_string(path).ok()?;
    usable(&text)
}

/// Same bundled index the desktop app ships. A tools.jsonl next to the
/// router, or TOOLSHELF_JSONL, replaces it. main's tools.jsonl is tried
/// after that and kept only when it parses. The repo is private, so that
/// fetch usually fails and the built-in copy is used.
pub fn load_index() -> Arc<Vec<Tool>> {
    if let Ok(path) = std::env::var("TOOLSHELF_JSONL") {
        if let Some(tools) = read_file(PathBuf::from(path).as_path()) {
            tracing::info!("router index from TOOLSHELF_JSONL ({} tools)", tools.len());
            return Arc::new(tools);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let path = dir.join("tools.jsonl");
            if let Some(tools) = read_file(&path) {
                tracing::info!("router index from {} ({} tools)", path.display(), tools.len());
                return Arc::new(tools);
            }
        }
    }
    if let Some(tools) = fetch_remote() {
        tracing::info!("router index refreshed from GitHub ({} tools)", tools.len());
        return Arc::new(tools);
    }
    let tools = usable(BUNDLED).unwrap_or_default();
    tracing::info!("router index from the copy built into the app ({} tools)", tools.len());
    Arc::new(tools)
}

fn fetch_remote() -> Option<Vec<Tool>> {
    let response = ureq::get(REFRESH_URL).timeout(Duration::from_secs(4)).call().ok()?;
    let text = response.into_string().ok()?;
    usable(&text)
}
