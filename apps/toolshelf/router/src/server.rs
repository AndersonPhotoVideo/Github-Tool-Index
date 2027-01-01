use crate::catalog::load_index;
use crate::install::{docs_url, install_guide as build_install_guide};
use crate::skill::read_skill as load_skill_text;
use rmcp::{
    handler::server::{
        wrapper::Parameters,
    },
    model::*,
    prompt, prompt_handler, prompt_router, schemars,
    service::RequestContext,
    tool, tool_handler, tool_router, ErrorData as McpError, RoleServer, ServerHandler,
};
use serde::Deserialize;
use serde_json::{json, Value};
use shelf_core::{
    asks_for_database, cost_filter_active, cost_match, fits_query, fused_ranked, mentions_query,
    near_misses, plan_stack, recommend::why_line, recommend_skills, relevant_order_for_cost, route_order, usable,
    Ranked, Tool,
};
use std::sync::Arc;

const INSTRUCTIONS: &str = "Tool Shelf is a checked index of tools, skills, models, and MCP servers. \
Call plan_stack FIRST whenever a person starts a new build or a job (a website, a desktop app, a game, a red team, a scraper, a video, a trading bot, anything). \
Call route_tool before you write a helper script, pick a library, or build a tool from scratch: a tool on the shelf may already do it. \
Call route_tool when they need one tool for one query. Describe the need in plain words, such as 'remove the background from a photo'. \
Call read_skill to load a skill's SKILL.md before following it. \
Call recommend_skills with the person's goal, and the project folder when you know it, to get skills that fit, including their own skills (yours: true). It only reads and never copies anything: show the list, wait for a yes, then add the approved skills with your own file tools. \
Call install_guide to learn how to install and run a picked tool. It does not install anything. Ask the person before you download or install a tool. \
Do not invent tools that are not in the results. \
A security plan is only for apps and targets the person owns or is allowed to test.";

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RouteArgs {
    /// What the person wants to do, in plain words.
    pub query: String,
    /// How many picks to return. Defaults to 5.
    #[serde(default)]
    pub top_k: Option<u32>,
    /// Extra limits, such as "local only" or "Windows".
    #[serde(default)]
    pub constraints: Option<String>,
    /// Optional cost: free, freemium, paid, or unknown. Omit it to search the whole shelf.
    #[serde(default)]
    pub cost: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SearchArgs {
    pub query: String,
    /// Optional topic id, such as 3d, money, safety, or models.
    #[serde(default)]
    pub topic: Option<String>,
    #[serde(default)]
    pub top_k: Option<u32>,
    /// Optional cost: free, freemium, paid, or unknown. Omit it to search the whole shelf.
    #[serde(default)]
    pub cost: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NameArgs {
    pub name: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct PlanArgs {
    /// The whole job, such as "build a website" or "red team my web app".
    pub goal: String,
    #[serde(default)]
    pub constraints: Option<String>,
    /// Optional cost: free, freemium, paid, or unknown. Omit it to plan from the whole shelf.
    #[serde(default)]
    pub cost: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct RecommendArgs {
    /// What the project or job is, in plain words.
    pub goal: String,
    /// The project's folder on this computer. When it is given, each pick says
    /// in_project: no, current, out_of_date or changed_in_project. Nothing is
    /// written there.
    #[serde(default)]
    pub project_path: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct CallArgs {
    pub name: String,
    /// What to ask that tool to do. Refused when the proxy is off, which is the default.
    pub request: String,
}

#[derive(Clone)]
pub struct Shelf {
    tools: Arc<Vec<Tool>>,
}

/// A tool by its name. A skill in the person's own folder is also found by
/// the name of its folder, which can differ from the name in its SKILL.md.
fn find<'a>(tools: &'a [Tool], name: &str) -> Option<&'a Tool> {
    let needle = name.trim().to_lowercase();
    tools
        .iter()
        .find(|tool| tool.name.to_lowercase() == needle)
        .or_else(|| {
            tools.iter().find(|tool| {
                tool.mine
                    && std::path::Path::new(&tool.local_path)
                        .file_name()
                        .is_some_and(|folder| folder.to_string_lossy().to_lowercase() == needle)
            })
        })
}

/// An entry in the person's own skills folder says so, and where it is on
/// this computer. Any other entry is left as it was.
fn mark_yours(value: &mut Value, tool: &Tool) {
    if tool.mine {
        value["yours"] = json!(true);
        value["local_path"] = json!(tool.local_path);
    }
}

/// The skill `read_skill` should load for a name. A skill with that exact name
/// wins. Then comes one of the person's own skills, by its name or by its
/// folder name, so a folder called `comfyui` loads their skill even when the
/// shelf also has an app called ComfyUI. Any other entry is last, which keeps
/// the old answer for a tool that is not a skill.
fn find_skill<'a>(tools: &'a [Tool], name: &str) -> Option<&'a Tool> {
    let needle = name.trim().to_lowercase();
    let folder_is = |tool: &Tool| {
        std::path::Path::new(&tool.local_path)
            .file_name()
            .is_some_and(|folder| folder.to_string_lossy().to_lowercase() == needle)
    };
    tools
        .iter()
        .find(|tool| tool.kind == "skill" && tool.name.to_lowercase() == needle)
        .or_else(|| {
            tools
                .iter()
                .find(|tool| tool.mine && tool.kind == "skill" && folder_is(tool))
        })
        .or_else(|| find(tools, name))
}

fn how_to_use(tool: &Tool) -> String {
    let mut parts = vec![tool.how_used.clone()];
    if !tool.link.is_empty() {
        parts.push(format!("Page: {}", tool.link));
    } else if tool.repo.contains('/') {
        parts.push(format!("Repo: https://github.com/{}", tool.repo));
    }
    if tool.kind == "mcp" {
        parts.push("MCP server. Connect it with the steps in the how-to line.".into());
    }
    if tool.on_pc {
        parts.push("On this PC. The index does not store a folder path.".into());
    }
    if tool.unchecked {
        parts.push(shelf_core::plan::UNCHECKED_NOTE.into());
    }
    parts.retain(|part| !part.trim().is_empty());
    parts.join(" ")
}

fn pick_json(tools: &[Tool], index: usize, confidence: f32, alts: &[usize]) -> Value {
    let tool = &tools[index];
    let mut value = json!({
        "name": tool.name,
        "why": why_line(tool),
        "confidence": (confidence * 100.0).round() / 100.0,
        "how_to_use": how_to_use(tool),
        "kind": tool.kind,
        "category": tool.category,
        "topics": tool.topics,
        "on_pc": tool.on_pc,
        "checked": !tool.unchecked,
        "local_path": Value::Null,
        "repo": tool.repo,
        "link": tool.link,
        "cost": tool.cost,
        "cost_note": tool.cost_note,
        "mcp": tool.kind == "mcp",
        "alternatives": alts.iter().filter_map(|i| tools.get(*i).map(|tool| tool.name.clone())).collect::<Vec<_>>(),
    });
    mark_yours(&mut value, tool);
    value
}

fn scoped<'a>(tools: &'a [Tool], cost: Option<&str>) -> std::borrow::Cow<'a, [Tool]> {
    let filter = cost.unwrap_or("").trim();
    if !cost_filter_active(filter) {
        return std::borrow::Cow::Borrowed(tools);
    }
    std::borrow::Cow::Owned(
        tools
            .iter()
            .filter(|tool| cost_match(tool, filter))
            .cloned()
            .collect(),
    )
}

fn unknown_cost(tools: &[Tool], query: &str, cost: Option<&str>) -> Vec<Value> {
    let filter = cost.unwrap_or("").trim();
    if !cost_filter_active(filter) || filter.eq_ignore_ascii_case("unknown") {
        return Vec::new();
    }
    // This list offers possible matches, so a deleted repo is left out.
    tools
        .iter()
        .filter(|tool| usable(tool))
        .filter(|tool| tool.cost.eq_ignore_ascii_case("unknown") && mentions_query(tool, query))
        .take(8)
        .map(|tool| {
            json!({
                "name": tool.name,
                "summary": tool.summary,
                "cost": tool.cost,
                "cost_note": tool.cost_note,
            })
        })
        .collect()
}

fn cost_pair(tools: &[Tool], name: &str) -> (String, String) {
    match find(tools, name) {
        Some(tool) => (tool.cost.clone(), tool.cost_note.clone()),
        None => (String::new(), String::new()),
    }
}

/// Most skills `recommend_skills` returns.
const MAX_RECOMMENDED: usize = 8;

/// What an agent does with the list, in order.
const HOW_TO_ADD: &[&str] = &[
    "Show the person this list: each skill's name and why, and say which ones are theirs (yours: true).",
    "Wait for a clear yes on each skill. Copy nothing before that.",
    "For each approved skill, copy the whole skill folder into the project's skills folder with your own file tools: .claude/skills for Claude Code, .agents/skills for Codex, .cursor/skills for Cursor. Copy from local_path when the skill is yours. Otherwise call read_skill: it returns the SKILL.md text, plus repo, branch, skill_dir and files (that skill's own files in the repo). Each path in files starts with skill_dir. Save SKILL.md, then fetch each other listed file from that repo and branch and save it under its path with the skill_dir part taken off the front (skills/x/scripts/a.py becomes scripts/a.py). Keep the folder name.",
    "If in_project says the project already has that skill (current, out_of_date or changed_in_project), ask before replacing it, and keep the old copy: move it to .claude/.toolshelf-old/skills/ (.agents/.toolshelf-old/skills/ for Codex, .cursor/.toolshelf-old/skills/ for Cursor), beside the skills folder and never inside it.",
    "Tell the person what was copied and where.",
];

fn text_result(value: Value) -> Result<CallToolResult, McpError> {
    Ok(CallToolResult::success(vec![ContentBlock::text(
        serde_json::to_string_pretty(&value).unwrap_or_else(|_| "{}".into()),
    )]))
}

#[tool_router]
impl Shelf {
    pub fn new() -> Self {
        Self::with_tools(load_index())
    }

    /// A shelf that answers from a list already loaded, so several sessions
    /// can share one list.
    pub fn with_tools(tools: Arc<Vec<Tool>>) -> Self {
        Self {
            tools,
        }
    }

    #[tool(
        description = "Start here for any new build or job: a website, a desktop app, a red team, a scraper, a video, a trading bot, a skill, or anything else. Breaks the goal into roles and returns a stack made only from tools already on the shelf. Call this before route_tool when the person is starting work, not asking for one tool. Optional cost filters the shelf first. cost free means usable at no cost, including a free plan or free self-hosting. cost free_only is the strict free tag. A filtered role is a tool that still does that job, or a gap. Tools whose cost is unknown and that fit the goal are listed separately and are not dropped silently."
    )]
    fn plan_stack(
        &self,
        Parameters(args): Parameters<PlanArgs>,
    ) -> Result<CallToolResult, McpError> {
        let tools = scoped(&self.tools, args.cost.as_deref());
        let plan = plan_stack(&tools, &args.goal, args.constraints.as_deref());
        let roles: Vec<Value> = plan
            .roles
            .iter()
            .map(|role| {
                let (cost, cost_note) = cost_pair(&tools, &role.pick);
                let (backup_cost, backup_cost_note) = role
                    .backup
                    .as_deref()
                    .map(|name| cost_pair(&tools, name))
                    .unwrap_or_default();
                let mut entry = json!({
                    "role": role.role,
                    "pick": role.pick,
                    "why": role.why,
                    "how_to_use": role.how_to_use,
                    "on_pc": role.on_pc,
                    "local_path": Value::Null,
                    "backup": role.backup,
                    "confidence": (role.confidence * 100.0).round() / 100.0,
                    "gap": role.gap,
                    "cost": cost,
                    "cost_note": cost_note,
                    "backup_cost": backup_cost,
                    "backup_cost_note": backup_cost_note,
                });
                if let Some(tool) = find(&tools, &role.pick) {
                    mark_yours(&mut entry, tool);
                }
                entry
            })
            .collect();
        text_result(json!({
            "goal": plan.goal,
            "scope_note": plan.scope_note,
            "build_order": plan.build_order,
            "roles": roles,
            "gaps": plan.gaps,
            "suggested_additions": plan.suggested_additions,
            "unknown_cost": unknown_cost(&self.tools, &args.goal, args.cost.as_deref()),
        }))
    }

    #[tool(
        description = "Pick the best single tool on the shelf for one query. Uses the same meaning search as the Tool Shelf app. Returns ranked picks with why, confidence (0 to 1: how well the pick fits the query on its own, not just that it came first; a tool under 0.2 does not do the job and is left out. When nothing fits, picks is empty, the note says so, and closest names the nearest tool: report a gap, do not recommend it. When search is unsure, also_consider lists the next tools with their summaries: read them before you settle on a pick or report a gap), how to use it, whether it is on this PC, and alternatives. If the pick is an MCP server, the result includes how to connect it. Call plan_stack instead when the person is starting a whole project or job. Optional cost filters the shelf first. cost free means usable at no cost, including freemium. cost free_only is the strict free tag. A filtered query with no relevant match returns no picks. Unknown-cost matches are listed separately."
    )]
    fn route_tool(
        &self,
        Parameters(args): Parameters<RouteArgs>,
    ) -> Result<CallToolResult, McpError> {
        // Rank on the whole shelf, then apply the cost filter, so a filter
        // can only remove tools and never makes a leftover look like a fit.
        let tools: &[Tool] = &self.tools;
        let mut query = args.query.clone();
        if let Some(extra) = args
            .constraints
            .as_deref()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            query.push(' ');
            query.push_str(extra);
        }
        let filter = args.cost.as_deref().unwrap_or("").trim();
        let ranked = fused_ranked(tools, &query);
        // Summaries to read when search is unsure. Candidates, not picks.
        let also_consider = |picked: &[usize]| -> Vec<Value> {
            near_misses(tools, &ranked, picked, filter)
                .into_iter()
                .map(|index| {
                    let mut entry = json!({
                        "name": tools[index].name,
                        "summary": tools[index].summary,
                    });
                    mark_yours(&mut entry, &tools[index]);
                    entry
                })
                .collect()
        };
        let order = relevant_order_for_cost(tools, &query, filter);
        let unknown = unknown_cost(&self.tools, &query, args.cost.as_deref());
        if order.is_empty() {
            let note = if asks_for_database(&query) {
                "No database on this shelf matches that cost. A link list or a security scanner is not a database."
            } else if cost_filter_active(filter) {
                "No tool with that cost matches this query."
            } else {
                "No tool on the shelf matches this query."
            };
            return text_result(json!({
                "query": args.query,
                "picks": [],
                "note": note,
                "also_consider": also_consider(&[]),
                "unknown_cost": unknown,
            }));
        }
        let top_k = args.top_k.unwrap_or(5).clamp(1, 12) as usize;
        let best = ranked.first().map(|row| row.score).unwrap_or(1.0);
        // How well a tool fits the query on its own terms, and whether that is
        // measured. Without the meaning model, fall back to its score against
        // the best one, which says nothing about fit.
        let fit = |index: usize| -> (f32, bool) {
            let row = ranked.iter().find(|row| row.index == index);
            match row.and_then(|row| row.confidence()) {
                Some(confidence) => (confidence, true),
                None => {
                    let score = row.map(|row| row.score).unwrap_or(0.0);
                    let relative = if best <= 0.0 { 0.0 } else { (score / best).clamp(0.0, 1.0) };
                    (relative, false)
                }
            }
        };
        // A tool under the fit line does not do the job, so it is not a pick.
        let fitting: Vec<usize> = order
            .iter()
            .copied()
            .filter(|index| {
                let (confidence, measured) = fit(*index);
                !measured || confidence >= Ranked::FIT_LINE
            })
            .collect();
        if fitting.is_empty() {
            let closest = order[0];
            return text_result(json!({
                "query": args.query,
                "picks": [],
                "note": "Nothing on the shelf clearly fits this job. Read the summaries in also_consider. If one plainly does the job, offer that one. Otherwise report a gap; do not recommend the closest tool for it.",
                "also_consider": also_consider(&[closest]),
                "closest": pick_json(tools, closest, fit(closest).0, &[]),
                "unknown_cost": unknown,
            }));
        }
        let picks: Vec<Value> = fitting
            .iter()
            .take(top_k)
            .enumerate()
            .map(|(place, index)| {
                let alts: Vec<usize> = fitting.iter().skip(place + 1).take(2).copied().collect();
                pick_json(tools, *index, fit(*index).0, &alts)
            })
            .collect();
        let mut payload = json!({
            "query": args.query,
            "picks": picks,
            "unknown_cost": unknown,
        });
        // Shared words alone never lift a pick past this line, so a top pick
        // at or under it may be the wrong tool.
        let (confidence, measured) = fit(fitting[0]);
        if measured && confidence <= Ranked::NAMED_CAP {
            let shown = &fitting[..fitting.len().min(top_k)];
            payload["note"] = json!("Search is not sure of these picks. Read the summaries in also_consider too, and choose the tool that plainly does the job. If none does, report a gap.");
            payload["also_consider"] = json!(also_consider(shown));
        }
        text_result(payload)
    }

    #[tool(
        description = "Search the shelf by words and meaning. Optional topic id filters the list, for example 3d, money, safety, testing, or models. Optional cost: free means usable at no cost, including a free plan or free self-hosting. free_only is the strict free tag. freemium, paid, and unknown match that tag. A filtered query with no relevant match returns no tools. Unknown-cost matches are listed separately."
    )]
    fn search_tools(
        &self,
        Parameters(args): Parameters<SearchArgs>,
    ) -> Result<CallToolResult, McpError> {
        let tools = scoped(&self.tools, args.cost.as_deref());
        let order = route_order(&tools, &args.query);
        let top_k = args.top_k.unwrap_or(8).clamp(1, 20) as usize;
        let topic = args.topic.unwrap_or_default();
        let filter = args.cost.as_deref().unwrap_or("").trim();
        let names: Vec<Value> = order
            .iter()
            .filter(|index| {
                topic.is_empty() || tools[**index].topics.iter().any(|item| item == &topic)
            })
            .filter(|index| !cost_filter_active(filter) || fits_query(&tools[**index], &args.query))
            .take(top_k)
            .map(|index| {
                let mut entry = json!({
                    "name": tools[*index].name,
                    "summary": tools[*index].summary,
                    "kind": tools[*index].kind,
                    "category": tools[*index].category,
                    "cost": tools[*index].cost,
                    "cost_note": tools[*index].cost_note,
                    "note": tools[*index].note,
                });
                mark_yours(&mut entry, &tools[*index]);
                entry
            })
            .collect();
        let empty = names.is_empty();
        let mut payload = json!({
            "query": args.query,
            "tools": names,
            "unknown_cost": unknown_cost(&self.tools, &args.query, args.cost.as_deref()),
        });
        if empty && asks_for_database(&args.query) {
            payload["note"] = json!("No database on this shelf matches that cost. A link list or a security scanner is not a database.");
        } else if empty && cost_filter_active(filter) {
            payload["note"] = json!("No tool with that cost matches this query.");
        }
        text_result(payload)
    }

    #[tool(description = "Read one shelf entry by its exact name.")]
    fn get_tool(&self, Parameters(args): Parameters<NameArgs>) -> Result<CallToolResult, McpError> {
        let Some(tool) = find(&self.tools, &args.name) else {
            return text_result(
                json!({ "error": "That name is not on the shelf.", "name": args.name }),
            );
        };
        let mut value = json!({
            "name": tool.name,
            "summary": tool.summary,
            "note": tool.note,
            "description": tool.description,
            "how_to_use": how_to_use(tool),
            "kind": tool.kind,
            "category": tool.category,
            "topics": tool.topics,
            "on_pc": tool.on_pc,
            "checked": !tool.unchecked,
            "local_path": Value::Null,
            "repo": tool.repo,
            "link": tool.link,
            "cost": tool.cost,
            "cost_note": tool.cost_note,
            "cost_source": tool.cost_source,
            "use_cases": tool.use_cases,
            "pairs_with": tool.pairs_with,
            "outcomes": tool.outcomes,
            "use_when": tool.use_when,
            "mcp": tool.kind == "mcp",
            "docs_url": docs_url(tool),
            "next": if tool.kind == "skill" {
                "Call read_skill for this name to load SKILL.md."
            } else {
                "Call install_guide for this name for install steps and the docs link. It does not install or run the tool."
            },
        });
        mark_yours(&mut value, tool);
        text_result(value)
    }

    #[tool(
        description = "Load a skill's real instructions. Returns the SKILL.md text and the file list. A skill in the person's own skills folder (yours: true) is read from that folder, and its name or its folder name both work. When an app or tool on the shelf has the same name as one of their skills, the skill is listed as \"<name> (your skill)\", and read_skill with the bare name loads the skill. Otherwise it comes from the skill's repo, or from TOOLSHELF_SKILLS_DIR when that folder is set. Cached. If the machine is offline and nothing is cached, returns a clear message and the repo link instead of failing the session."
    )]
    fn read_skill(
        &self,
        Parameters(args): Parameters<NameArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Some(tool) = find_skill(&self.tools, &args.name) else {
            return text_result(
                json!({ "ok": false, "error": "That name is not on the shelf.", "name": args.name }),
            );
        };
        text_result(load_skill_text(tool))
    }

    #[tool(
        description = "Recommend skills for a goal or a project. Ranks skills on the shelf and the person's own skills (yours: true, with local_path) by meaning, the same search route_tool uses, and returns up to 8 with why and confidence. A skill that does not fit is left out; when nothing fits, picks is empty: report a gap. Read only: it never copies, writes or installs. how_to_add says how to add the approved skills to the project: show the list, wait for a yes, then copy each skill folder with your own file tools."
    )]
    fn recommend_skills(
        &self,
        Parameters(args): Parameters<RecommendArgs>,
    ) -> Result<CallToolResult, McpError> {
        let tools: &[Tool] = &self.tools;
        let picks = recommend_skills(tools, &args.goal, MAX_RECOMMENDED);
        let project = args
            .project_path
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(std::path::Path::new);
        let rows: Vec<Value> = picks
            .iter()
            .map(|pick| {
                let tool = &tools[pick.index];
                let mut row = json!({
                    "name": tool.name,
                    "why": why_line(tool),
                    "yours": tool.mine,
                    "local_path": if tool.mine { json!(tool.local_path) } else { Value::Null },
                    "confidence": (pick.confidence * 100.0).round() / 100.0,
                    "repo": tool.repo,
                });
                if let Some(project) = project {
                    row["in_project"] = json!(shelf_core::project::in_project(project, tool));
                }
                row
            })
            .collect();
        let mut value = json!({
            "goal": args.goal,
            "picks": rows,
            "how_to_add": HOW_TO_ADD,
            "picks_file": {
                "path": shelf_core::picks::PICKS_PATH,
                "note": "Optional. Once the person has seen the list, you may save your picks here, inside the project, so they can review them in the Tool Shelf app. Write it yourself; this tool writes nothing.",
                "shape": { "goal": "what the project is", "picks": [{ "name": "skill name", "why": "one line" }] },
            },
        });
        if project.is_some_and(|path| !path.is_dir()) {
            value["project_note"] = json!("That project folder was not found, so in_project says no for every pick. Check the path.");
        }
        if rows.is_empty() {
            value["note"] = json!("No skill on the shelf or in your own skills fits this goal. Report it as a gap; do not recommend a skill that does not fit.");
        }
        text_result(value)
    }

    #[tool(
        description = "How to install and run one shelf tool: docs link, the how-to line, install commands found in that line or the README, and requirements noted on the entry. Does not install, download, or launch anything. Use this instead of call_tool when you need to learn the tool."
    )]
    fn install_guide(
        &self,
        Parameters(args): Parameters<NameArgs>,
    ) -> Result<CallToolResult, McpError> {
        let Some(tool) = find(&self.tools, &args.name) else {
            return text_result(
                json!({ "ok": false, "error": "That name is not on the shelf.", "name": args.name }),
            );
        };
        text_result(build_install_guide(tool))
    }

    #[tool(description = "List the shelf categories and how many tools sit in each.")]
    fn list_categories(&self) -> Result<CallToolResult, McpError> {
        let mut counts: Vec<(String, usize)> = Vec::new();
        for tool in self.tools.iter() {
            let name = tool.category.clone().unwrap_or_else(|| "Other".into());
            if let Some(slot) = counts.iter_mut().find(|(label, _)| label == &name) {
                slot.1 += 1;
            } else {
                counts.push((name, 1));
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        text_result(
            json!({ "categories": counts.into_iter().map(|(name, count)| json!({"name": name, "count": count})).collect::<Vec<_>>() }),
        )
    }

    #[tool(
        description = "Optional passthrough for an MCP server that is already on the shelf. Off unless TOOLSHELF_ROUTER_PROXY=1. Writes and deletes stay off unless TOOLSHELF_ROUTER_PROXY_WRITE=1. When it runs, it returns connection details. It does not launch a child process."
    )]
    fn call_tool(
        &self,
        Parameters(args): Parameters<CallArgs>,
    ) -> Result<CallToolResult, McpError> {
        if std::env::var("TOOLSHELF_ROUTER_PROXY").ok().as_deref() != Some("1") {
            return text_result(json!({
                "ok": false,
                "error": "call_tool is off, and it does not install or run tools. Call install_guide for the install steps and docs link. Call read_skill when the entry is a skill. Set TOOLSHELF_ROUTER_PROXY=1 only for a read-only handoff of an MCP entry's connection details.",
            }));
        }
        let Some(tool) = find(&self.tools, &args.name) else {
            return text_result(json!({ "ok": false, "error": "That name is not on the shelf." }));
        };
        if tool.kind != "mcp" {
            return text_result(
                json!({ "ok": false, "error": "call_tool only hands off entries whose kind is mcp.", "how_to_use": how_to_use(tool) }),
            );
        }
        let risky = args.request.to_lowercase();
        let writes = [
            "delete",
            "drop",
            "wipe",
            "destroy",
            "overwrite",
            "rm ",
            "format ",
        ]
        .iter()
        .any(|word| risky.contains(word));
        if writes
            && std::env::var("TOOLSHELF_ROUTER_PROXY_WRITE")
                .ok()
                .as_deref()
                != Some("1")
        {
            return text_result(
                json!({ "ok": false, "error": "That request looks like a write or a delete. The proxy leaves those off." }),
            );
        }
        text_result(json!({
            "ok": true,
            "handed_off": false,
            "name": tool.name,
            "request": args.request,
            "how_to_use": how_to_use(tool),
            "note": "Connection details only. This router does not start the other server.",
        }))
    }
}

#[prompt_router]
impl Shelf {
    #[prompt(name = "pick-a-tool")]
    async fn pick_a_tool(
        &self,
        _ctx: RequestContext<RoleServer>,
    ) -> Result<Vec<PromptMessage>, McpError> {
        Ok(vec![PromptMessage::new_text(
            Role::User,
            "The person is about to start work. If it is a whole build or a job, call plan_stack with their goal first. If it is one need, call route_tool. Use only tools the shelf returns. For a security job, test only systems they own or are allowed to test.",
        )])
    }
}

#[tool_handler]
#[prompt_handler]
impl ServerHandler for Shelf {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_prompts()
                .enable_resources()
                .build(),
        )
        .with_instructions(INSTRUCTIONS)
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        Ok(ListResourcesResult::with_all_items(vec![Resource::new(
            "shelf://index",
            "Tool Shelf index",
        )]))
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        if request.uri != "shelf://index" {
            return Err(McpError::resource_not_found(
                "unknown resource",
                Some(json!({"uri": request.uri})),
            ));
        }
        let brief: Vec<Value> = self
            .tools
            .iter()
            .map(|tool| {
                json!({
                    "name": tool.name,
                    "summary": tool.summary,
                    "kind": tool.kind,
                    "category": tool.category,
                })
            })
            .collect();
        Ok(ReadResourceResult::new(vec![ResourceContents::text(
            serde_json::to_string(&brief).unwrap_or_else(|_| "[]".into()),
            "shelf://index",
        )])
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shelf_core::bundled_tools;

    #[test]
    fn cost_filter_drops_other_costs_and_an_empty_filter_keeps_the_shelf() {
        let tools = bundled_tools();
        let all = scoped(&tools, None);
        assert_eq!(all.len(), tools.len());
        let ignored = scoped(&tools, Some("nope"));
        assert_eq!(ignored.len(), tools.len());
        let free = scoped(&tools, Some("free"));
        assert!(free.len() < tools.len());
        assert!(free
            .iter()
            .all(|tool| tool.cost == "free" || tool.cost == "freemium"));
        assert!(free.iter().any(|tool| tool.cost == "freemium"));
        let strict = scoped(&tools, Some("free_only"));
        assert!(strict.iter().all(|tool| tool.cost == "free"));
        assert!(strict.len() < free.len());
        let paid = scoped(&tools, Some("paid"));
        assert!(paid.iter().all(|tool| tool.cost == "paid"));
        assert!(paid.iter().any(|tool| tool.name == "Keepa MCP"));
        assert!(!free.iter().any(|tool| tool.name == "Keepa MCP"));
        let ranked = fused_ranked(&free, "Keepa");
        assert!(ranked
            .iter()
            .all(|row| cost_match(&free[row.index], "free")));
    }

    fn payload(result: Result<CallToolResult, McpError>) -> Value {
        let value = serde_json::to_value(result.expect("tool answers")).unwrap();
        let text = value["content"][0]["text"].as_str().expect("text block");
        serde_json::from_str(text).unwrap()
    }

    fn top_confidence(shelf: &Shelf, query: &str) -> Option<f64> {
        let got = payload(shelf.route_tool(Parameters(RouteArgs {
            query: query.into(),
            top_k: Some(3),
            constraints: None,
            cost: None,
        })));
        got["picks"][0]["confidence"].as_f64()
    }

    #[test]
    fn confidence_says_how_well_the_pick_fits_not_only_that_it_came_first() {
        let shelf = Shelf::with_tools(Arc::new(bundled_tools()));
        let sure = top_confidence(&shelf, "remove the background from a product photo");
        assert!(sure.is_some_and(|c| c >= 0.8), "rembg fits: {sure:?}");
        // Bitwarden is worded unlike the query, so its meaning fit is low,
        // but it names both "passwords" and "secrets" itself.
        let named = top_confidence(&shelf, "manage passwords and secrets");
        assert!(named.is_some_and(|c| c >= 0.5), "Bitwarden fits: {named:?}");
        // Nothing on the shelf bakes bread or files taxes. A first place
        // that does not fit must not be reported as a sure thing.
        for query in ["bake a sourdough bread", "file my taxes in germany", "train my dog to sit"] {
            let weak = top_confidence(&shelf, query);
            assert!(weak.map_or(true, |c| c <= 0.2), "{query}: {weak:?}");
        }
    }

    fn route(shelf: &Shelf, query: &str) -> Value {
        payload(shelf.route_tool(Parameters(RouteArgs {
            query: query.into(),
            top_k: Some(5),
            constraints: None,
            cost: None,
        })))
    }

    /// When search is unsure, the right tool may sit just under the picks.
    /// The answer lists the next tools with their summaries, so an agent can
    /// read them before it settles or reports a gap. A sure answer stays short.
    #[test]
    fn an_unsure_answer_lists_the_next_tools_to_read() {
        let shelf = Shelf::with_tools(Arc::new(bundled_tools()));
        for query in ["bake a sourdough bread", "live order queue screen for staff, real-time updates"] {
            let got = route(&shelf, query);
            let more = got["also_consider"].as_array().unwrap_or_else(|| panic!("{query}: {got}"));
            assert!((5..=10).contains(&more.len()), "{query}: {got}");
            for row in more {
                assert!(row["name"].is_string() && !row["summary"].as_str().unwrap().is_empty(), "{row}");
                let name = &row["name"];
                assert!(!got["picks"].as_array().unwrap().iter().any(|pick| &pick["name"] == name), "{name}");
            }
        }
        let wrong = route(&shelf, "write a letter to my landlord");
        assert!(wrong["note"].as_str().unwrap_or("").contains("report a gap"), "{wrong}");
        let sure = route(&shelf, "remove the background from a product photo");
        assert!(sure["picks"][0]["confidence"].as_f64().unwrap() > 0.6, "{sure}");
        assert!(sure.get("also_consider").is_none(), "{sure}");
    }

    /// A cost filter holds for the longer list too, and a deleted repo never
    /// appears in it.
    #[test]
    fn the_longer_list_keeps_the_cost_filter_and_drops_deleted_repos() {
        let tools = bundled_tools();
        let shelf = Shelf::with_tools(Arc::new(tools.clone()));
        let got = payload(shelf.route_tool(Parameters(RouteArgs {
            query: "something for instagram people".into(),
            top_k: Some(1),
            constraints: None,
            cost: Some("free_only".into()),
        })));
        for row in got["also_consider"].as_array().into_iter().flatten() {
            let tool = tools.iter().find(|tool| row["name"] == tool.name.as_str()).unwrap();
            assert_eq!(tool.cost, "free", "{row}");
            assert!(usable(tool), "{row}");
        }
    }

    /// A first place that does not fit is not a pick. The answer says
    /// nothing fits and names the closest tool, so an agent reports a gap
    /// instead of recommending a portrait animator for an order queue.
    #[test]
    fn a_pick_under_the_fit_line_is_not_returned() {
        let shelf = Shelf::with_tools(Arc::new(bundled_tools()));
        for query in [
            "live order queue screen for staff, real-time updates",
            "bake a sourdough bread",
        ] {
            let got = route(&shelf, query);
            assert_eq!(got["picks"].as_array().map(Vec::len), Some(0), "{query}: {got}");
            assert!(got["closest"]["name"].is_string(), "{query}: {got}");
            assert!(got["note"].as_str().unwrap_or("").contains("fits"), "{query}: {got}");
        }
        for query in [
            "customer login and accounts",
            "host and deploy a website",
            "remove the background from a product photo",
        ] {
            let got = route(&shelf, query);
            for pick in got["picks"].as_array().unwrap() {
                let confidence = pick["confidence"].as_f64().unwrap();
                assert!(confidence >= 0.2, "{query}: {} at {confidence}", pick["name"]);
            }
        }
        let got = route(&shelf, "remove the background from a product photo");
        assert_eq!(got["picks"][0]["name"], "rembg", "{got}");
    }

    #[test]
    fn get_tool_shows_the_note_of_a_deleted_repo() {
        let shelf = Shelf::with_tools(Arc::new(bundled_tools()));
        let got = payload(shelf.get_tool(Parameters(NameArgs {
            name: "instagram-scraper".into(),
        })));
        assert!(got["note"].as_str().unwrap_or("").contains("deleted"), "{got}");
    }

    #[test]
    fn search_tools_shows_the_note_of_a_deleted_repo() {
        let shelf = Shelf::with_tools(Arc::new(bundled_tools()));
        // A search for its own name lists it first, whatever the ranking does.
        let got = payload(shelf.search_tools(Parameters(SearchArgs {
            query: "instagram-scraper".into(),
            topic: None,
            top_k: Some(3),
            cost: None,
        })));
        let entry = got["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "instagram-scraper")
            .cloned()
            .unwrap_or_else(|| panic!("search no longer lists instagram-scraper: {got}"));
        assert!(entry["note"].as_str().unwrap_or("").contains("deleted"), "{entry}");
    }

    #[test]
    fn the_unknown_cost_list_does_not_offer_a_deleted_repo() {
        let shelf = Shelf::with_tools(Arc::new(bundled_tools()));
        let query = "scrape instagram posts";
        let names = |list: &Value| -> Vec<String> {
            list.as_array()
                .unwrap()
                .iter()
                .map(|tool| tool["name"].as_str().unwrap_or("").to_string())
                .collect()
        };
        let route = payload(shelf.route_tool(Parameters(RouteArgs {
            query: query.into(),
            top_k: None,
            constraints: None,
            cost: Some("free".into()),
        })));
        // instagram-scraper is the only unknown-cost entry, so the list is
        // still returned, just without it.
        let route_unknown = names(&route["unknown_cost"]);
        assert!(!route_unknown.iter().any(|name| name == "instagram-scraper"), "{route_unknown:?}");
        let plan = payload(shelf.plan_stack(Parameters(PlanArgs {
            goal: query.into(),
            constraints: None,
            cost: Some("free".into()),
        })));
        let plan_unknown = names(&plan["unknown_cost"]);
        assert!(!plan_unknown.iter().any(|name| name == "instagram-scraper"), "{plan_unknown:?}");
    }

    fn own_shelf() -> Shelf {
        let mut tools = vec![serde_json::from_value::<Tool>(json!({
            "name": "Alpha", "repo": "example/alpha", "summary": "Alpha converts spreadsheets",
            "description": "Alpha converts spreadsheets", "kind": "tool", "topics": ["coding"],
            "category": "Coding", "keywords": ["spreadsheet"],
        }))
        .unwrap()];
        shelf_core::merge_my_skills(
            &mut tools,
            &[shelf_core::LocalSkill {
                name: "Zebra Lacquer Polish".into(),
                description: "Polish zebra lacquer on antique furniture with a soft cloth.".into(),
                folder: std::path::PathBuf::from("/mine/zebra-polish"),
            }],
        );
        Shelf::with_tools(Arc::new(tools))
    }

    #[test]
    fn recommend_skills_returns_own_skills_flagged_and_says_how_to_add_them() {
        let shelf = own_shelf();
        let got = payload(shelf.recommend_skills(Parameters(RecommendArgs {
            goal: "polish zebra lacquer on antique furniture".into(),
            project_path: None,
        })));
        let pick = &got["picks"][0];
        assert_eq!(pick["name"], "Zebra Lacquer Polish", "{got}");
        assert_eq!(pick["yours"], json!(true));
        assert_eq!(pick["local_path"], json!("/mine/zebra-polish"));
        assert!(pick["confidence"].as_f64().unwrap() >= 0.2, "{got}");
        assert!(pick["in_project"].is_null(), "no project given: {got}");
        let steps = got["how_to_add"].to_string();
        assert!(steps.contains("clear yes") && steps.contains(".claude/skills"), "{steps}");
        assert!(got["picks_file"]["path"].as_str().unwrap().ends_with(".toolshelf/picks.json"));

        let none = payload(shelf.recommend_skills(Parameters(RecommendArgs {
            goal: "bake a sourdough bread".into(),
            project_path: None,
        })));
        assert_eq!(none["picks"], json!([]), "{none}");
        assert!(none["note"].as_str().unwrap().contains("gap"), "{none}");
    }

    #[test]
    fn an_own_skill_is_flagged_on_every_answer_and_found_by_its_folder_name() {
        let shelf = own_shelf();
        let route = payload(shelf.route_tool(Parameters(RouteArgs {
            query: "polish zebra lacquer on antique furniture".into(),
            top_k: Some(3),
            constraints: None,
            cost: None,
        })));
        assert_eq!(route["picks"][0]["yours"], json!(true), "{route}");
        assert_eq!(route["picks"][0]["local_path"], json!("/mine/zebra-polish"));
        let found = payload(shelf.search_tools(Parameters(SearchArgs {
            query: "zebra lacquer".into(),
            topic: None,
            top_k: Some(3),
            cost: None,
        })));
        assert_eq!(found["tools"][0]["yours"], json!(true), "{found}");
        for name in ["Zebra Lacquer Polish", "zebra lacquer polish", "zebra-polish", "ZEBRA-POLISH"] {
            let one = payload(shelf.get_tool(Parameters(NameArgs { name: name.into() })));
            assert_eq!(one["name"], "Zebra Lacquer Polish", "{name}: {one}");
            assert_eq!(one["yours"], json!(true));
        }
        let alpha = payload(shelf.get_tool(Parameters(NameArgs { name: "Alpha".into() })));
        assert!(alpha["yours"].is_null() && alpha["local_path"].is_null(), "{alpha}");
        let plain = payload(shelf.get_tool(Parameters(NameArgs { name: "alpha-x".into() })));
        assert!(plain["error"].is_string(), "{plain}");
    }

    #[test]
    fn recommend_skills_says_whether_the_project_already_has_each_skill() {
        let root = std::env::temp_dir().join(format!("toolshelf-recommend-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let folder = root.join("mine").join("zebra-polish");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("SKILL.md"), "# Zebra\n").unwrap();
        let project = root.join("project");
        std::fs::create_dir_all(&project).unwrap();
        let tools = vec![shelf_core::skill_tool(&shelf_core::LocalSkill {
            name: "Zebra Lacquer Polish".into(),
            description: "Polish zebra lacquer on antique furniture with a soft cloth.".into(),
            folder: folder.clone(),
        })];
        let shelf = Shelf::with_tools(Arc::new(tools));
        let ask = |path: &std::path::Path| {
            payload(shelf.recommend_skills(Parameters(RecommendArgs {
                goal: "polish zebra lacquer on antique furniture".into(),
                project_path: Some(path.to_string_lossy().to_string()),
            })))
        };
        assert_eq!(ask(&project)["picks"][0]["in_project"], "no");

        shelf_core::project::copy_skill(&folder, &project, "claude-code", false).unwrap();
        assert_eq!(ask(&project)["picks"][0]["in_project"], "current");
        std::fs::write(folder.join("SKILL.md"), "# Zebra v2\n").unwrap();
        let got = ask(&project);
        assert_eq!(got["picks"][0]["in_project"], "changed_in_project", "no record, differs from the shelf: {got}");
        // The router only read: the project holds exactly what the copy put there.
        let held: Vec<String> = std::fs::read_dir(project.join(".claude/skills"))
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(held, ["zebra-polish"]);

        let missing = ask(&root.join("no-such-project"));
        assert_eq!(missing["picks"][0]["in_project"], "no");
        assert!(missing["project_note"].is_string(), "{missing}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
