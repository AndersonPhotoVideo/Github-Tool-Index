//! Single-query routing: the order to show tools for one need.

use super::stack::plan_parts;
use super::*;
use crate::meaning::Ranked;

/// How far down the meaning search a tool can sit and still pass the
/// relevance check with only one shared word.
pub(super) const AGREE: usize = 5;
/// How far down the meaning search a plan pick can sit and still move up.
pub(super) const PLAN_AGREE: usize = 8;
/// How many places down a better first choice is looked for.
const NEAR_TOP: usize = 5;
/// How much further off than the nearest phrase on the shelf a tool's own
/// phrase can be and still count as the same need.
const NEED_GAP: f32 = 0.15;

/// The ranking adds up places, so a tool that shares loose words can sit just
/// above one that plainly does the job. Among the first few tools that fit,
/// the one with the most evidence of its own leads. A deleted or retired tool
/// never takes the lead this way.
fn strongest_first(tools: &[Tool], order: &mut Vec<usize>, ranked: &[Ranked]) {
    let row_of = |index: usize| ranked.iter().find(|row| row.index == index);
    let mut best: Option<(usize, f32)> = None;
    let fitting = order.iter().enumerate().filter_map(|(place, index)| {
        let row = row_of(*index)?;
        let alive = usable(&tools[*index]) && (place == 0 || !set_aside(&tools[*index]));
        let fits = alive && row.confidence()? >= Ranked::FIT_LINE;
        fits.then_some((place, row.evidence()))
    });
    for (place, evidence) in fitting.take(NEAR_TOP) {
        if best.is_none_or(|(_, most)| evidence > most) {
            best = Some((place, evidence));
        }
    }
    if let Some((place, _)) = best {
        let index = order.remove(place);
        order.insert(0, index);
    }
}

/// Words that make a query a security job.
pub(super) const SECURITY_WORDS: &[&str] = &[
    "red team",
    "pentest",
    "pen test",
    "security",
    "audit",
    "vuln",
    "vulnerability",
    "vulnerabilities",
    "exploit",
    "hack",
    "hacking",
    "leak",
    "leaked",
    "secret",
    "secrets",
    "password",
    "passwords",
    "credential",
    "credentials",
    "port",
    "ports",
    "intercept",
    "traffic",
    "reverse engineer",
    "binary",
    "phishing",
    "malware",
    "osint",
    "wifi",
];

/// Order for a one-tool search. The meaning search's first choice leads,
/// unless one of the next few has more evidence (`strongest_first`). Plan
/// picks the search also ranks near the top come right after it,
/// so a whole job ("3D racing game") still shows the parts it needs, then the
/// rest of the meaning search. A single name, such as "Blender", stays a
/// name search.
pub fn route_order(tools: &[Tool], query: &str) -> Vec<usize> {
    let ranked = fused_ranked(tools, query);
    let mut order: Vec<usize> = ranked.iter().map(|row| row.index).collect();
    let needle = query.trim();
    if tools
        .iter()
        .any(|tool| tool.name.eq_ignore_ascii_case(needle))
    {
        return order;
    }
    let mut plan_picks: Vec<usize> = Vec::new();
    let plan = plan_parts(tools, query, None);
    // A job with several parts keeps the planner's order.
    let one_need = plan.roles.len() < 2;
    if !plan.roles.is_empty() {
        // A job with several parts ("3D racing game") shows each part. For a
        // single need, a plan pick moves up only when the search agrees it
        // fits: a word like "video" or "agent" can fire a role whose pick
        // does a different job.
        let whole_job = plan.roles.len() >= 2;
        let lead_gone = order.first().is_some_and(|index| {
            tools[*index]
                .note
                .as_deref()
                .unwrap_or("")
                .to_lowercase()
                .contains("deleted")
        });
        let lead_blocked = order
            .first()
            .is_some_and(|index| hint_rejects(&tools[*index], query));
        let mut front: Vec<(i32, usize)> = Vec::new();
        for role in &plan.roles {
            if let Some(index) = tools.iter().position(|tool| tool.name == role.pick) {
                if front.iter().any(|(_, seen)| *seen == index) {
                    continue;
                }
                // A deleted repo or a tool the planner rejected is not a
                // result, so the plan pick can lead even from further down.
                if !whole_job
                    && !lead_gone
                    && !hint_accepts(&tools[index], query)
                    && !order.iter().take(PLAN_AGREE).any(|seen| *seen == index)
                {
                    continue;
                }
                front.push((query_fit(&focus_blob(&tools[index]), query), index));
            }
        }
        front.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        // The search's first choice stays first unless a plan pick matches
        // the query's own words better. A security tool does not hold the
        // lead on a job that is not about security, the same rule the
        // planner uses.
        let security_job = goal_has(&normalize_goal(query), SECURITY_WORDS);
        let lead_fit = order
            .first()
            .map(|index| {
                if security_topic(&tools[*index]) && !security_job {
                    -1
                } else {
                    query_fit(&focus_blob(&tools[*index]), query)
                }
            })
            .unwrap_or(0);
        // A plan pick leads when it matches more of the query than the search
        // leader, or the same amount when it is the tool the hint asked for
        // and the leader is not. "put 3d on a website" stays three.js, which
        // matches "3d" and "website" better than the website plan's Figma.
        let plan_fit = front.first().map(|(fit, _)| *fit).unwrap_or(-1);
        let plan_index = front.first().map(|(_, index)| *index);
        let lead_accepts = order
            .first()
            .is_some_and(|index| hint_accepts(&tools[*index], query));
        let plan_accepts = plan_index.is_some_and(|index| hint_accepts(&tools[index], query));
        let plan_converts = plan_index.is_some_and(|index| {
            let focus = focus_blob(&tools[index]);
            contains_phrase(&focus, "video conversion") || contains_phrase(&focus, "transcoding")
        });
        let query_converts = goal_has(&normalize_goal(query), &["convert", "mp4", "mov"]);
        // A rejected search leader only steps aside when the plan pick matches
        // the query at least as well. Otherwise a video hint's "face swap"
        // rejection would replace FaceFusion with Blender.
        // A leader the hint accepts still steps aside for an accepted plan
        // pick when the hint rejects the leader for something the job never
        // asked for and the pick is not rejected itself.
        let plan_clean = plan_accepts
            && plan_index.is_some_and(|index| !hint_rejects_unasked(&tools[index], query));
        let lead_unasked = order
            .first()
            .is_some_and(|index| hint_rejects_unasked(&tools[*index], query));
        // A retired or dormant leader steps aside for a maintained plan pick
        // that does the same job, the way the planner sets it aside.
        let lead_retired = order.first().is_some_and(|index| set_aside(&tools[*index]))
            && plan_accepts
            && plan_index.is_some_and(|index| !set_aside(&tools[index]));
        let lead_rejected = lead_gone
            || lead_retired
            || (lead_blocked && !lead_accepts && (plan_fit >= lead_fit || plan_accepts))
            || (lead_unasked && plan_clean);
        let beats_lead = lead_rejected
            || plan_fit > lead_fit
            || (plan_fit == lead_fit && plan_accepts && !lead_accepts)
            || (plan_converts && query_converts);
        plan_picks = front.into_iter().map(|(_, index)| index).collect();
        let lead = if beats_lead {
            None
        } else {
            order.first().copied()
        };
        order.retain(|index| !plan_picks.contains(index) && Some(*index) != lead);
        let mut merged: Vec<usize> = lead.into_iter().collect();
        merged.extend(plan_picks.iter().filter(|index| Some(**index) != lead));
        merged.append(&mut order);
        order = merged;
    }
    if asks_for_database(query) {
        order.retain(|index| is_app_database(&tools[*index], query));
    } else if asks_for_local_model(query) {
        order.retain(|index| runs_local_model(&tools[*index]));
    } else {
        // A tool whose phrase says the same thing stays, whatever words it uses.
        plan_picks.extend(ranked.iter().filter(|row| row.states_need()).map(|row| row.index));
        order = keep_relevant(tools, query, order, &plan_picks);
    }
    if one_need {
        strongest_first(tools, &mut order, &ranked);
    }
    order
}

pub(super) fn stores_app_data(goal: &str) -> bool {
    goal_has(
        goal,
        &["app data", "to my app", "my app", "application data"],
    ) || (goal.contains("store") && goal.contains("data") && goal.contains("database"))
}

pub fn asks_for_local_model(query: &str) -> bool {
    let goal = normalize_goal(query);
    goal_has(
        &goal,
        &["local llm", "local model", "local ai", "run a local"],
    )
}

/// A tool that downloads or serves a language model on the user's machine.
/// A coding agent or a search app that can call Ollama is not that tool.
pub(super) fn runs_local_model(tool: &Tool) -> bool {
    let name = tool.name.to_lowercase();
    if name == "open interpreter" {
        return true;
    }
    let focus = focus_blob(tool);
    if [
        "pair programming",
        "answering engine",
        "meeting note",
        "voice cloning",
        "3d architecture",
        "diffusion model",
        "coding-agent",
        "coding agent",
        "mining card",
        "gpu unlock",
    ]
    .iter()
    .any(|phrase| contains_phrase(&focus, phrase))
    {
        return false;
    }
    [
        "run llm locally",
        "llm inference",
        "inference engine",
        "model runner",
        "llama.cpp",
        "running open models",
        "running llms",
        "local model webui",
        "ollama frontend",
        "local ai studio",
        "local llm desktop",
        "lm studio",
    ]
    .iter()
    .any(|phrase| contains_phrase(&focus, phrase))
}

pub fn asks_for_database(query: &str) -> bool {
    let goal = normalize_goal(query);
    goal_has(&goal, &["database", "postgres", "sqlite", "mysql"])
}

/// A tool you add to an app as its database. A list that mentions the word,
/// or a scanner that attacks one, is not a database.
pub(super) fn is_app_database(tool: &Tool, query: &str) -> bool {
    let focus = focus_blob(tool);
    let reject = [
        "sql injection",
        "database takeover",
        "curated lists",
        "learn by building",
        "interview prep",
        "code review",
    ];
    if reject.iter().any(|phrase| contains_phrase(&focus, phrase)) {
        return false;
    }
    let goal = normalize_goal(query);
    if goal_has(&goal, &["postgres"]) {
        return contains_phrase(&focus, "postgres");
    }
    if goal_has(&goal, &["sqlite"]) {
        return contains_phrase(&focus, "sqlite") && contains_phrase(&focus, "database");
    }
    if goal_has(&goal, &["mysql"]) {
        return contains_phrase(&focus, "mysql");
    }
    [
        "postgres",
        "backend as a service",
        "vector database",
        "embedding database",
        "relational database",
        "context database",
    ]
    .iter()
    .any(|phrase| contains_phrase(&focus, phrase))
        && !(stores_app_data(&goal)
            && contains_phrase(&focus, "context database")
            && !contains_phrase(&focus, "postgres")
            && !contains_phrase(&focus, "backend as a service"))
}

/// Plan picks stay. Everything else has to share a real query word.
/// When nothing on the list shares a word, the meaning order is kept.
pub(super) fn keep_relevant(
    tools: &[Tool],
    query: &str,
    order: Vec<usize>,
    plan_picks: &[usize],
) -> Vec<usize> {
    let any_mention = tools.iter().any(|tool| mentions_query(tool, query));
    if !any_mention {
        return order;
    }
    // Keep the order route_order already set; only drop what does not fit.
    let mut kept = Vec::new();
    for index in &order {
        if kept.contains(index) {
            continue;
        }
        if plan_picks.contains(index) || mentions_query(&tools[*index], query) {
            kept.push(*index);
        }
    }
    if kept.is_empty() {
        order
    } else {
        kept
    }
}

pub(super) fn query_fit(focus: &str, query: &str) -> i32 {
    distinctive_words(&normalize_goal(query))
        .into_iter()
        .filter(|word| word_in_focus(focus, word) || crate::meaning::shares_root(focus, word))
        .map(|word| {
            let mut score = if word.len() >= 6 { 3 } else { 1 };
            if !matches!(
                word.as_str(),
                "website" | "app" | "application" | "video" | "tool" | "tools"
            ) {
                score += 6;
            }
            score
        })
        .sum()
}

/// A pick stays when it shares every real query word. A plan role stays when
/// it shares at least one, so "turn a photo into a 3D model" still finds the
/// image-to-3D tool even though the verb "turn" is not in its text. A plan
/// role that shares none of the words is dropped, and so is every other tool.
/// When nothing qualifies, the list is empty.
/// `relevant_order` for a cost filter. Relevance is judged against the whole
/// shelf first, then the filter drops what does not match. Ranking only the
/// filtered tools would make the closest leftover look like a fit.
pub fn relevant_order_for_cost(tools: &[Tool], query: &str, cost: &str) -> Vec<usize> {
    let order = relevant_order(tools, query);
    if !crate::cost_filter_active(cost) {
        return order;
    }
    order
        .into_iter()
        .filter(|index| crate::cost_match(&tools[*index], cost))
        .collect()
}

/// Most tools `near_misses` lists.
const NEAR: usize = 10;

/// The next tools in the ranking after the picks. When search is unsure, the
/// right tool is often one of these, so an agent can read their summaries.
pub fn near_misses(tools: &[Tool], ranked: &[Ranked], picked: &[usize], cost: &str) -> Vec<usize> {
    ranked
        .iter()
        .map(|row| row.index)
        .filter(|index| !picked.contains(index))
        .filter(|index| usable(&tools[*index]) && crate::cost_match(&tools[*index], cost))
        .take(NEAR)
        .collect()
}

pub fn relevant_order(tools: &[Tool], query: &str) -> Vec<usize> {
    // A pick is something to use. A deleted repo stays findable by search
    // and by name, with its note, but it is never a pick or an alternative.
    let order: Vec<usize> = route_order(tools, query)
        .into_iter()
        .filter(|index| usable(&tools[*index]))
        .collect();
    let ranked = fused_ranked(tools, query);
    let nearest = ranked.iter().filter_map(|row| row.need).fold(0.0, f32::max);
    let stated: Vec<usize> = ranked
        .iter()
        .filter(|row| row.states_need() && row.need >= Some(nearest - NEED_GAP))
        .map(|row| row.index)
        .collect();
    let top: Vec<usize> = ranked
        .iter()
        .take(AGREE)
        .map(|row| row.index)
        .collect();
    let plan = plan_parts(tools, query, None);
    let mut role_names: Vec<String> = Vec::new();
    for role in &plan.roles {
        if !role_names.iter().any(|name| name == &role.pick) {
            role_names.push(role.pick.clone());
        }
        if let Some(backup) = &role.backup {
            if !role_names.iter().any(|name| name == backup) {
                role_names.push(backup.clone());
            }
        }
    }
    let matched: Vec<usize> = order
        .into_iter()
        .filter(|index| {
            let tool = &tools[*index];
            if fits_query(tool, query) {
                return true;
            }
            // Plain wording rarely repeats every word of a tool's text. A
            // tool the meaning search ranks near the top stays when it shares
            // at least one real word with the query.
            if top.contains(index) && shares_any_term(tool, query) && !does_other_job(tool, query) {
                return true;
            }
            // Or one of its phrases says what the query says in other words.
            if stated.contains(index) && !does_other_job(tool, query) {
                return true;
            }
            role_names.iter().any(|name| name == &tool.name) && shares_any_term(tool, query)
        })
        .collect();
    if !matched.is_empty() || plan.roles.is_empty() {
        return matched;
    }
    // The job matcher already chose a tool. Keep that pick when the wording
    // does not share a word with the tool's own text.
    let mut picks = Vec::new();
    for role in &plan.roles {
        if let Some(index) = tools.iter().position(|tool| tool.name == role.pick) {
            if !picks.contains(&index) {
                picks.push(index);
            }
        }
    }
    picks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(index: usize, score: f32, fit: f32, need: f32) -> Ranked {
        Ranked { index, score, keyword: 0, fit: Some(fit), named: 0.0, need: Some(need) }
    }

    #[test]
    fn the_strongest_of_the_first_few_leads() {
        // 1 sits lower in the search but its own phrase says the need.
        let ranked = [row(0, 0.060, 0.35, 0.30), row(1, 0.055, 0.45, 0.80), row(2, 0.050, 0.40, 0.35)];
        let tools = vec![Tool::default(); 3];
        let mut order = vec![0, 1, 2];
        strongest_first(&tools, &mut order, &ranked);
        assert_eq!(order, [1, 0, 2]);
    }

    #[test]
    fn a_tool_that_does_not_fit_or_sits_far_down_never_takes_the_lead() {
        // 1 is under the fit line: nothing about it is sure.
        let ranked = [row(0, 0.010, 0.33, 0.10), row(1, 0.090, 0.28, 0.49)];
        let tools = vec![Tool::default(); 7];
        let mut order = vec![0, 1];
        strongest_first(&tools, &mut order, &ranked);
        assert_eq!(order, [0, 1]);
        // 6 is the strongest, but sits past the first few.
        let mut far: Vec<Ranked> = (0..6).map(|index| row(index, 0.05, 0.40, 0.40)).collect();
        far.push(row(6, 0.05, 0.60, 0.90));
        let mut order: Vec<usize> = (0..7).collect();
        strongest_first(&tools, &mut order, &far);
        assert_eq!(order[0], 0);
    }

    #[test]
    fn a_deleted_or_retired_tool_never_takes_the_lead() {
        let ranked = [row(0, 0.05, 0.40, 0.40), row(1, 0.06, 0.60, 0.90)];
        for note in ["The repo was deleted.", "The repo description marks it defunct."] {
            let gone = Tool { note: Some(note.into()), ..Tool::default() };
            let mut order = vec![0, 1];
            strongest_first(&[Tool::default(), gone], &mut order, &ranked);
            assert_eq!(order, [0, 1], "{note}");
        }
    }
}
