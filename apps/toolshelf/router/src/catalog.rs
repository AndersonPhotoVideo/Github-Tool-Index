use shelf_core::{
    apply_my_skills, cache_dir, choose_tools,
    list_update::{refresh, saved_list, Refresh, Reply},
    mark_on_pc, merge_own, on_pc_path, own_path, Tool, REFRESH_URL,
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

fn fetch_list(etag: &str, timeout: Duration) -> Result<Reply, String> {
    let mut request = ureq::get(REFRESH_URL).set("User-Agent", "ToolShelf").timeout(timeout);
    if !etag.is_empty() {
        request = request.set("If-None-Match", etag);
    }
    let response = request.call().map_err(|err| err.to_string())?;
    if response.status() == 304 {
        return Ok(Reply::NotModified);
    }
    let etag = response.header("ETag").unwrap_or_default().to_string();
    let text = response.into_string().map_err(|err| err.to_string())?;
    Ok(Reply::List { text, etag })
}

/// Check GitHub for a newer list and save it when it is good. The app and the
/// router share the saved copy, so they share this one way to change it.
pub fn refresh_saved_list(timeout: Duration) -> Refresh {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|time| time.as_secs())
        .unwrap_or(0);
    refresh(&cache_dir(), BUNDLED, now, |etag| fetch_list(etag, timeout))
}

/// The shared list the router answers from, without this person's own
/// layers. A tools.jsonl from TOOLSHELF_JSONL or from the folder that holds
/// the exe wins. Otherwise a newer list on main is saved first, then the saved
/// copy is read, then the copy built into the binary. The HTTP router loads this once per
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
    if env_text.is_none() && beside_text.is_none() {
        let outcome = refresh_saved_list(Duration::from_secs(4));
        tracing::info!("list check: {outcome:?}");
    }
    let cache_text = saved_list(&cache_dir());
    let (tools, origin) = choose_tools(
        BUNDLED,
        env_text.as_deref(),
        beside_text.as_deref(),
        cache_text.as_deref(),
    );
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
