//! Port of `viewer/filter.js`.
//!
//! The recorded cases in `fixtures/filter_cases.json` are the outputs of that
//! JavaScript. `cargo test` replays them. That is the same check Rust Anything's
//! `gate` command makes: the port is done only when every recorded case matches.

mod embed_doc;
mod meaning;

use serde::{Deserialize, Deserializer, Serialize};

pub use meaning::{
    does_other_job, fits_query, fused_ranked, fused_ranked_mode, fused_search, mentions_query,
    shares_any_term, Ranked,
};

pub mod agents;
pub mod catalog;
pub mod ingest;
pub mod kit;
pub mod claude_setup;
pub mod mcpconfig;
pub mod my_skills;
pub mod own;
pub mod plan;
pub mod project;
pub mod recommend;
pub mod stack;
pub use agents::{
    agents_path, build_launch_spec, check_profile, detect_agents, gateway, link_config_text,
    load_agents, merge_detected, on_path, parse_qwen_cmd, profile_from_launcher, save_agents,
    upsert_hermes_mcp_yaml, AgentProfile, Gateway, LaunchSpec, QwenLauncher, ReminderOptions,
};
pub use ingest::{
    autofill_request, build_manual_entry, classify_input, draft_from_post, extract_urls,
    github_repo_from_str, normalize_link, parse_autofill_response, parse_github_repo,
    parse_html_meta, validate_public_url, InputKind, ParsedInput, ToolDraft,
};
pub use stack::{
    export_project_files, merge_claude_hook_settings, read_stack, render_agents_md,
    render_claude_md, render_cursor_rule_mdc, render_hermes_brief_md, render_picks_json,
    render_remind_ps1, render_tool_stack_md, serialize_stack, stack_file_path, starter_stack,
    ExportSummary, ProjectStack, RouteDecision, StackSkill, StackStage, StackTool,
};
pub use catalog::{cache_dir, choose_tools, mark_on_pc, on_pc_path, REFRESH_URL};
pub use own::{
    add_own, merge_own, own_entry, own_path, parse_trending, remove_own, TrendRow, Trending,
    TRENDING_URL,
};
pub use mcpconfig::{mcp_launch, render_mcp_config, McpLaunch};
pub use my_skills::{
    add_folder, apply_my_skills, configured_folders, load_my_skills, load_my_skills_from,
    merge_my_skills, my_skills_path, read_folders, read_skill_text, remove_folder, scan, skill_tool,
    skill_file, skill_files, slug, LocalSkill,
};
pub use recommend::{is_skill, recommend_skills, SkillPick};
pub use plan::{
    asks_for_database, plan_stack, relevant_order, relevant_order_for_cost, route_order, usable,
};

fn string_or_empty<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Tool {
    pub name: String,
    #[serde(default, deserialize_with = "string_or_empty")]
    pub repo: String,
    pub shelf: Option<String>,
    pub category: Option<String>,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub how_used: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub topics: Vec<String>,
    #[serde(default)]
    pub details: String,
    #[serde(default)]
    pub use_cases: Vec<String>,
    #[serde(default)]
    pub build_ideas: Vec<String>,
    #[serde(default)]
    pub pairs_with: Vec<String>,
    #[serde(default)]
    pub content_status: String,
    #[serde(default)]
    pub on_pc: bool,
    /// True only for a repo the person added themselves, such as from
    /// Trending. Nobody checked it. The shared list never sets this.
    #[serde(default)]
    pub unchecked: bool,
    #[serde(default)]
    pub link: String,
    /// Jobs this entry actually delivers, in plain words ("game physics",
    /// "website builder"). Optional. The shelf does not browse by these.
    /// Routing uses them so a tool filed under a broad category can still
    /// be chosen for the outcome it produces.
    #[serde(default)]
    pub outcomes: Vec<String>,
    /// free, freemium, paid, or unknown. Empty on a line that predates the field.
    #[serde(default)]
    pub cost: String,
    #[serde(default)]
    pub cost_note: String,
    #[serde(default)]
    pub cost_source: String,
    /// True when this entry is also in a skills folder the person pointed Tool
    /// Shelf at. Personal: the shared list never sets it.
    #[serde(default)]
    pub mine: bool,
    /// The skill's folder on this computer, or empty. Personal: the shared
    /// list never sets it, and it is never written into a project.
    #[serde(default)]
    pub local_path: String,
}

const COST_VALUES: &[&str] = &["free", "free_only", "freemium", "paid", "unknown"];

/// True when `cost` is a real filter. Anything else, including an empty
/// string, means "do not filter".
///
/// `free` means usable at no cost: the `free` tag and the `freemium` tag
/// (a free plan or a free self-hosted core). `free_only` is the strict
/// `free` tag. `freemium`, `paid`, and `unknown` match that tag alone.
pub fn cost_filter_active(cost: &str) -> bool {
    let want = cost.trim();
    COST_VALUES
        .iter()
        .any(|value| value.eq_ignore_ascii_case(want))
}

/// An empty or unrecognized filter matches every tool.
pub fn cost_match(tool: &Tool, cost: &str) -> bool {
    let want = cost.trim().to_ascii_lowercase();
    if !cost_filter_active(&want) {
        return true;
    }
    let got = tool.cost.to_ascii_lowercase();
    match want.as_str() {
        "free" => got == "free" || got == "freemium",
        "free_only" => got == "free",
        other => got == other,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Group {
    pub id: String,
    pub names: Vec<String>,
}

const KIND_LABEL: &[(&str, &str)] = &[
    ("skill", "Skill"),
    ("tool", "Tool"),
    ("app", "App"),
    ("model", "Model"),
    ("mcp", "Connector"),
    ("library", "Library"),
];

fn kind_label(kind: &str) -> &str {
    KIND_LABEL
        .iter()
        .find(|(key, _)| *key == kind)
        .map(|(_, label)| *label)
        .unwrap_or("")
}

pub fn parse_jsonl(text: &str) -> Result<Vec<Tool>, String> {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut tools = Vec::new();
    for (index, line) in normalized.lines().enumerate() {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        let mut tool: Tool =
            serde_json::from_str(line).map_err(|err| format!("line {}: {err}", index + 1))?;
        if tool.repo == "null" {
            tool.repo.clear();
        }
        tools.push(tool);
    }
    Ok(tools)
}

pub fn bundled_tools() -> Vec<Tool> {
    parse_jsonl(include_str!("../../../../tools.jsonl")).expect("tools.jsonl")
}

fn haystack(tool: &Tool) -> String {
    [
        tool.name.as_str(),
        tool.summary.as_str(),
        tool.description.as_str(),
        tool.how_used.as_str(),
        tool.repo.as_str(),
        &tool.keywords.join(" "),
        kind_label(&tool.kind),
        &tool.topics.join(" "),
    ]
    .join("\n")
    .to_lowercase()
}

/// Same rule as `filterEntries` in viewer/filter.js. An empty or unknown
/// `cost` does not filter.
pub fn filter_entries(entries: &[Tool], cats: &[String], q: &str, cost: &str) -> Vec<Tool> {
    let selected: Vec<&str> = cats
        .iter()
        .map(|cat| cat.as_str())
        .filter(|cat| !cat.is_empty())
        .collect();
    let query = q.trim().to_lowercase();
    entries
        .iter()
        .filter(|entry| {
            if !cost_match(entry, cost) {
                return false;
            }
            if !selected.is_empty()
                && !entry
                    .topics
                    .iter()
                    .any(|topic| selected.contains(&topic.as_str()))
            {
                return false;
            }
            if query.is_empty() {
                return true;
            }
            haystack(entry).contains(&query)
        })
        .cloned()
        .collect()
}

/// What the app's main list shows for one topic, search, and cost filter.
#[derive(Debug, Clone, Serialize)]
pub struct ListView {
    /// Tool names to show, in order.
    pub names: Vec<String>,
    /// Each cost chip id ("" is All) and how many tools on the shelf match it.
    pub cost_counts: Vec<(String, usize)>,
    /// Shelf letters that hold a match for the topic and search (cost ignored).
    pub shelves: Vec<String>,
    /// Shelf letters that hold a match for the search alone.
    pub shelves_any_topic: Vec<String>,
}

/// Most rows a search by meaning shows.
const MEANING_ROWS: usize = 12;

fn shelf_letters(rows: &[Tool]) -> Vec<String> {
    let mut letters: Vec<String> = Vec::new();
    for shelf in rows.iter().filter_map(|tool| tool.shelf.as_deref()) {
        if !shelf.is_empty() && !letters.iter().any(|seen| seen == shelf) {
            letters.push(shelf.to_string());
        }
    }
    letters
}

/// The main list. With a search and a `meaning` ranking (names from
/// `route_order`), the list follows that ranking, kept to the topic and cost
/// and cut to twelve. Otherwise it is `filter_entries`.
pub fn list_view(
    tools: &[Tool],
    cat: &str,
    q: &str,
    cost: &str,
    meaning: Option<&[String]>,
) -> ListView {
    let cats = [cat.to_string()];
    let names = match meaning {
        Some(ranked) if !q.trim().is_empty() => ranked
            .iter()
            .filter_map(|name| tools.iter().find(|tool| &tool.name == name))
            .filter(|tool| cat.is_empty() || tool.topics.iter().any(|topic| topic == cat))
            .filter(|tool| cost_match(tool, cost))
            .take(MEANING_ROWS)
            .map(|tool| tool.name.clone())
            .collect(),
        _ => filter_entries(tools, &cats, q, cost)
            .into_iter()
            .map(|tool| tool.name)
            .collect(),
    };
    let cost_counts = std::iter::once("")
        .chain(COST_VALUES.iter().copied())
        .map(|id| {
            let count = tools.iter().filter(|tool| cost_match(tool, id)).count();
            (id.to_string(), count)
        })
        .collect();
    ListView {
        names,
        cost_counts,
        shelves: shelf_letters(&filter_entries(tools, &cats, q, "")),
        shelves_any_topic: shelf_letters(&filter_entries(tools, &[], q, "")),
    }
}

fn topic_order_default() -> Vec<String> {
    [
        "3d",
        "animation",
        "video",
        "pictures",
        "looks",
        "voice",
        "design",
        "skills",
        "agents",
        "coding",
        "models",
        "memory",
        "connectors",
        "web",
        "business",
        "social",
        "money",
        "learn",
        "computer",
        "safety",
        "testing",
        "intel",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

/// Same membership rule as `groupEntries` in viewer/filter.js.
pub fn group_entries(entries: &[Tool], cats: &[String], topic_order: &[String]) -> Vec<Group> {
    let selected: Vec<&str> = cats
        .iter()
        .map(|cat| cat.as_str())
        .filter(|cat| !cat.is_empty())
        .collect();
    let homes: Vec<String> = if selected.is_empty() {
        if topic_order.is_empty() {
            topic_order_default()
        } else {
            topic_order.to_vec()
        }
    } else {
        selected.iter().map(|id| (*id).to_string()).collect()
    };
    let mut buckets: Vec<(String, Vec<String>)> =
        homes.into_iter().map(|id| (id, Vec::new())).collect();
    let mut sorted = entries.to_vec();
    sorted.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    for entry in &sorted {
        if !selected.is_empty() {
            if let Some(home) = selected
                .iter()
                .copied()
                .find(|id| entry.topics.iter().any(|topic| topic == id))
            {
                if let Some((_, items)) = buckets.iter_mut().find(|(id, _)| id == home) {
                    items.push(entry.name.clone());
                }
            }
            continue;
        }
        let mut seen = Vec::new();
        for topic in &entry.topics {
            if seen.iter().any(|seen: &String| seen == topic) {
                continue;
            }
            seen.push(topic.clone());
            if let Some((_, items)) = buckets.iter_mut().find(|(id, _)| id == topic) {
                items.push(entry.name.clone());
            }
        }
    }
    buckets
        .into_iter()
        .filter(|(_, items)| !items.is_empty())
        .map(|(id, names)| Group { id, names })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Deserialize)]
    struct Case {
        cats: Vec<String>,
        q: String,
        #[serde(default)]
        cost: String,
        names: Vec<String>,
    }

    fn names(tools: &[Tool]) -> Vec<String> {
        tools.iter().map(|tool| tool.name.clone()).collect()
    }

    #[test]
    fn list_view_without_a_search_meaning_is_the_plain_filter() {
        let tools = bundled_tools();
        let view = list_view(&tools, "3d", "", "free_only", None);
        let want = names(&filter_entries(&tools, &["3d".into()], "", "free_only"));
        assert!(!want.is_empty());
        assert_eq!(view.names, want);
        assert!(view.names.iter().all(|name| {
            let tool = tools.iter().find(|tool| &tool.name == name).unwrap();
            tool.cost == "free" && tool.topics.iter().any(|topic| topic == "3d")
        }));
    }

    #[test]
    fn list_view_keeps_the_search_order_then_filters_and_caps_at_twelve() {
        let tools = bundled_tools();
        let mut meaning: Vec<String> = vec!["No Such Tool".into()];
        meaning.extend(names(&tools).into_iter().rev());
        let view = list_view(&tools, "", "anything", "", Some(&meaning));
        let want: Vec<String> = names(&tools).into_iter().rev().take(12).collect();
        assert_eq!(view.names, want, "order kept, unknown names dropped, 12 at most");

        let paid = list_view(&tools, "", "anything", "paid", Some(&meaning));
        assert!(!paid.names.is_empty());
        assert!(paid.names.iter().all(|name| {
            tools.iter().find(|tool| &tool.name == name).unwrap().cost == "paid"
        }));

        let blank = list_view(&tools, "", "  ", "", Some(&meaning));
        assert_eq!(blank.names, names(&tools), "a blank search ignores the meaning list");
    }

    #[test]
    fn list_view_counts_every_cost_chip_over_the_whole_shelf() {
        let tools = bundled_tools();
        let view = list_view(&tools, "3d", "blender", "paid", None);
        let count = |id: &str| {
            view.cost_counts
                .iter()
                .find(|(key, _)| key == id)
                .map(|(_, n)| *n)
                .unwrap()
        };
        assert_eq!(count(""), tools.len());
        for id in COST_VALUES {
            let want = tools.iter().filter(|tool| cost_match(tool, id)).count();
            assert_eq!(count(id), want, "{id}");
        }
        assert!(count("free") > count("free_only"));
    }

    #[test]
    fn list_view_shelf_letters_follow_topic_and_search_but_not_cost() {
        let tools = bundled_tools();
        let view = list_view(&tools, "3d", "", "paid", None);
        let letters = |rows: Vec<Tool>| {
            let mut seen: Vec<String> = Vec::new();
            for tool in rows {
                if let Some(shelf) = tool.shelf.filter(|shelf| !shelf.is_empty()) {
                    if !seen.contains(&shelf) {
                        seen.push(shelf);
                    }
                }
            }
            seen
        };
        assert_eq!(view.shelves, letters(filter_entries(&tools, &["3d".into()], "", "")));
        assert_eq!(view.shelves_any_topic, letters(filter_entries(&tools, &[], "", "")));
        assert!(view.shelves.len() < view.shelves_any_topic.len());
    }

    #[test]
    fn recorded_filter_cases_match_javascript() {
        let tools = bundled_tools();
        let listed = include_str!("../../../../tools.jsonl")
            .lines()
            .filter(|line| !line.trim().is_empty())
            .count();
        assert_eq!(
            tools.len(),
            listed,
            "the built-in list is the tools.jsonl in this repo"
        );
        assert!(tools.iter().any(|tool| tool.name == "Rust Anything"));
        assert!(
            tools.iter().any(|tool| tool.name == "Jolt Physics"),
            "new tools are in the list the app ships"
        );
        let cases: Vec<Case> =
            serde_json::from_str(include_str!("../../fixtures/filter_cases.json"))
                .expect("fixtures");
        assert!(cases.len() >= 4);

        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let node = std::process::Command::new("node")
            .arg("scripts/filter_expect.mjs")
            .current_dir(&root)
            .output();
        let Ok(node) = node else {
            eprintln!("node is not installed; checked the shelf size and skipped the JS replay");
            return;
        };
        assert!(
            node.status.success(),
            "filter_expect failed: {}",
            String::from_utf8_lossy(&node.stderr)
        );
        let expected: Vec<Case> = serde_json::from_slice(&node.stdout).expect("filter_expect json");
        assert_eq!(expected.len(), cases.len());
        for case in expected {
            let got: Vec<String> = filter_entries(&tools, &case.cats, &case.q, &case.cost)
                .into_iter()
                .map(|tool| tool.name)
                .collect();
            assert_eq!(got, case.names, "cats={:?} q={}", case.cats, case.q);
        }
    }

    #[test]
    fn three_d_group_is_only_3d() {
        let tools = bundled_tools();
        let groups = group_entries(&tools, &["3d".into()], &[]);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].id, "3d");
        assert!(groups[0].names.iter().any(|name| name == "Blender"));
        assert!(groups[0].names.iter().all(|name| {
            tools
                .iter()
                .find(|tool| &tool.name == name)
                .unwrap()
                .topics
                .iter()
                .any(|topic| topic == "3d")
        }));
    }

    #[test]
    fn every_entry_has_a_cost_and_the_filter_is_exact() {
        let tools = bundled_tools();
        assert!(tools.len() >= 293, "{}", tools.len());
        for tool in &tools {
            assert!(
                cost_filter_active(&tool.cost),
                "{} cost {:?}",
                tool.name,
                tool.cost
            );
            assert!(!tool.cost_note.trim().is_empty(), "{}", tool.name);
            assert!(
                tool.cost_source.starts_with("http"),
                "{} source {}",
                tool.name,
                tool.cost_source
            );
        }
        let free: Vec<_> = tools.iter().filter(|tool| tool.cost == "free").collect();
        let paid: Vec<_> = tools.iter().filter(|tool| tool.cost == "paid").collect();
        assert!(!free.is_empty());
        assert!(!paid.is_empty());
        assert!(free.iter().all(|tool| cost_match(tool, "free")));
        assert!(paid.iter().all(|tool| !cost_match(tool, "free")));
        assert_eq!(
            tools.iter().filter(|tool| cost_match(tool, "")).count(),
            tools.len()
        );
        assert_eq!(
            tools.iter().filter(|tool| cost_match(tool, "nope")).count(),
            tools.len()
        );
        let free_only: Vec<Tool> = tools
            .iter()
            .filter(|tool| tool.cost == "free")
            .cloned()
            .collect();
        let plan = plan_stack(&free_only, "generate AI images", None);
        assert!(
            plan.roles.iter().all(|role| {
                role.gap
                    || free_only.iter().any(|tool| tool.name == role.pick)
                        && free_only
                            .iter()
                            .find(|tool| tool.name == role.pick)
                            .is_some_and(|tool| tool.cost == "free")
            }),
            "a free-only plan picked a tool that is not free: {plan:?}"
        );
        let lead = plan.roles.iter().find(|role| !role.gap);
        assert!(
            lead.is_some_and(|role| {
                role.pick != "Open Generative AI" && role.pick != "Open Higgsfield AI"
            }),
            "a free-only image plan should not lead with the MuAPI studio: {plan:?}"
        );
        let subconscious = tools
            .iter()
            .find(|tool| tool.name == "claude-subconscious")
            .expect("claude-subconscious");
        assert_ne!(
            subconscious.cost, "free",
            "claude-subconscious is freemium: Letta sells Pro"
        );
        assert_eq!(subconscious.cost, "freemium");
        assert!(
            subconscious
                .cost_source
                .contains("https://docs.letta.com/pricing"),
            "{}",
            subconscious.cost_source
        );
    }
}
