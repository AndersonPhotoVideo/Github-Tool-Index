//! A person's own additions, and the GitHub trending lists they come from.
//!
//! The shared list is checked. A repo someone adds from Trending is not, so it
//! lives in their own `my-tools.jsonl`, is merged onto whichever shared list
//! the app chose, and is marked `unchecked` everywhere it is shown.

use crate::{cache_dir, parse_jsonl, Tool};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Written once a day by `scripts/build_trending.py` on its own branch, so the
/// daily update does not add commits to main.
pub const TRENDING_URL: &str =
    "https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/trending-data/trending.json";

/// One repo on a trending list.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct TrendRow {
    pub repo: String,
    #[serde(default)]
    pub about: String,
    #[serde(default)]
    pub stars: u64,
    /// Stars gained in the list's time span. Lists ranked by total stars have none.
    #[serde(default)]
    pub gained: Option<u64>,
    #[serde(default)]
    pub lang: String,
    #[serde(default)]
    pub topics: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct TrendLists {
    #[serde(default)]
    pub week: Vec<TrendRow>,
    #[serde(default)]
    pub month: Vec<TrendRow>,
    #[serde(default)]
    pub year: Vec<TrendRow>,
    #[serde(default)]
    pub ever: Vec<TrendRow>,
}

impl TrendLists {
    fn is_empty(&self) -> bool {
        self.week.is_empty() && self.month.is_empty() && self.year.is_empty() && self.ever.is_empty()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct Trending {
    #[serde(default)]
    pub updated: String,
    pub ai: TrendLists,
    pub all: TrendLists,
}

/// The trending file, or nothing when it is not that file or holds no repos.
pub fn parse_trending(text: &str) -> Option<Trending> {
    let lists: Trending = serde_json::from_str(text.trim().trim_start_matches('\u{feff}')).ok()?;
    if lists.ai.is_empty() && lists.all.is_empty() {
        None
    } else {
        Some(lists)
    }
}

/// Where a person's own additions are kept. It is never uploaded.
pub fn own_path() -> PathBuf {
    cache_dir().join("my-tools.jsonl")
}

fn same(left: &str, right: &str) -> bool {
    left.eq_ignore_ascii_case(right)
}

fn repo_of(line: &str) -> Option<String> {
    let tool: Tool = serde_json::from_str(line.trim()).ok()?;
    Some(tool.repo)
}

fn link_of(line: &str) -> Option<String> {
    let tool: Tool = serde_json::from_str(line.trim()).ok()?;
    if tool.link.trim().is_empty() {
        None
    } else {
        Some(crate::ingest::normalize_link(&tool.link))
    }
}

/// The box a GitHub repo lands in. Its topics decide; code is the fallback.
fn home_topic(topics: &[String]) -> &'static str {
    let has = |wanted: &[&str]| topics.iter().any(|topic| wanted.iter().any(|w| same(topic, w)));
    if has(&["mcp", "mcp-server", "model-context-protocol"]) {
        "connectors"
    } else if has(&["skills", "claude-skills", "agent-skills"]) {
        "skills"
    } else if has(&["ai-agents", "agents", "agent", "agentic"]) {
        "agents"
    } else {
        "coding"
    }
}

/// One line for `my-tools.jsonl`, made from a trending row. `shelf` is the
/// list on screen: when it already uses the repo's short name for a different
/// repo, the owner goes in front so names stay unique.
pub fn own_entry(row: &TrendRow, today: &str, shelf: &[Tool]) -> String {
    let short = row.repo.rsplit('/').next().unwrap_or(&row.repo);
    let taken = shelf
        .iter()
        .any(|tool| same(&tool.name, short) && !same(&tool.repo, &row.repo));
    let name = if taken { row.repo.as_str() } else { short };
    let about = if row.about.trim().is_empty() {
        "No description on GitHub."
    } else {
        row.about.trim()
    };
    let mut keywords: Vec<String> = row.topics.clone();
    if !row.lang.is_empty() {
        keywords.push(row.lang.clone());
    }
    keywords.push(short.replace(['-', '_'], " "));
    let link = format!("https://github.com/{}", row.repo);
    serde_json::json!({
        "name": name,
        "repo": row.repo,
        "shelf": null,
        "category": "Added from GitHub trending",
        "summary": about,
        "description": about,
        "how_used": "Open the repo and follow its README. Nobody has checked this one yet.",
        "keywords": keywords,
        "note": format!("You added this from GitHub trending on {today}. Not checked."),
        "kind": "tool",
        "topics": [home_topic(&row.topics)],
        "content_status": "partial",
        "cost": "unknown",
        "cost_note": "Not checked yet. Read the repo's license and pricing before you rely on it.",
        "cost_source": link,
        "unchecked": true,
    })
    .to_string()
}

/// The own list with one more line. A repo or normalized link already on it is not added twice.
pub fn add_own(existing: &str, line: &str) -> String {
    let mut lines: Vec<&str> = existing.lines().filter(|l| !l.trim().is_empty()).collect();
    let new_repo = repo_of(line).unwrap_or_default();
    let new_link = link_of(line).unwrap_or_default();
    let known = lines.iter().any(|old| {
        (!new_repo.is_empty() && repo_of(old).is_some_and(|repo| same(&repo, &new_repo)))
            || (!new_link.is_empty() && link_of(old).is_some_and(|link| same(&link, &new_link)))
    });
    if !known && (!new_repo.is_empty() || !new_link.is_empty()) {
        lines.push(line.trim());
    }
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    text
}

/// The own list without one repo (or normalized website link).
pub fn remove_own(existing: &str, repo_or_link: &str) -> String {
    let target_link = crate::ingest::normalize_link(repo_or_link);
    let lines: Vec<&str> = existing
        .lines()
        .filter(|line| !line.trim().is_empty())
        .filter(|line| {
            let repo_hit = !repo_or_link.trim().is_empty()
                && repo_of(line).is_some_and(|have| !have.is_empty() && same(&have, repo_or_link));
            let link_hit = !target_link.is_empty()
                && link_of(line).is_some_and(|have| same(&have, &target_link));
            !(repo_hit || link_hit)
        })
        .collect();
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    text
}

/// Put a person's own additions after the shared list. A repo, link, or name the
/// shared list already has is skipped, so the checked entry always wins. A
/// line that does not parse is skipped, not fatal.
pub fn merge_own(tools: &mut Vec<Tool>, own: &str) {
    for line in own.lines().filter(|line| !line.trim().is_empty()) {
        let Ok(mut parsed) = parse_jsonl(line) else {
            continue;
        };
        let Some(mut tool) = parsed.pop() else {
            continue;
        };
        let new_link = if tool.link.trim().is_empty() {
            String::new()
        } else {
            crate::ingest::normalize_link(&tool.link)
        };
        let clash = tools.iter().any(|have| {
            same(&have.name, &tool.name)
                || (!tool.repo.is_empty() && same(&have.repo, &tool.repo))
                || (!new_link.is_empty()
                    && !have.link.trim().is_empty()
                    && same(&crate::ingest::normalize_link(&have.link), &new_link))
        });
        if clash {
            continue;
        }
        tool.unchecked = true;
        tool.on_pc = false;
        tools.push(tool);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHARED: &str = r#"{"name":"rembg","repo":"danielgatis/rembg","summary":"Removes image backgrounds","keywords":["background"],"topics":["pictures"],"kind":"tool"}
"#;

    fn hot() -> TrendRow {
        TrendRow {
            repo: "acme/photo-cut".into(),
            about: "Cuts out photo backgrounds".into(),
            stars: 4200,
            gained: Some(900),
            lang: "Python".into(),
            topics: vec!["mcp".into(), "image".into()],
        }
    }

    fn shelf_with(own: &str) -> Vec<Tool> {
        let mut tools = parse_jsonl(SHARED).unwrap();
        merge_own(&mut tools, own);
        tools
    }

    #[test]
    fn a_repo_added_from_trending_joins_the_shelf_marked_unchecked() {
        let own = add_own("", &own_entry(&hot(), "Dec 10, 2026", &[]));
        let tools = shelf_with(&own);
        assert_eq!(tools.len(), 2);
        let added = &tools[1];
        assert_eq!(added.name, "photo-cut");
        assert_eq!(added.repo, "acme/photo-cut");
        assert!(added.unchecked);
        assert_eq!(added.shelf, None);
        assert_eq!(added.cost, "unknown");
        assert_eq!(added.topics, ["connectors"]);
        assert!(added.note.as_deref().unwrap().contains("Not checked"));
        assert!(!tools[0].unchecked, "the shared tool stays checked");
    }

    #[test]
    fn adding_the_same_repo_twice_keeps_one_line() {
        let line = own_entry(&hot(), "Dec 10, 2026", &[]);
        let once = add_own("", &line);
        let mut again = hot();
        again.repo = "ACME/Photo-Cut".into();
        let twice = add_own(&once, &own_entry(&again, "Dec 11, 2026", &[]));
        assert_eq!(twice.lines().count(), 1);
    }

    #[test]
    fn a_repo_already_on_the_shared_shelf_is_not_added_again() {
        let mut row = hot();
        row.repo = "DanielGatis/rembg".into();
        let own = add_own("", &own_entry(&row, "Dec 10, 2026", &[]));
        let tools = shelf_with(&own);
        assert_eq!(tools.len(), 1);
        assert!(!tools[0].unchecked);
    }

    #[test]
    fn a_name_the_shelf_already_uses_gets_the_owner_in_front() {
        let shared = parse_jsonl(SHARED).unwrap();
        let mut row = hot();
        row.repo = "someone-else/rembg".into();
        let own = add_own("", &own_entry(&row, "Dec 10, 2026", &shared));
        let tools = shelf_with(&own);
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[1].name, "someone-else/rembg");
    }

    #[test]
    fn removing_a_repo_takes_it_off_the_own_list() {
        let mut other = hot();
        other.repo = "acme/keep-me".into();
        let own = add_own(
            &add_own("", &own_entry(&hot(), "Dec 10, 2026", &[])),
            &own_entry(&other, "Dec 10, 2026", &[]),
        );
        let left = remove_own(&own, "ACME/photo-cut");
        let tools = shelf_with(&left);
        assert_eq!(tools.len(), 2);
        assert_eq!(tools[1].repo, "acme/keep-me");
    }

    #[test]
    fn a_trending_file_is_read_and_a_broken_one_is_refused() {
        let good = r#"{"updated":"Dec 10, 2026","ai":{"week":[{"repo":"acme/photo-cut","about":"x","stars":10,"gained":3,"lang":"Rust","topics":["mcp"]}],"month":[],"year":[],"ever":[]},"all":{"week":[],"month":[],"year":[],"ever":[{"repo":"big/repo","stars":500000}]}}"#;
        let lists = parse_trending(good).expect("a good file parses");
        assert_eq!(lists.ai.week[0].gained, Some(3));
        assert_eq!(lists.all.ever[0].repo, "big/repo");
        assert_eq!(lists.all.ever[0].gained, None);

        assert!(parse_trending("<html>Not Found</html>").is_none());
        let empty = r#"{"updated":"x","ai":{"week":[],"month":[],"year":[],"ever":[]},"all":{"week":[],"month":[],"year":[],"ever":[]}}"#;
        assert!(parse_trending(empty).is_none(), "a file with no repos is not usable");
    }

    #[test]
    fn the_own_list_sits_in_the_persons_own_folder() {
        assert_eq!(own_path(), cache_dir().join("my-tools.jsonl"));
    }

    #[test]
    fn website_entries_deduplicate_and_remove_by_normalized_link() {
        let a = r#"{"name":"Sculpt","repo":"","link":"https://Example.com/tool/","summary":"x","topics":["3d"],"kind":"tool"}"#;
        let b = r#"{"name":"Sculpt Copy","repo":"","link":"https://example.com/tool","summary":"x","topics":["3d"],"kind":"tool"}"#;
        let once = add_own("", a);
        let twice = add_own(&once, b);
        assert_eq!(twice.lines().count(), 1);
        let removed = remove_own(&twice, "https://example.com/tool");
        assert!(removed.is_empty());
    }
}
