use shelf_core::{
    apply_my_skills, cache_dir, choose_tools, mark_on_pc, merge_own, on_pc_path, own_path,
    parse_jsonl, Tool, REFRESH_URL,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const BUNDLED: &str = include_str!("../../../../tools.jsonl");

fn read_text(path: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    if text.trim().is_empty() {
        None
    } else {
        Some(text)
    }
}

fn fetch_remote() -> Option<String> {
    let response = ureq::get(REFRESH_URL)
        .set("User-Agent", "ToolShelf")
        .timeout(Duration::from_secs(4))
        .call()
        .ok()?;
    let text = response.into_string().ok()?;
    parse_jsonl(&text).ok().filter(|tools| !tools.is_empty())?;
    Some(text)
}

fn write_cache(text: &str) {
    let path = cache_dir().join("tools.jsonl");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, text);
}

/// The shared list the router answers from, without this person's own
/// layers. A tools.jsonl from TOOLSHELF_JSONL or from the folder that holds
/// the exe wins. Otherwise main is fetched, then the last cached copy, then
/// the copy built into the binary. The HTTP router loads this once per
/// process, so a newer main list needs a restart. The vector index is
/// rebuilt for whatever list this returns, so a size change does not crash
/// the router.
pub fn load_base() -> Arc<Vec<Tool>> {
    let env_text = std::env::var("TOOLSHELF_JSONL")
        .ok()
        .and_then(|path| read_text(PathBuf::from(path).as_path()));
    let beside_path = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("tools.jsonl")));
    let beside_text = beside_path.as_ref().and_then(|path| read_text(path));
    let local_override = env_text.is_some() || beside_text.is_some();
    let remote_text = if local_override { None } else { fetch_remote() };
    let cache_text = read_text(&cache_dir().join("tools.jsonl"));
    let (tools, origin) = choose_tools(
        BUNDLED,
        env_text.as_deref(),
        beside_text.as_deref(),
        remote_text.as_deref(),
        cache_text.as_deref(),
    );
    if origin == "remote" {
        if let Some(text) = &remote_text {
            write_cache(text);
        }
    }
    tracing::info!("router index from {origin} ({} tools)", tools.len());
    Arc::new(tools)
}

/// The shared list with this person's own layers on top: their On your PC
/// marks, their own shelf, and their own skills folders. The first two are
/// small local files and the last is a scan of a few folders, so each new
/// session reads them as they are now, and a tool or skill added or removed
/// in the app shows up in the next session without a restart. With no skills
/// folder set, the scan finds nothing and the list is the same as before.
pub fn with_own_layers(base: &[Tool]) -> Arc<Vec<Tool>> {
    let mut tools = base.to_vec();
    if let Some(mine) = read_text(&on_pc_path()) {
        mark_on_pc(&mut tools, &mine);
    }
    if let Some(own) = read_text(&own_path()) {
        merge_own(&mut tools, &own);
    }
    let started = std::time::Instant::now();
    let before = tools.len();
    apply_my_skills(&mut tools);
    let own_skills = tools.iter().filter(|tool| tool.mine).count();
    if own_skills > 0 {
        tracing::info!(
            "own skills: {own_skills} found, {} added to the list, read in {} ms",
            tools.len() - before,
            started.elapsed().as_millis()
        );
    }
    Arc::new(tools)
}

/// The shared list and this person's own layers, read once.
pub fn load_index() -> Arc<Vec<Tool>> {
    with_own_layers(&load_base())
}
