//! Port of `viewer/filter.js`.
//!
//! The recorded cases in `fixtures/filter_cases.json` are the outputs of that
//! JavaScript. `cargo test` replays them. That is the same check Rust Anything's
//! `gate` command makes: the port is done only when every recorded case matches.

mod meaning;

use serde::{Deserialize, Deserializer, Serialize};

pub use meaning::{fused_ranked, fused_search, Ranked};

pub mod plan;
pub use plan::plan_stack;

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
    #[serde(default)]
    pub link: String,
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
        let mut tool: Tool = serde_json::from_str(line)
            .map_err(|err| format!("line {}: {err}", index + 1))?;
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
    let selected: Vec<&str> = cats.iter().map(|cat| cat.as_str()).filter(|cat| !cat.is_empty()).collect();
    let query = q.trim().to_lowercase();
    entries
        .iter()
        .filter(|entry| {
            if !selected.is_empty() && !entry.topics.iter().any(|topic| selected.contains(&topic.as_str())) {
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
        "3d", "animation", "video", "pictures", "looks", "voice", "design", "skills", "agents",
        "coding", "models", "memory", "connectors", "web", "business", "social", "money", "learn",
        "computer", "safety", "testing", "intel",
    ]
    .into_iter()
    .map(str::to_string)
    .collect()
}

/// Same membership rule as `groupEntries` in viewer/filter.js.
pub fn group_entries(entries: &[Tool], cats: &[String], topic_order: &[String]) -> Vec<Group> {
    let selected: Vec<&str> = cats.iter().map(|cat| cat.as_str()).filter(|cat| !cat.is_empty()).collect();
    let homes: Vec<String> = if selected.is_empty() {
        if topic_order.is_empty() {
            topic_order_default()
        } else {
            topic_order.to_vec()
        }
    } else {
        selected.iter().map(|id| (*id).to_string()).collect()
    };
    let mut buckets: Vec<(String, Vec<String>)> = homes.into_iter().map(|id| (id, Vec::new())).collect();
    let mut sorted = entries.to_vec();
    sorted.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    for entry in &sorted {
        if !selected.is_empty() {
            if let Some(home) = selected.iter().copied().find(|id| entry.topics.iter().any(|topic| topic == id)) {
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
        assert_eq!(tools.len(), 311, "the shelf still has every tool, including Rust Anything");
        let cases: Vec<Case> = serde_json::from_str(include_str!("../../fixtures/filter_cases.json"))
            .expect("fixtures");
        assert!(cases.len() >= 4);
        for case in cases {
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
            tools.iter().find(|tool| &tool.name == name).unwrap().topics.iter().any(|topic| topic == "3d")
        }));
    }
}
