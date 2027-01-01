//! Word lists and text matching shared by the planner and the router.

use super::*;

/// Words that show up in almost every goal and must not count as a match.
pub(super) const GENERIC: &[&str] = &[
    "app",
    "apps",
    "build",
    "make",
    "tool",
    "tools",
    "setup",
    "using",
    "want",
    "automate",
    "automation",
    "system",
    "workflow",
    "content",
    "local",
    "organize",
    "turn",
    "into",
    "track",
    "tracking",
];

/// Short tokens that are real technologies, not noise.
pub(super) const SHORT_OK: &[&str] = &["3d", "mcp", "api", "os", "ui"];

/// Three-letter words that name a real job. "red" and "web" are not in here.
pub(super) const KEEP3: &[&str] = &["pet", "rag", "llm", "tts"];

/// Words that match too many tools to justify a role on their own.
pub(super) const WEAK: &[&str] = &[
    "team", "game", "data", "model", "server", "night", "media", "windows",
];

/// Hint anchors that are common enough to trust the meaning-search order.
pub(super) const COMMON_ANCHOR: &[&str] = &[
    "design",
    "model",
    "server",
    "application",
    "testing",
    "windows",
    "desktop",
    "content",
    "system",
    "video",
    "photo",
    "local",
    "chat",
    "agent",
    "skill",
    "website",
    "social",
    "pipeline",
    "scraper",
    "trading",
    "deploy",
    "hosting",
    "character",
];

pub(super) fn goal_has(goal: &str, words: &[&str]) -> bool {
    words.iter().any(|word| {
        if word.contains(' ') || word.contains('-') {
            goal.contains(word)
        } else {
            goal.split(|c: char| !c.is_alphanumeric()).any(|token| {
                token == *word
                    || token.strip_prefix(word).is_some_and(|rest| {
                        matches!(rest, "s" | "es" | "ing" | "ed" | "er" | "ers")
                    })
            })
        }
    })
}

pub(super) fn haystack(tool: &Tool) -> String {
    [
        tool.name.as_str(),
        tool.summary.as_str(),
        tool.description.as_str(),
        tool.keywords.join(" ").as_str(),
        tool.topics.join(" ").as_str(),
        tool.category.as_deref().unwrap_or(""),
    ]
    .join("\n")
    .to_lowercase()
}

pub(super) fn contains_word(hay: &str, word: &str) -> bool {
    hay.split(|c: char| !c.is_alphanumeric())
        .any(|token| token == word)
}

pub(super) fn distinctive_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() || words.iter().any(|seen: &String| seen == &word) {
            continue;
        }
        let keep = SHORT_OK.contains(&word.as_str())
            || KEEP3.contains(&word.as_str())
            || (word.len() >= 4 && !GENERIC.iter().any(|skip| *skip == word));
        if keep {
            words.push(word);
        }
    }
    words
}

/// False for a repo whose note says it was deleted. Such a tool can be
/// browsed, but it is never offered as something to use.
pub fn usable(tool: &Tool) -> bool {
    !tool
        .note
        .as_deref()
        .unwrap_or("")
        .to_lowercase()
        .contains("deleted")
}

pub(super) fn word_hits(tool: &Tool, words: &[String]) -> usize {
    let hay = haystack(tool);
    let visual = tool
        .topics
        .iter()
        .any(|topic| topic == "3d" || topic == "pictures");
    words
        .iter()
        .filter(|word| {
            if WEAK.contains(&word.as_str()) {
                return false;
            }
            if *word == "3d" {
                return tool.topics.iter().any(|topic| topic == "3d");
            }
            if *word == "character"
                && words.iter().any(|other| other == "3d" || other == "sprite")
                && !visual
            {
                return false;
            }
            if SHORT_OK.contains(&word.as_str()) {
                return contains_word(&hay, word);
            }
            contains_word(&hay, word)
        })
        .count()
}

pub(super) fn strong_words(words: &[String]) -> Vec<String> {
    let strong: Vec<String> = words
        .iter()
        .filter(|word| word.len() >= 5 || SHORT_OK.contains(&word.as_str()))
        .cloned()
        .collect();
    if strong.is_empty() {
        words.to_vec()
    } else {
        strong
    }
}

pub(super) fn normalize_goal(goal: &str) -> String {
    goal.to_lowercase()
        .replace(['-', '_'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Text that says what the tool does. The shelf category is left out so a
/// broad filing such as "session extensions" cannot answer "Chrome extension".
pub(super) fn deliver_blob(tool: &Tool) -> String {
    [
        tool.name.as_str(),
        tool.summary.as_str(),
        tool.keywords.join(" ").as_str(),
        tool.topics.join(" ").as_str(),
        tool.outcomes.join(" ").as_str(),
    ]
    .join("\n")
    .to_lowercase()
}

pub(super) fn focus_blob(tool: &Tool) -> String {
    [
        tool.name.as_str(),
        tool.summary.as_str(),
        tool.keywords.join(" ").as_str(),
        tool.topics.join(" ").as_str(),
        tool.outcomes.join(" ").as_str(),
        tool.category.as_deref().unwrap_or(""),
    ]
    .join("\n")
    .to_lowercase()
}

pub(super) fn contains_phrase(hay: &str, phrase: &str) -> bool {
    let phrase = phrase.to_lowercase();
    if phrase.contains(' ') || phrase.contains('.') || phrase.contains('-') {
        hay.contains(&phrase)
    } else {
        contains_word(hay, &phrase)
    }
}

pub(super) fn security_topic(tool: &Tool) -> bool {
    tool.topics
        .iter()
        .any(|topic| topic == "safety" || topic == "testing")
}

/// Words that name the kind of job, not the subject of it. "instagram" is a
/// subject. "website" and "video" are not.
pub(super) const NOT_SUBJECT: &[&str] = &[
    "website",
    "desktop",
    "windows",
    "video",
    "photo",
    "picture",
    "photos",
    "pictures",
    "security",
    "scraper",
    "scraping",
    "trading",
    "design",
    "hosting",
    "build",
    "short",
    "local",
    "business",
    "marketing",
    "application",
    "library",
    "engine",
    "racing",
    "posts",
    "post",
    "posting",
    "double",
    "click",
    "opens",
    "gallery",
    "make",
    "automate",
    "scrape",
    "convert",
    "format",
    "formats",
    "change",
    "resize",
    "social",
    "media",
    "transcribe",
    "caption",
    "captions",
    "holes",
    "small",
    "coding",
    "framework",
    "windows",
    "photographer",
    "wedding",
];

pub(super) fn subject_words(goal: &str) -> Vec<String> {
    distinctive_words(goal)
        .into_iter()
        .filter(|word| word.len() >= 5 && !NOT_SUBJECT.iter().any(|skip| *skip == word))
        .collect()
}

/// True for a tool whose note says it is no longer kept up, or that it lists
/// the same repo as another entry. Another tool that does the job goes first.
pub(super) fn set_aside(tool: &Tool) -> bool {
    let note = tool.note.as_deref().unwrap_or("").to_lowercase();
    [
        "defunct",
        "unmaintained",
        "inactive",
        "archived",
        "deleted",
        "dormant",
        "no longer maintained",
        "retired",
        "duplicate of",
    ]
    .iter()
    .any(|word| note.contains(word))
}

pub(super) fn word_in_focus(focus: &str, word: &str) -> bool {
    contains_word(focus, word)
        || (word.len() >= 4
            && focus.split(|c: char| !c.is_alphanumeric()).any(|token| {
                token
                    .strip_prefix(word)
                    .is_some_and(|rest| matches!(rest, "s" | "es" | "ing" | "ed" | "er" | "ers"))
            }))
}
