//! Matching hints to a goal and scoring the tools a hint finds.

use super::*;

pub(super) fn hint_triggered(hint: &Hint, goal: &str) -> bool {
    goal_has(goal, hint.any)
        && (hint.also.is_empty() || goal_has(goal, hint.also))
        && !goal_has(goal, hint.unless)
}

/// A tool the planner already ruled out for this job. "animate a character"
/// is Blender, not a VTuber, even when the VTuber text says "animated character".
pub(super) fn hint_rejects(tool: &Tool, query: &str) -> bool {
    let goal = normalize_goal(query);
    let focus = focus_blob(tool);
    HINTS.iter().any(|hint| {
        hint_triggered(hint, &goal)
            && hint
                .reject
                .iter()
                .any(|phrase| contains_phrase(&focus, phrase))
    })
}

/// The tool's own text matches what the active hint says the job needs,
/// such as "rigging" for "animate a character".
pub(super) fn hint_accepts(tool: &Tool, query: &str) -> bool {
    let goal = normalize_goal(query);
    let focus = focus_blob(tool);
    HINTS.iter().any(|hint| {
        hint_triggered(hint, &goal)
            && hint
                .accept
                .iter()
                .any(|phrase| contains_phrase(&focus, phrase))
    })
}

/// The active hint rejects the tool for a phrase the job itself does not ask
/// for, the same test `hint_score` uses. "animate a character" rejects the
/// "animation runtime" library; "swap a face" keeps a face-swap tool.
/// Security-only hints are left out: their rejections keep password managers
/// out of pentest picks, not out of "manage passwords".
pub(super) fn hint_rejects_unasked(tool: &Tool, query: &str) -> bool {
    let goal = normalize_goal(query);
    let focus = focus_blob(tool);
    HINTS.iter().any(|hint| {
        !hint.security_only
            && hint_triggered(hint, &goal)
            && hint
                .reject
                .iter()
                .any(|phrase| contains_phrase(&focus, phrase) && !goal.contains(phrase))
    })
}

/// When the goal names a subject that some shelf tools actually cover, a
/// generic role (a scraper, a video tool) has to be one of those tools.
pub(super) fn prefer_subject(
    tools: &[Tool],
    focus: &[String],
    hits: Vec<ScoredHit>,
    hint: &Hint,
    goal: &str,
) -> Vec<ScoredHit> {
    let subjects = subject_words(goal);
    if subjects.is_empty() {
        return hits;
    }
    let mut specific = Vec::new();
    for (index, tool) in tools.iter().enumerate() {
        if !usable(tool) || set_aside(tool) {
            continue;
        }
        if !subjects
            .iter()
            .any(|word| word_in_focus(&focus[index], word))
        {
            continue;
        }
        let score = hint_score(&focus[index], "", hint, goal);
        // A fetcher pulls data in: a scraper, crawler, downloader, or API
        // wrapper. A backend that merely has an API is not one.
        let fetcher = focus[index].contains("scrap")
            || focus[index].contains("crawl")
            || focus[index].contains("download")
            || word_in_focus(&focus[index], "fetch")
            || word_in_focus(&focus[index], "wrapper");
        let mut bonus = 0;
        if hint.label == "Scraper" {
            if focus[index].contains("scrap")
                || focus[index].contains("download")
                || word_in_focus(&focus[index], "wrapper")
                || word_in_focus(&focus[index], "posts")
            {
                bonus += 3;
            }
            if focus[index].contains("analytics")
                || focus[index].contains("dashboard")
                || focus[index].contains("lora")
                || focus[index].contains("influencer")
            {
                bonus -= 5;
            }
        }
        if score > 0 || (hint.label == "Scraper" && fetcher) {
            specific.push(ScoredHit {
                index,
                score: score.max(1) + 4 + bonus,
                rank: 0,
            });
        }
    }
    if specific.is_empty() {
        return hits;
    }
    specific.sort_by(|a, b| b.score.cmp(&a.score).then(a.index.cmp(&b.index)));
    specific
}

pub(super) fn hint_score(focus: &str, body: &str, hint: &Hint, goal: &str) -> i32 {
    for phrase in hint.reject {
        if contains_phrase(focus, phrase) && !goal.contains(phrase) {
            return -1;
        }
    }
    if !hint.accept.is_empty() {
        if hint.label == "Database" {
            if goal_has(goal, &["postgres"]) && !contains_phrase(focus, "postgres") {
                return -1;
            }
            if goal_has(goal, &["sqlite"])
                && !(contains_phrase(focus, "sqlite") && contains_phrase(focus, "database"))
            {
                return -1;
            }
            if goal_has(goal, &["mysql"]) && !contains_phrase(focus, "mysql") {
                return -1;
            }
            // OpenViking stores agent memory, not an application's own rows.
            if stores_app_data(goal)
                && contains_phrase(focus, "context database")
                && !contains_phrase(focus, "postgres")
                && !contains_phrase(focus, "backend as a service")
            {
                return -1;
            }
        }
        if hint.label == "Marketing video"
            && !goal.contains("launch")
            && !goal.contains("product demo")
            && contains_phrase(focus, "launch video")
        {
            return -1;
        }
        let mut score = 0;
        for phrase in hint.accept {
            if contains_phrase(focus, phrase) {
                let mut add = if phrase.len() >= 10 { 3 } else { 1 };
                if phrase.len() >= 6 && goal.contains(phrase) {
                    add += 3;
                }
                score += add;
            }
        }
        if score <= 0 {
            return -1;
        }
        if !hint.also_focus.is_empty()
            && !hint
                .also_focus
                .iter()
                .any(|phrase| contains_phrase(focus, phrase))
        {
            return -1;
        }
        return score;
    }
    let owned = strong_words(&distinctive_words(hint.search));
    let anchor = owned
        .iter()
        .max_by_key(|word| word.len())
        .cloned()
        .unwrap_or_default();
    let anchor_common = COMMON_ANCHOR.contains(&anchor.as_str());
    let hay = format!("{focus}\n{body}");
    let prompt_ok = !hint.search.contains("prompt injection") || contains_word(&hay, "prompt");
    if !hint.also_focus.is_empty()
        && !hint
            .also_focus
            .iter()
            .any(|phrase| contains_phrase(focus, phrase))
    {
        return -1;
    }
    if prompt_ok
        && (anchor.is_empty()
            || contains_word(&hay, &anchor)
            || (anchor_common && owned.iter().any(|word| contains_word(&hay, word))))
    {
        1
    } else {
        -1
    }
}

pub(super) struct ScoredHit {
    pub(super) index: usize,
    pub(super) score: i32,
    pub(super) rank: usize,
}

pub(super) fn rank_hint(
    tools: &[Tool],
    focus: &[String],
    body: &[String],
    hint: &Hint,
    goal: &str,
    securityish: bool,
) -> Vec<ScoredHit> {
    let ranked = fused_ranked(tools, hint.search);
    let mut position = vec![usize::MAX; tools.len()];
    for (rank, row) in ranked.iter().enumerate() {
        position[row.index] = rank;
    }
    let mut hits = Vec::new();
    for (index, tool) in tools.iter().enumerate() {
        if !usable(tool) {
            continue;
        }
        if hint
            .accept
            .iter()
            .any(|phrase| *phrase == "tauri" || *phrase == "desktop framework")
            && tool.kind == "app"
        {
            continue;
        }
        if hint.security_only && securityish && !security_topic(tool) {
            continue;
        }
        let score = hint_score(&focus[index], &body[index], hint, goal);
        if score <= 0 {
            continue;
        }
        hits.push(ScoredHit {
            index,
            score,
            rank: position[index],
        });
    }
    hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then(a.rank.cmp(&b.rank))
            .then(a.index.cmp(&b.index))
    });
    hits
}

pub(super) fn focus_hits_for_hint(focus: &str, hint: &Hint) -> i32 {
    if !hint.accept.is_empty() {
        return hint
            .accept
            .iter()
            .filter(|phrase| contains_phrase(focus, phrase))
            .count() as i32;
    }
    let owned = distinctive_words(hint.search);
    owned
        .iter()
        .filter(|word| {
            contains_word(focus, word)
                || (word.len() >= 4
                    && focus
                        .split(|c: char| !c.is_alphanumeric())
                        .any(|token| token.starts_with(word.as_str()) && token.len() > word.len()))
        })
        .count() as i32
}

/// Drop hits that cannot deliver this part of the job. Returns the gap name
/// to use when nothing is left.
pub(super) fn refine_hits(focus: &[String], hint: &Hint, goal: &str, hits: &mut Vec<ScoredHit>) -> String {
    if hint.label == "Picture and video"
        && (goal_has(goal, &["convert", "format", "mp4", "mov"]))
        && goal_has(goal, &["video", "footage", "film"])
    {
        let mut converters = Vec::new();
        for (index, text) in focus.iter().enumerate() {
            if contains_phrase(text, "video conversion") || contains_phrase(text, "transcoding") {
                converters.push(ScoredHit {
                    index,
                    score: 20,
                    rank: 0,
                });
            }
        }
        if !converters.is_empty() {
            *hits = converters;
            return hint.label.to_string();
        }
    }
    if hint.label == "Picture and video"
        && goal_has(goal, &["video", "footage", "film"])
        && !goal_has(goal, &["photo", "picture"])
    {
        hits.retain(|hit| {
            let text = &focus[hit.index];
            contains_phrase(text, "video")
                && !contains_phrase(text, "image editor")
                && !contains_phrase(text, "photo editing")
        });
        if hits.is_empty() {
            return "Video editing".to_string();
        }
    }
    if hint.label == "Picture and video"
        && goal_has(goal, &["photo", "picture"])
        && !goal_has(goal, &["video", "face", "3d", "deepfake"])
    {
        hits.retain(|hit| {
            let text = &focus[hit.index];
            !contains_phrase(text, "face swap")
                && !contains_phrase(text, "deepfake")
                && !contains_phrase(text, "face manipulation")
                && (word_in_focus(text, "photo")
                    || contains_phrase(text, "image edit")
                    || contains_phrase(text, "image editor")
                    || contains_phrase(text, "photo editor"))
        });
        if hits.is_empty() {
            return "Photo editing".to_string();
        }
    }
    if hint.label == "MCP server"
        && goal_has(goal, &["build", "create", "develop", "write", "scaffold"])
    {
        hits.retain(|hit| {
            let text = &focus[hit.index];
            contains_phrase(text, "mcp sdk")
                || contains_phrase(text, "mcp framework")
                || contains_phrase(text, "mcp server framework")
                || contains_phrase(text, "build mcp")
                || contains_phrase(text, "building an mcp")
        });
        if hits.is_empty() {
            return "MCP server framework".to_string();
        }
    }
    hint.label.to_string()
}
