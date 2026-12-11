use crate::{parse_jsonl, Tool};
use std::path::PathBuf;

/// The list on main. A released app and router read this when no local file
/// was placed on purpose. The old shelf-viewer branch is not the list.
pub const REFRESH_URL: &str =
    "https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/main/tools.jsonl";

/// Where a successful refresh is kept so the next launch still works offline.
/// `TOOLSHELF_CACHE` overrides it. Nothing here depends on one person's folder.
pub fn cache_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("TOOLSHELF_CACHE") {
        if !dir.trim().is_empty() {
            return PathBuf::from(dir);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("ToolShelf");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".cache").join("toolshelf");
        }
    }
    std::env::temp_dir().join("toolshelf")
}

/// Each person's own list of tools they have on their computer: one tool name
/// per line, `#` for a comment. It sits in their own folder, never in the
/// shared list, so the shelf does not tell a stranger a tool is on their PC.
pub fn on_pc_path() -> PathBuf {
    cache_dir().join("on-this-pc.txt")
}

/// Mark the tools named in a person's own file as on this PC. Names match
/// without regard to case. A name that is not on the shelf is ignored.
pub fn mark_on_pc(tools: &mut [Tool], names: &str) {
    let mine: Vec<String> = names
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_lowercase)
        .collect();
    for tool in tools.iter_mut() {
        if mine.contains(&tool.name.to_lowercase()) {
            tool.on_pc = true;
        }
    }
}

fn usable(text: &str) -> Option<Vec<Tool>> {
    let tools = parse_jsonl(text).ok()?;
    if tools.is_empty() {
        None
    } else {
        Some(tools)
    }
}

/// Pick the list the app and the router show.
///
/// A `TOOLSHELF_JSONL` file wins, then `tools.jsonl` next to the exe, then a
/// freshly fetched copy, then the last cached copy, then the copy built into
/// the binary. A bad or empty candidate is skipped. The caller decides whether
/// to fetch; this function only chooses among the texts it was given.
pub fn choose_tools(
    bundled: &str,
    env_text: Option<&str>,
    beside_text: Option<&str>,
    remote_text: Option<&str>,
    cache_text: Option<&str>,
) -> (Vec<Tool>, &'static str) {
    if let Some(text) = env_text {
        if let Some(tools) = usable(text) {
            return (tools, "env");
        }
    }
    if let Some(text) = beside_text {
        if let Some(tools) = usable(text) {
            return (tools, "beside");
        }
    }
    if let Some(text) = remote_text {
        if let Some(tools) = usable(text) {
            return (tools, "remote");
        }
    }
    if let Some(text) = cache_text {
        if let Some(tools) = usable(text) {
            return (tools, "cache");
        }
    }
    (usable(bundled).unwrap_or_default(), "bundled")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(name: &str) -> String {
        format!(
            r#"{{"name":"{name}","repo":"example/{name}","summary":"one","keywords":["{name}"],"topics":["coding"],"kind":"tool"}}"#
        )
    }

    #[test]
    fn local_file_beats_the_network_and_a_new_tool_shows_up_without_a_rebuild() {
        let bundled = format!("{}\n", line("Bundled"));
        let remote = format!("{}\n{}\n", line("Bundled"), line("Shelf Probe"));
        let beside = format!("{}\n", line("Beside Only"));
        let cache = format!("{}\n", line("Cached"));

        let (tools, origin) = choose_tools(&bundled, None, None, Some(&remote), Some(&cache));
        assert_eq!(origin, "remote");
        assert_eq!(tools.len(), 2);
        assert!(tools.iter().any(|tool| tool.name == "Shelf Probe"));

        let (tools, origin) =
            choose_tools(&bundled, None, Some(&beside), Some(&remote), Some(&cache));
        assert_eq!(origin, "beside");
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].name, "Beside Only");

        let (tools, origin) =
            choose_tools(&bundled, Some("not json"), None, Some("[]"), Some(&cache));
        assert_eq!(origin, "cache");
        assert_eq!(tools[0].name, "Cached");

        let (tools, origin) = choose_tools(&bundled, None, None, None, None);
        assert_eq!(origin, "bundled");
        assert_eq!(tools[0].name, "Bundled");
    }

    #[test]
    fn a_personal_file_marks_tools_on_this_pc_and_the_shared_list_marks_none() {
        let text = format!("{}\n{}\n{}\n", line("Strata"), line("Ollama"), line("Whisper"));
        let mut tools = parse_jsonl(&text).unwrap();
        assert!(tools.iter().all(|tool| !tool.on_pc));

        mark_on_pc(&mut tools, "# my tools\n  strata  \n\nWhisper\nNot On The Shelf\n");

        let marked: Vec<&str> = tools
            .iter()
            .filter(|tool| tool.on_pc)
            .map(|tool| tool.name.as_str())
            .collect();
        assert_eq!(marked, ["Strata", "Whisper"]);
    }

    #[test]
    fn the_personal_file_lives_in_the_users_own_folder() {
        assert_eq!(on_pc_path(), cache_dir().join("on-this-pc.txt"));
    }

    #[test]
    fn refresh_url_is_main() {
        assert!(REFRESH_URL.contains("/main/tools.jsonl"), "{REFRESH_URL}");
        assert!(!REFRESH_URL.contains("shelf-viewer"), "{REFRESH_URL}");
    }
}
