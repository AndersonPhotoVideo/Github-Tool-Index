//! The words a plan shows for each pick: why, how to use it, how sure.

use super::*;

pub(super) fn why_line(tool: &Tool) -> String {
    let source = if !tool.description.is_empty() {
        tool.description.as_str()
    } else if let Some(line) = tool.use_cases.first() {
        line.as_str()
    } else {
        tool.summary.as_str()
    };
    let sentence = source.split(". ").next().unwrap_or(source).trim();
    if sentence.len() > 220 {
        format!("{}…", sentence.chars().take(217).collect::<String>())
    } else if sentence.ends_with('.') {
        sentence.to_string()
    } else {
        format!("{sentence}.")
    }
}

/// Said wherever an agent is handed a tool that is not from the checked list.
pub const UNCHECKED_NOTE: &str = "The person added this one themselves from GitHub trending. It has not been checked, so read its README and license before relying on it.";

pub(super) fn how_to_use(tool: &Tool) -> String {
    let mut parts = vec![tool.how_used.clone()];
    if !tool.link.is_empty() {
        parts.push(format!("Page: {}", tool.link));
    } else if tool.repo.contains('/') {
        parts.push(format!("Repo: https://github.com/{}", tool.repo));
    }
    if tool.kind == "mcp" {
        parts.push(
            "This entry is an MCP server. Use the connection steps in its how-to line.".into(),
        );
    }
    if tool.on_pc {
        parts.push("Marked on this PC. No install path is stored in the index.".into());
    }
    if tool.unchecked {
        parts.push(UNCHECKED_NOTE.into());
    }
    parts.retain(|part| !part.is_empty());
    parts.join(" ")
}

pub(super) fn confidence(score: f32, best: f32) -> f32 {
    if best <= 0.0 {
        return 0.0;
    }
    (score / best).clamp(0.0, 1.0)
}
