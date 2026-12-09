use crate::{fused_ranked, Tool};

/// A role in a stack or toolkit. Every pick is a tool already on the shelf.
#[derive(Clone, Debug)]
pub struct StackRole {
    pub role: String,
    pub pick: String,
    pub why: String,
    pub how_to_use: String,
    pub on_pc: bool,
    pub backup: Option<String>,
    pub confidence: f32,
    pub gap: bool,
}

#[derive(Clone, Debug)]
pub struct StackPlan {
    pub goal: String,
    pub scope_note: String,
    pub roles: Vec<StackRole>,
    pub gaps: Vec<String>,
    pub suggested_additions: Vec<String>,
    pub build_order: Vec<String>,
}

const KNOWN_MISSING: &[(&str, &[&str])] = &[
    ("Semgrep", &["security", "red team", "pentest", "pen test", "audit", "scan"]),
    ("Trivy", &["security", "red team", "pentest", "dependency", "container"]),
    ("gitleaks", &["security", "red team", "secret", "audit"]),
    ("OWASP ZAP", &["security", "red team", "pentest", "web app", "vuln"]),
    ("garak", &["prompt injection", "llm", "agent security", "red team"]),
    ("promptfoo", &["prompt injection", "llm", "agent security", "eval"]),
];

/// Words that show up in almost every goal and must not count as a match.
const GENERIC: &[&str] = &[
    "app", "apps", "build", "make", "tool", "tools", "setup", "using", "want", "automate",
    "automation", "system", "workflow", "content", "local", "organize", "turn", "into",
];

/// Short tokens that are real technologies, not noise.
const SHORT_OK: &[&str] = &["3d", "mcp", "api", "os", "ui"];

/// Three-letter words that name a real job. "red" and "web" are not in here.
const KEEP3: &[&str] = &["pet", "rag", "llm", "tts"];

/// Words that match too many tools to justify a role on their own.
const WEAK: &[&str] = &["team", "game", "data", "model", "server", "night", "media", "windows"];

/// Hint anchors that are common enough to trust the meaning-search order.
const COMMON_ANCHOR: &[&str] = &[
    "design", "model", "server", "application", "testing", "windows", "desktop", "content",
    "system", "video", "photo", "local", "chat", "agent", "skill", "website", "social",
    "pipeline", "scraper", "trading", "deploy", "hosting", "character",
];

/// Hint queries. They are not a menu of goals. A hint runs only when the
/// goal text already contains one of its phrases, then the shelf is searched
/// for that part of the job. A miss becomes a gap.
const HINTS: &[(&[&str], &str, &str)] = &[
    (&["red team", "pentest", "pen test", "security audit", "vuln"], "web vulnerability scanner", "Web vulnerability scanning"),
    (&["red team", "secret", "security audit", "pentest"], "secret and dependency scanner", "Secret and dependency scanning"),
    (&["red team", "pentest", "fuzz"], "fuzzing", "Auth and API fuzzing"),
    (&["red team", "prompt injection", "llm security", "agent security"], "prompt injection testing", "Prompt-injection testing"),
    (&["static", "sast", "code scan", "security audit"], "static code security scan", "Static code scanning"),
    (&["website", "web site", "landing page"], "website design", "Website design"),
    (&["website", "web site", "landing page"], "deploy hosting", "Website hosting"),
    (&["website", "web site"], "website database and auth", "Website backend"),
    (&["desktop", "windows"], "windows desktop application", "Desktop app"),
    (&["scrape", "crawler", "scraper"], "web scraper", "Scraper"),
    (&["pipeline"], "data pipeline", "Data pipeline"),
    (&["video", "photo"], "video and photo editing", "Picture and video"),
    (&["3d", "character", "blender"], "3d character model", "3D character"),
    (&["sprite"], "game sprite sheet", "Game sprite"),
    (&["pet"], "desktop pet", "Desktop pet"),
    (&["mcp"], "mcp server", "MCP server"),
    (&["skill", "claude"], "claude skill", "Claude skill"),
    (&["chat"], "local ai chat", "Local chat"),
    (&["social", "instagram"], "social media content", "Social content"),
    (&["trading", "trade", "stocks", "bot"], "ai trading agent", "Trading"),
    (&["deploy", "host", "ship"], "deploy and host an application", "Hosting and deploy"),
    (&["agent"], "tool calling agent", "Tool-calling agent"),
];

fn category_of(tool: &Tool) -> String {
    tool.category.clone().unwrap_or_else(|| "Other".to_string())
}

fn why_line(tool: &Tool) -> String {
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

fn how_to_use(tool: &Tool) -> String {
    let mut parts = vec![tool.how_used.clone()];
    if !tool.link.is_empty() {
        parts.push(format!("Page: {}", tool.link));
    } else if tool.repo.contains('/') {
        parts.push(format!("Repo: https://github.com/{}", tool.repo));
    }
    if tool.kind == "mcp" {
        parts.push("This entry is an MCP server. Use the connection steps in its how-to line.".into());
    }
    if tool.on_pc {
        parts.push("Marked on this PC. No install path is stored in the index.".into());
    }
    parts.retain(|part| !part.is_empty());
    parts.join(" ")
}

fn confidence(score: f32, best: f32) -> f32 {
    if best <= 0.0 {
        return 0.0;
    }
    (score / best).clamp(0.0, 1.0)
}

fn goal_has(goal: &str, words: &[&str]) -> bool {
    words.iter().any(|word| goal.contains(word))
}

fn haystack(tool: &Tool) -> String {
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

fn contains_word(hay: &str, word: &str) -> bool {
    hay.split(|c: char| !c.is_alphanumeric()).any(|token| token == word)
}

fn distinctive_words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for raw in text.split_whitespace() {
        let word = raw.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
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

fn usable(tool: &Tool) -> bool {
    !tool.note.as_deref().unwrap_or("").to_lowercase().contains("deleted")
}

fn word_hits(tool: &Tool, words: &[String]) -> usize {
    let hay = haystack(tool);
    let visual = tool.topics.iter().any(|topic| topic == "3d" || topic == "pictures");
    words.iter().filter(|word| {
        if WEAK.contains(&word.as_str()) {
            return false;
        }
        if *word == "3d" {
            return tool.topics.iter().any(|topic| topic == "3d");
        }
        if *word == "character" && words.iter().any(|other| other == "3d" || other == "sprite") && !visual {
            return false;
        }
        if SHORT_OK.contains(&word.as_str()) {
            return contains_word(&hay, word);
        }
        contains_word(&hay, word)
    }).count()
}

fn phrase_hits(tool: &Tool, goal: &str) -> usize {
    let hay = haystack(tool);
    if goal.contains("red team") && (hay.contains("red team") || contains_word(&hay, "redteam")) {
        2
    } else {
        0
    }
}

fn mentions_any(tool: &Tool, words: &[String]) -> bool {
    word_hits(tool, words) > 0
}

fn strong_words(words: &[String]) -> Vec<String> {
    let strong: Vec<String> = words.iter().filter(|word| word.len() >= 5 || SHORT_OK.contains(&word.as_str())).cloned().collect();
    if strong.is_empty() { words.to_vec() } else { strong }
}

/// Break any goal into roles by searching the shelf and grouping the
/// strongest matches by the category already on each tool.
pub fn plan_stack(tools: &[Tool], goal: &str, constraints: Option<&str>) -> StackPlan {
    let mut query = goal.trim().to_string();
    if let Some(extra) = constraints.map(str::trim).filter(|text| !text.is_empty()) {
        query.push(' ');
        query.push_str(extra);
    }
    let goal_l = query.to_lowercase();
    let words = distinctive_words(&goal_l);
    let securityish = goal_has(&goal_l, &["red team", "pentest", "pen test", "security", "audit", "vuln"]);
    let ranked = fused_ranked(tools, &query);
    let best_score = ranked.first().map(|row| row.score).unwrap_or(0.0);

    let mut candidates: Vec<(usize, usize)> = ranked
        .iter()
        .take(40)
        .enumerate()
        .filter_map(|(order, row)| {
            let tool = &tools[row.index];
            if !usable(tool) {
                return None;
            }
            let security_tool = tool.topics.iter().any(|topic| topic == "safety" || topic == "testing");
            if security_tool != securityish && security_tool {
                return None;
            }
            let hits = word_hits(tool, &words) + phrase_hits(tool, &goal_l);
            if !words.is_empty() && hits == 0 {
                return None;
            }
            Some((hits, order))
        })
        .collect();
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

    let mut seen_cat = Vec::<String>::new();
    let mut roles = Vec::new();
    for (_, order) in candidates.iter().take(12) {
        if roles.len() >= 3 {
            break;
        }
        let row = &ranked[*order];
        let tool = &tools[row.index];
        let cat = category_of(tool);
        if seen_cat.iter().any(|seen| seen == &cat) {
            continue;
        }
        seen_cat.push(cat.clone());
        let backup = candidates.iter().find_map(|(_, other_order)| {
            let other = &ranked[*other_order];
            (other.index != row.index && category_of(&tools[other.index]) == cat)
                .then(|| tools[other.index].name.clone())
        });
        roles.push(StackRole {
            role: cat,
            pick: tool.name.clone(),
            why: why_line(tool),
            how_to_use: how_to_use(tool),
            on_pc: tool.on_pc,
            backup,
            confidence: confidence(row.score, best_score),
            gap: false,
        });
    }

    let mut gaps = Vec::new();
    for (needles, search, label) in HINTS {
        if !goal_has(&goal_l, needles) {
            continue;
        }
        let hint_owned = strong_words(&distinctive_words(search));
        let anchor = hint_owned.iter().max_by_key(|word| word.len()).cloned().unwrap_or_default();
        let hint_ranked = fused_ranked(tools, search);
        let anchor_common = COMMON_ANCHOR.contains(&anchor.as_str());
        let needs_both = search.contains("prompt injection");
        let hit = hint_ranked.iter().take(12).find(|row| {
            let tool = &tools[row.index];
            let security_tool = tool.topics.iter().any(|topic| topic == "safety" || topic == "testing");
            let security_ok = !securityish || security_tool;
            usable(tool)
                && security_ok
                && (!needs_both || contains_word(&haystack(tool), "prompt"))
                && (anchor.is_empty() || contains_word(&haystack(tool), &anchor) || (anchor_common && mentions_any(tool, &hint_owned)))
        });
        let Some(top) = hit else {
            let already = roles.iter().any(|role| {
                tools.iter().any(|tool| {
                    tool.name == role.pick
                        && contains_word(&haystack(tool), &anchor)
                        && (!needs_both || contains_word(&haystack(tool), "prompt"))
                })
            });
            if !already && !gaps.iter().any(|gap| gap == label) {
                gaps.push((*label).to_string());
            }
            continue;
        };
        let tool = &tools[top.index];
        let covered = roles.iter().any(|role| {
            role.pick == tool.name
                || tools.iter().any(|existing| {
                    existing.name == role.pick
                        && category_of(existing) == category_of(tool)
                        && (anchor.is_empty() || contains_word(&haystack(existing), &anchor))
                })
        });
        if covered {
            continue;
        }
        if roles.len() >= 6 {
            continue;
        }
        let backup = hint_ranked.iter().take(12).find(|other| {
            other.index != top.index && usable(&tools[other.index]) && contains_word(&haystack(&tools[other.index]), &anchor)
        });
        roles.push(StackRole {
            role: (*label).to_string(),
            pick: tool.name.clone(),
            why: why_line(tool),
            how_to_use: how_to_use(tool),
            on_pc: tool.on_pc,
            backup: backup.map(|other| tools[other.index].name.clone()),
            confidence: confidence(top.score, best_score.max(top.score)),
            gap: false,
        });
    }

    let mut suggested = Vec::new();
    if securityish {
        for (name, _) in KNOWN_MISSING {
            let present = tools.iter().any(|tool| tool.name.eq_ignore_ascii_case(name) || tool.name.to_lowercase().contains(&name.to_lowercase()));
            if !present {
                suggested.push((*name).to_string());
            }
        }
    }

    if roles.is_empty() {
        gaps.push("No shelf category scored as a real match for this goal.".into());
    }

    let build_order = roles.iter().map(|role| role.role.clone()).collect();
    let scope_note = if securityish {
        "Test only apps and targets you own or are authorized to test. Do not point these tools at anyone else's system."
    } else {
        "Use only the tools named here. They are already on the shelf. A gap means the shelf had nothing that matched that part of the job."
    };

    StackPlan {
        goal: goal.trim().to_string(),
        scope_note: scope_note.to_string(),
        roles,
        gaps,
        suggested_additions: suggested,
        build_order,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundled_tools;

    fn assert_real(plan: &StackPlan) {
        let tools = bundled_tools();
        assert!(!plan.roles.is_empty() || !plan.gaps.is_empty(), "{}", plan.goal);
        for role in &plan.roles {
            assert!(tools.iter().any(|tool| tool.name == role.pick), "invented pick {}", role.pick);
            if let Some(backup) = &role.backup {
                assert!(tools.iter().any(|tool| tool.name == *backup), "invented backup {backup}");
            }
        }
        println!(
            "PLAN {}\n  picks: {}\n  gaps: {}\n  add: {}",
            plan.goal,
            plan.roles.iter().map(|role| {
                match &role.backup {
                    Some(backup) => format!("{}={} ({})", role.role, role.pick, backup),
                    None => format!("{}={}", role.role, role.pick),
                }
            }).collect::<Vec<_>>().join(" | "),
            if plan.gaps.is_empty() { "none".into() } else { plan.gaps.join(", ") },
            if plan.suggested_additions.is_empty() { "none".into() } else { plan.suggested_additions.join(", ") }
        );
    }

    #[test]
    fn plans_for_many_goals() {
        let tools = bundled_tools();
        let goals = [
            "build a website",
            "make a desktop app",
            "a tool-calling agent",
            "a Claude skill",
            "red team my web app",
            "build a trading bot",
            "a web scraper and data pipeline",
            "automate video and photo editing",
            "turn a 3D character into a game sprite",
            "a desktop pet for Windows",
            "build an MCP server",
            "a local AI chat setup",
            "a social media content workflow",
            "deploy an app",
            "organize a neighborhood astronomy night",
        ];
        for goal in goals {
            let plan = plan_stack(&tools, goal, None);
            assert_real(&plan);
        }
        let site = plan_stack(&tools, "build a website", None);
        let names: Vec<_> = site.roles.iter().map(|role| role.pick.as_str()).collect();
        assert!(names.iter().any(|name| *name == "Figma" || *name == "Supabase" || *name == "Coolify"), "{names:?}");
        let red = plan_stack(&tools, "red team my web app", None);
        assert!(red.scope_note.contains("authorized"));
        assert!(red.roles.iter().any(|role| {
            let tools = bundled_tools();
            tools.iter().any(|tool| tool.name == role.pick && (tool.topics.iter().any(|topic| topic == "safety" || topic == "testing")))
        }));
        assert!(red.suggested_additions.iter().any(|name| name == "Semgrep"));
        assert!(!red.suggested_additions.iter().any(|name| name.eq_ignore_ascii_case("nuclei")));
    }
}
