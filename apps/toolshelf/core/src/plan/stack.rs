//! The whole-goal planner: one pick per role, gaps, and a build order.

use super::*;

pub(super) const KNOWN_MISSING: &[(&str, &[&str])] = &[
    (
        "Semgrep",
        &[
            "security", "red team", "pentest", "pen test", "audit", "scan",
        ],
    ),
    (
        "Trivy",
        &["security", "red team", "pentest", "dependency", "container"],
    ),
    ("gitleaks", &["security", "red team", "secret", "audit"]),
    (
        "OWASP ZAP",
        &["security", "red team", "pentest", "web app", "vuln"],
    ),
    (
        "garak",
        &["prompt injection", "llm", "agent security", "red team"],
    ),
    (
        "promptfoo",
        &["prompt injection", "llm", "agent security", "eval"],
    ),
];

pub(super) fn push_role(
    roles: &mut Vec<StackRole>,
    role: &str,
    tool: &Tool,
    backup: Option<String>,
    confidence: f32,
) {
    if roles
        .iter()
        .any(|existing| existing.pick == tool.name || existing.role == role)
    {
        return;
    }
    roles.push(StackRole {
        role: role.to_string(),
        pick: tool.name.clone(),
        why: why_line(tool),
        how_to_use: how_to_use(tool),
        on_pc: tool.on_pc,
        backup,
        confidence,
        gap: false,
    });
}

pub(super) fn suggested_additions(tools: &[Tool], securityish: bool) -> Vec<String> {
    let mut suggested = Vec::new();
    if !securityish {
        return suggested;
    }
    for (name, _) in KNOWN_MISSING {
        let present = tools.iter().any(|tool| {
            tool.name.eq_ignore_ascii_case(name)
                || tool.name.to_lowercase().contains(&name.to_lowercase())
        });
        if !present {
            suggested.push((*name).to_string());
        }
    }
    suggested
}

/// Words that name the product being asked for, not the verb and not a
/// filler. "mobile" is one. "build" and "application" are not.
pub(super) fn outcome_nouns(goal: &str) -> Vec<String> {
    const VERBS: &[&str] = &[
        "build", "create", "develop", "make", "edit", "write", "scaffold", "design", "retouch",
        "automate", "check", "turn", "organize", "generate",
    ];
    const BROAD: &[&str] = &[
        "application",
        "system",
        "platform",
        "software",
        "project",
        "thing",
        "stuff",
        "setup",
    ];
    const STOP4: &[&str] = &[
        "with", "from", "your", "this", "that", "into", "over", "just", "also", "when", "what",
        "have", "they", "them", "then", "than", "some", "more", "only", "even", "each", "both",
        "same", "very", "well", "much", "many", "like", "want", "need", "help", "file", "tool",
    ];
    const SHORT_KEEP: &[&str] = &["pdf", "png", "jpg", "jpeg", "gif", "svg", "llm", "qr"];
    let mut words = distinctive_words(goal);
    for raw in goal.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if SHORT_KEEP.iter().any(|keep| *keep == word) && !words.iter().any(|seen| seen == &word) {
            words.push(word);
        }
    }
    words
        .into_iter()
        .filter(|word| {
            (word.len() >= 4 || SHORT_KEEP.iter().any(|keep| keep == word))
                && !VERBS.iter().any(|skip| skip == word)
                && !BROAD.iter().any(|skip| skip == word)
                && !STOP4.iter().any(|skip| skip == word)
                && !NOT_SUBJECT.iter().any(|skip| skip == word)
        })
        .collect()
}

pub(super) fn outcome_hit(focus: &str, word: &str) -> bool {
    if word_in_focus(focus, word) {
        return true;
    }
    if word.len() >= 7 {
        let stem = &word[..6];
        return focus
            .split(|c: char| !c.is_alphanumeric())
            .any(|token| token.starts_with(stem) && token.len() > stem.len());
    }
    false
}

pub(super) fn outcome_label(goal: &str) -> String {
    const LEAD: &[&str] = &[
        "build", "create", "develop", "make", "edit", "write", "scaffold", "design", "retouch",
        "a", "an", "the", "my", "our",
    ];
    let words: Vec<&str> = goal.split_whitespace().collect();
    let mut start = 0;
    while start < words.len() && LEAD.contains(&words[start]) {
        start += 1;
    }
    if start >= words.len() {
        return "This job".to_string();
    }
    let mut label = words[start..].join(" ");
    if let Some(first) = label.chars().next() {
        label.replace_range(..first.len_utf8(), &first.to_uppercase().to_string());
    }
    label
}

pub(super) fn wants_a_builder(goal: &str) -> bool {
    let verb = goal_has(goal, &["build", "create", "develop", "scaffold", "write"])
        || (goal_has(goal, &["make"])
            && goal_has(goal, &["app", "server", "page", "website", "game", "bot"]));
    let product = goal.split_whitespace().any(|word| {
        let word = word.trim_matches(|c: char| !c.is_alphanumeric());
        word == "app"
            || word == "application"
            || word == "server"
            || word == "page"
            || word == "website"
            || word == "game"
            || word == "bot"
            || word == "chatbot"
    });
    verb && product
}

pub(super) fn is_builder(tool: &Tool, focus: &str) -> bool {
    tool.kind == "library"
        || contains_phrase(focus, "framework")
        || contains_phrase(focus, "sdk")
        || contains_phrase(focus, "builder")
        || contains_phrase(focus, "builds ")
        || contains_phrase(focus, "for building")
}

/// Break any goal into roles. Specific parts of the job (a website's backend,
/// a game's physics) are filled first, from tools whose own text says they do
/// that part. A category search is used only when no part of the job matched.
/// The part of a goal that says what the thing must do. "A website that
/// removes the background from photos" gives "removes the background from
/// photos".
pub(super) fn job_clause(goal: &str) -> Option<String> {
    let goal = normalize_goal(goal);
    for marker in [" that ", " which "] {
        if let Some(at) = goal.find(marker) {
            let clause = goal[at + marker.len()..].trim();
            if clause.split_whitespace().count() >= 2 {
                return Some(clause.to_string());
            }
        }
    }
    None
}

/// The most parts a plan lists, not counting tools the person named.
const MOST_ROLES: usize = 6;

/// Plan a job, with every tool the goal names in it and none it rules out.
pub fn plan_stack(tools: &[Tool], goal: &str, constraints: Option<&str>) -> StackPlan {
    let query = whole_query(goal, constraints);
    let asked = asked_for(tools, &query);
    let mut plan = plan_parts(tools, goal, constraints);
    for index in asked.named.iter().rev() {
        add_named(&mut plan.roles, tools, *index, &asked.named);
    }
    let is_named = |role: &StackRole| asked.named.iter().any(|index| tools[*index].name == role.pick);
    while plan.roles.len() > MOST_ROLES {
        let Some(last) = plan.roles.iter().rposition(|role| !is_named(role)) else { break };
        plan.roles.remove(last);
    }
    for program in asked.missing.iter().rev() {
        plan.gaps.insert(0, format!("{program} (you named it, but it is not on the shelf yet)"));
    }
    plan.build_order = plan.roles.iter().map(|role| role.role.clone()).collect();
    plan
}

/// Put a tool the person named in the plan. It takes over a part it was the
/// backup for; otherwise it gets a line of its own at the front.
fn add_named(roles: &mut Vec<StackRole>, tools: &[Tool], index: usize, named: &[usize]) {
    let tool = &tools[index];
    if roles.iter().any(|role| role.pick == tool.name) {
        return;
    }
    let why = format!("You named it. {}", why_line(tool));
    let is_named = |name: &str| named.iter().any(|other| tools[*other].name == name);
    let backup_for = roles
        .iter_mut()
        .find(|role| role.backup.as_deref() == Some(tool.name.as_str()) && !is_named(&role.pick));
    if let Some(role) = backup_for {
        role.backup = Some(std::mem::replace(&mut role.pick, tool.name.clone()));
        role.why = why;
        role.how_to_use = how_to_use(tool);
        role.on_pc = tool.on_pc;
        role.confidence = 1.0;
        return;
    }
    roles.insert(
        0,
        StackRole {
            role: format!("Use {}", tool.name),
            pick: tool.name.clone(),
            why,
            how_to_use: how_to_use(tool),
            on_pc: tool.on_pc,
            backup: None,
            confidence: 1.0,
            gap: false,
        },
    );
}

/// The parts of a job, found from what the goal is about. A wrapper such as
/// a website or an app is planned from its own parts (design, hosting,
/// backend). The job it exists to do needs a tool of its own, so that clause
/// is planned too and its pick goes first.
pub(super) fn plan_parts(tools: &[Tool], goal: &str, constraints: Option<&str>) -> StackPlan {
    let (mut plan, known_job) = plan_whole(tools, goal, constraints);
    if let Some(clause) = job_clause(goal) {
        let (job, known_clause) = plan_whole(tools, &clause, constraints);
        // The job itself is part of the plan: a part nothing on the shelf
        // does is a gap, not dropped. When the goal is only a named tool and
        // what to make with it, the clause describes the result.
        let asked = asked_for(tools, &whole_query(goal, constraints));
        let describes = !known_job && !known_clause && !(asked.named.is_empty() && asked.missing.is_empty());
        for gap in job.gaps.iter().filter(|_| !describes) {
            if !plan.gaps.contains(gap) {
                plan.gaps.push(gap.clone());
            }
        }
        if let Some(role) = job.roles.into_iter().next() {
            let known = plan.roles.iter().any(|have| {
                have.pick == role.pick
                    || have.role == role.role
                    || have.backup.as_deref() == Some(role.pick.as_str())
            });
            if !known && plan.roles.len() < MOST_ROLES {
                plan.build_order.insert(0, role.role.clone());
                plan.roles.insert(0, role);
            }
        }
    }
    plan
}

fn whole_query(goal: &str, constraints: Option<&str>) -> String {
    let goal = goal.trim();
    match constraints.map(str::trim).filter(|text| !text.is_empty()) {
        Some(extra) => format!("{goal} {extra}"),
        None => goal.to_string(),
    }
}

/// Plan one goal. Also says whether any known kind of job was found in it.
fn plan_whole(tools: &[Tool], goal: &str, constraints: Option<&str>) -> (StackPlan, bool) {
    let query = whole_query(goal, constraints);
    let asked = asked_for(tools, &query);
    let job_l = normalize_goal(&asked.job);
    // A tool the goal rules out must not steer the search either.
    let goal_l = if asked.refused.is_empty() { normalize_goal(&query) } else { job_l.clone() };
    let words = distinctive_words(&goal_l);
    let securityish = goal_has(
        &goal_l,
        &[
            "red team",
            "pentest",
            "pen test",
            "security",
            "audit",
            "vuln",
            "vulnerability",
            "vulnerabilities",
            "security hole",
        ],
    );
    let ranked = fused_ranked(tools, &query);
    let best_score = ranked.first().map(|row| row.score).unwrap_or(0.0);
    let focus: Vec<String> = tools.iter().map(focus_blob).collect();
    let body: Vec<String> = tools.iter().map(haystack).collect();

    let mut roles: Vec<StackRole> = Vec::new();
    let mut gaps: Vec<String> = Vec::new();
    let mut hinted = false;
    for hint in HINTS {
        if !hint_triggered(hint, &job_l) {
            continue;
        }
        hinted = true;
        let mut hits = rank_hint(tools, &focus, &body, hint, &goal_l, securityish);
        if hits.iter().any(|hit| !set_aside(&tools[hit.index])) {
            hits.retain(|hit| !set_aside(&tools[hit.index]));
        }
        hits = prefer_subject(tools, &focus, hits, hint, &goal_l);
        hits.retain(|hit| !asked.refused.contains(&hit.index));
        let gap_label = refine_hits(&focus, hint, &goal_l, &mut hits);
        let nouns = outcome_nouns(&goal_l);
        for hit in hits.iter_mut() {
            let text = &focus[hit.index];
            for word in &nouns {
                if word_in_focus(text, word) {
                    hit.score += 2;
                }
            }
            if goal_has(&goal_l, &["convert", "format", "mp4", "mov"])
                && (contains_phrase(text, "video conversion")
                    || contains_phrase(text, "transcoding"))
            {
                hit.score += 8;
            }
        }
        hits.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then(a.rank.cmp(&b.rank))
                .then(a.index.cmp(&b.index))
        });
        let Some(top) = hits.first() else {
            let satisfied = roles.iter().any(|role| {
                tools.iter().enumerate().any(|(index, tool)| {
                    tool.name == role.pick
                        && hint_score(&focus[index], &body[index], hint, &goal_l) > 0
                })
            });
            if !satisfied && !gaps.iter().any(|gap| gap == &gap_label) {
                gaps.push(gap_label);
            }
            continue;
        };
        if roles.len() >= MOST_ROLES {
            continue;
        }
        let pick_focus = focus_hits_for_hint(&focus[top.index], hint);
        let backup = hits.iter().skip(1).find(|hit| {
            if tools[hit.index].name == tools[top.index].name {
                return false;
            }
            let hits_on_role = focus_hits_for_hint(&focus[hit.index], hint);
            if hint.accept.is_empty() {
                hits_on_role > 0 && (pick_focus < 2 || hits_on_role >= pick_focus)
            } else {
                hits_on_role > 0 && hits_on_role * 2 >= pick_focus
            }
        });
        let subjects = subject_words(&goal_l);
        let subject_hits = subjects
            .iter()
            .filter(|word| word_in_focus(&focus[top.index], word))
            .count();
        let role_confidence = if !subjects.is_empty() && subject_hits > 0 {
            (subject_hits as f32 / subjects.len() as f32)
                .max(0.6)
                .min(1.0)
        } else if hint.accept.is_empty() {
            let denom = strong_words(&distinctive_words(hint.search)).len().max(1) as f32;
            (pick_focus as f32 / denom).clamp(0.0, 1.0)
        } else {
            (pick_focus as f32 / 2.0).clamp(0.0, 1.0)
        };
        let role_label = if hint.label == "Database"
            && contains_phrase(&focus[top.index], "context database")
            && !contains_phrase(&focus[top.index], "postgres")
        {
            "Agent context database"
        } else {
            hint.label
        };
        push_role(
            &mut roles,
            role_label,
            &tools[top.index],
            backup.map(|hit| tools[hit.index].name.clone()),
            role_confidence,
        );
    }

    if !roles.is_empty() {
        let build_order = roles.iter().map(|role| role.role.clone()).collect();
        let scope_note = if securityish {
            "Test only apps and targets you own or are authorized to test. Do not point these tools at anyone else's system."
        } else {
            "Use only the tools named here. They are already on the shelf. A gap means the shelf had nothing that matched that part of the job."
        };
        let suggested = suggested_additions(tools, securityish);
        let plan = StackPlan {
            goal: goal.trim().to_string(),
            scope_note: scope_note.to_string(),
            roles,
            gaps,
            suggested_additions: suggested,
            build_order,
        };
        return (plan, true);
    }

    if hinted {
        let build_order = roles.iter().map(|role| role.role.clone()).collect();
        let plan = StackPlan {
            goal: goal.trim().to_string(),
            scope_note: "Use only the tools named here. They are already on the shelf. A gap means the shelf had nothing that matched that part of the job.".into(),
            roles,
            gaps,
            suggested_additions: suggested_additions(tools, securityish),
            build_order,
        };
        return (plan, true);
    }

    let nouns = outcome_nouns(&goal_l);
    let building = wants_a_builder(&goal_l);
    let label = outcome_label(&goal_l);
    let mut chosen: Option<(i32, usize)> = None;
    for row in &ranked {
        let tool = &tools[row.index];
        if !usable(tool) || set_aside(tool) || asked.refused.contains(&row.index) {
            continue;
        }
        if security_topic(tool)
            && !securityish
            && !goal_has(
                &goal_l,
                &["password", "credential", "vault", "spyware", "stalker"],
            )
        {
            continue;
        }
        let focus = deliver_blob(tool);
        if building && !is_builder(tool, &focus) {
            continue;
        }
        let specific: Vec<&String> = nouns.iter().filter(|word| word.len() >= 6).collect();
        let needed: Vec<&String> = if specific.is_empty() {
            nouns.iter().collect()
        } else {
            specific
        };
        let hits = if nouns.is_empty() {
            if word_hits(tool, &words) == 0 {
                continue;
            }
            1
        } else {
            if needed.iter().any(|word| !outcome_hit(&focus, word)) {
                continue;
            }
            let count = nouns
                .iter()
                .filter(|word| outcome_hit(&focus, word))
                .count() as i32;
            if count == 0 {
                continue;
            }
            count
        };
        if chosen.map(|(best, _)| hits > best).unwrap_or(true) {
            chosen = Some((hits, row.index));
        }
    }
    if let Some((_, index)) = chosen {
        let row = ranked.iter().find(|row| row.index == index);
        // How well the pick fits the goal on its own terms; without the
        // meaning model, its score against the best one.
        let sure = row.and_then(|row| row.confidence()).unwrap_or_else(|| {
            confidence(row.map(|row| row.score).unwrap_or(0.0), best_score)
        });
        push_role(&mut roles, &label, &tools[index], None, sure);
    } else if asked.named.is_empty() && asked.missing.is_empty() {
        gaps.push(label);
    }

    let suggested = suggested_additions(tools, securityish);

    let build_order = roles.iter().map(|role| role.role.clone()).collect();
    let scope_note = if securityish {
        "Test only apps and targets you own or are authorized to test. Do not point these tools at anyone else's system."
    } else {
        "Use only the tools named here. They are already on the shelf. A gap means the shelf had nothing that matched that part of the job."
    };

    let plan = StackPlan {
        goal: goal.trim().to_string(),
        scope_note: scope_note.to_string(),
        roles,
        gaps,
        suggested_additions: suggested,
        build_order,
    };
    (plan, false)
}
