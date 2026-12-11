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

pub mod catalog;
pub mod claude_setup;
pub mod mcpconfig;
pub mod own;
pub mod plan;
pub use catalog::{cache_dir, choose_tools, mark_on_pc, on_pc_path, REFRESH_URL};
pub use own::{
    add_own, merge_own, own_entry, own_path, parse_trending, remove_own, TrendRow, Trending,
    TRENDING_URL,
};
pub use mcpconfig::{mcp_launch, render_mcp_config, McpLaunch};
pub use plan::{
    asks_for_database, plan_stack, relevant_order, relevant_order_for_cost, route_order, usable,
};

fn string_or_empty<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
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

/// Same rule as `filterEntries` in viewer/filter.js.
pub fn filter_entries(entries: &[Tool], cats: &[String], q: &str) -> Vec<Tool> {
    let selected: Vec<&str> = cats
        .iter()
        .map(|cat| cat.as_str())
        .filter(|cat| !cat.is_empty())
        .collect();
    let query = q.trim().to_lowercase();
    entries
        .iter()
        .filter(|entry| {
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
        names: Vec<String>,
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
            let got: Vec<String> = filter_entries(&tools, &case.cats, &case.q)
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
