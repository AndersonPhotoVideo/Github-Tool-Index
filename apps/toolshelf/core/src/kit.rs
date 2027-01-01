//! What the app's My skills and Project kit views need, kept out of the Tauri
//! commands so it can be tested: the folder list with counts, the usual folders
//! to suggest, the recent projects, the picks an agent saved in a project, the
//! skills that fit a goal, adding or updating one skill in a project, and the
//! prompts for Send to Claude and Ask Claude.
//!
//! Nothing here adds a folder or copies a file by itself. Every function that
//! writes is called from a button the person pressed. Nothing writes a path from
//! this computer into a project.

use crate::my_skills::{configured_folders, path_key, scan, slug};
use crate::project::{
    agent_skills_dir, copy_skill, in_project, project_status, record_skill, shelf_copy, today,
    CopyError, CopyOutcome, SkillState, AGENTS,
};
use crate::recommend::{recommend_skills, why_line};
use crate::Tool;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// An agent the person can add a skill for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AgentChoice {
    pub id: &'static str,
    pub label: &'static str,
    /// The skills folder inside a project, written with `/`.
    pub folder: &'static str,
}

/// The name a person knows an agent by.
pub fn agent_label(agent: &str) -> &'static str {
    match agent {
        "claude-code" => "Claude Code",
        "codex" => "Codex",
        "cursor" => "Cursor",
        _ => "",
    }
}

/// The agents `project::AGENTS` knows, with friendly labels, in that order.
pub fn agent_choices() -> Vec<AgentChoice> {
    AGENTS
        .iter()
        .filter_map(|id| {
            Some(AgentChoice {
                id,
                label: agent_label(id),
                folder: agent_skills_dir(id)?,
            })
        })
        .collect()
}

// ---- My skills folders ------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderInfo {
    pub path: String,
    /// How many skills the scan finds in it.
    pub count: usize,
    /// True for the folder named by TOOLSHELF_SKILLS_DIR, which the app cannot remove.
    pub from_env: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct MySkillsState {
    pub folders: Vec<FolderInfo>,
    /// Own skills on the shelf: each name once, even when two folders hold it.
    pub total: usize,
}

/// The folders in use, a count for each, and the total. `env` is
/// TOOLSHELF_SKILLS_DIR and `file_text` is the saved `my-skills.json`.
pub fn my_skills_state(env: Option<&str>, file_text: &str) -> MySkillsState {
    let from_env = env
        .map(str::trim)
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from);
    let mut names = std::collections::HashSet::new();
    let folders = configured_folders(env, file_text)
        .into_iter()
        .map(|folder| {
            let found = scan(&folder);
            for skill in &found {
                names.insert(slug(&skill.name));
            }
            FolderInfo {
                from_env: from_env
                    .as_ref()
                    .is_some_and(|dir| path_key(dir) == path_key(&folder)),
                count: found.len(),
                path: folder.to_string_lossy().to_string(),
            }
        })
        .collect();
    names.remove("");
    MySkillsState {
        folders,
        total: names.len(),
    }
}

/// A usual skills folder that exists and holds at least one skill.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FolderSuggestion {
    pub path: String,
    pub count: usize,
}

/// The usual places an agent keeps a person's skills, under `home`.
const USUAL_FOLDERS: &[&str] = &[".claude/skills", ".agents/skills", ".codex/skills", ".cursor/skills"];

/// Which of the usual folders exist, hold a skill, and are not in use already.
/// They are only offered; the person adds one with a click.
pub fn folder_suggestions(home: &Path, in_use: &[PathBuf]) -> Vec<FolderSuggestion> {
    USUAL_FOLDERS
        .iter()
        .map(|rel| rel.split('/').fold(home.to_path_buf(), |path, part| path.join(part)))
        .filter(|folder| folder.is_dir())
        .filter(|folder| !in_use.iter().any(|used| path_key(used) == path_key(folder)))
        .filter_map(|folder| {
            let count = scan(&folder).len();
            (count > 0).then(|| FolderSuggestion {
                path: folder.to_string_lossy().to_string(),
                count,
            })
        })
        .collect()
}

// ---- Recent projects --------------------------------------------------------

/// The most projects remembered.
pub const RECENT_MAX: usize = 8;

/// Where the recent projects are kept. It is never uploaded.
pub fn projects_path() -> PathBuf {
    crate::cache_dir().join("projects.json")
}

/// The projects in a `projects.json` text, newest first. A bad text means none.
pub fn read_recent(text: &str) -> Vec<PathBuf> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text.trim().trim_start_matches('\u{feff}')) else {
        return Vec::new();
    };
    value
        .get("recent")
        .and_then(|list| list.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|item| item.as_str())
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(PathBuf::from)
                .take(RECENT_MAX)
                .collect()
        })
        .unwrap_or_default()
}

/// The file text with `project` moved to the front, each project once, at most
/// `RECENT_MAX` kept.
pub fn remember_project(text: &str, project: &Path) -> String {
    let mut recent = vec![project.to_path_buf()];
    recent.extend(
        read_recent(text)
            .into_iter()
            .filter(|have| path_key(have) != path_key(project)),
    );
    recent.truncate(RECENT_MAX);
    let list: Vec<String> = recent.iter().map(|path| path.to_string_lossy().to_string()).collect();
    let mut out = serde_json::to_string_pretty(&serde_json::json!({ "recent": list }))
        .unwrap_or_else(|_| "{\"recent\":[]}".into());
    out.push('\n');
    out
}

/// Recent projects that are still folders on this computer.
pub fn existing_recent(text: &str) -> Vec<PathBuf> {
    read_recent(text).into_iter().filter(|path| path.is_dir()).collect()
}

// ---- Finding a skill on the shelf -------------------------------------------

/// The shelf entry for a name. An exact name wins, and an entry of kind "skill"
/// wins over an app of the same name. Then comes a match on the skill's folder
/// name. Entries with a copy on this computer come before entries without one.
pub fn find_skill<'a>(tools: &'a [Tool], name: &str) -> Option<&'a Tool> {
    let needle = name.trim().to_lowercase();
    if needle.is_empty() {
        return None;
    }
    let key = slug(name);
    let folder_is = |tool: &Tool| {
        Path::new(&tool.local_path)
            .file_name()
            .is_some_and(|folder| folder.to_string_lossy().to_lowercase() == needle)
    };
    let by = |test: &dyn Fn(&Tool) -> bool| {
        tools
            .iter()
            .find(|tool| tool.kind == "skill" && !tool.local_path.is_empty() && test(tool))
            .or_else(|| tools.iter().find(|tool| tool.kind == "skill" && test(tool)))
    };
    by(&|tool| tool.name.to_lowercase() == needle)
        .or_else(|| by(&|tool| folder_is(tool)))
        .or_else(|| by(&|tool| slug(&tool.name) == key))
}

// ---- Adding one skill to a project ------------------------------------------

/// What happened when a skill was added or updated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AddResult {
    /// `copied`, `already_current`, `replaced` or `conflict`.
    pub status: &'static str,
    /// One plain line for the person.
    pub message: String,
    /// Where the copy is, relative to the project.
    pub destination: String,
    pub files: usize,
    /// Where an old copy was moved, relative to the project.
    pub old_copy: Option<String>,
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Copy the shelf skill called `name` into the project's skills folder for
/// `agent`, check the copy, and write the record. `replace` is true only after
/// the person said yes to replacing a different copy. A different copy without
/// that yes is not an error: it comes back as `conflict` and nothing is touched.
pub fn add_skill(
    tools: &[Tool],
    name: &str,
    project: &Path,
    agent: &str,
    replace: bool,
) -> Result<AddResult, String> {
    let tool = find_skill(tools, name)
        .filter(|tool| !tool.local_path.trim().is_empty())
        .ok_or_else(|| {
            format!("Tool Shelf has no copy of '{name}' on this computer, so it cannot add it. Use Send to Claude instead.")
        })?;
    let source = if tool.mine || !tool.repo.contains('/') {
        "my-skills".to_string()
    } else {
        format!("github:{}", tool.repo)
    };
    copy_and_record(Path::new(&tool.local_path), project, agent, replace, &source)
}

fn copy_and_record(
    src: &Path,
    project: &Path,
    agent: &str,
    replace: bool,
    source: &str,
) -> Result<AddResult, String> {
    match copy_skill(src, project, agent, replace) {
        Ok(report) => {
            record_skill(project, agent, &report.name, source, &report.hash, &today())?;
            let (status, message) = match report.outcome {
                CopyOutcome::Copied => (
                    "copied",
                    format!(
                        "Added {}. Copy checked against your shelf.",
                        plural(report.files, "file", "files")
                    ),
                ),
                CopyOutcome::AlreadyCurrent => (
                    "already_current",
                    "The project already has this exact copy. Nothing was changed.".to_string(),
                ),
                CopyOutcome::Replaced => (
                    "replaced",
                    format!(
                        "Replaced it with {}. The old copy is kept in {}.",
                        plural(report.files, "file", "files"),
                        report.old_copy.clone().unwrap_or_default()
                    ),
                ),
            };
            Ok(AddResult {
                status,
                message,
                destination: report.destination,
                files: report.files,
                old_copy: report.old_copy,
            })
        }
        Err(CopyError::Conflict(name)) => Ok(AddResult {
            status: "conflict",
            message: format!(
                "This project already has a different '{name}'. Replace it? The old copy is kept, not deleted."
            ),
            destination: agent_skills_dir(agent)
                .map(|dir| format!("{dir}/{name}"))
                .unwrap_or_default(),
            files: 0,
            old_copy: None,
        }),
        Err(err) => Err(err.to_string()),
    }
}

/// Bring one out-of-date project skill up to the shelf's copy. Only a copy
/// that is `out_of_date` is updated: one the person edited in the project is
/// left alone, and the old copy of an update is always kept.
pub fn update_project_skill(
    tools: &[Tool],
    name: &str,
    project: &Path,
    agent: &str,
) -> Result<AddResult, String> {
    let state = project_status(project, agent, tools)
        .into_iter()
        .find(|skill| skill.name.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("'{name}' is not in this project's skills folder."))?;
    match state.state {
        SkillState::OutOfDate => {}
        SkillState::Current => return Err(format!("'{name}' is already up to date.")),
        SkillState::ChangedInProject => {
            return Err(format!(
                "'{name}' was edited in this project, so Tool Shelf did not replace it. Copy your edits out first if you want the shelf's version."
            ))
        }
        SkillState::NotFromShelf => {
            return Err(format!("'{name}' was not added by Tool Shelf, so it is not updated here."))
        }
    }
    let tool = shelf_copy(tools, &state.name)
        .ok_or_else(|| format!("Tool Shelf has no copy of '{name}' on this computer."))?;
    let source = state.source.unwrap_or_else(|| "my-skills".into());
    copy_and_record(Path::new(&tool.local_path), project, agent, true, &source)
}

// ---- Suggested skills -------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Suggestion {
    pub name: String,
    pub why: String,
    pub yours: bool,
    /// True when Tool Shelf has a copy on this computer to add. Otherwise the
    /// skill can only be sent to Claude.
    pub can_add: bool,
    /// `no`, `current`, `out_of_date` or `changed_in_project`. Empty when no project is given.
    pub in_project: String,
    pub confidence: f32,
}

/// The most skills Suggested lists. The router's recommend_skills uses the same.
pub const MAX_SUGGESTED: usize = 8;

/// Skills that fit `goal`, ranked by the same function the router's
/// `recommend_skills` uses.
pub fn suggest(tools: &[Tool], goal: &str, project: Option<&Path>) -> Vec<Suggestion> {
    recommend_skills(tools, goal, MAX_SUGGESTED)
        .into_iter()
        .map(|pick| {
            let tool = &tools[pick.index];
            Suggestion {
                name: tool.name.clone(),
                why: why_line(tool),
                yours: tool.mine,
                can_add: !tool.local_path.trim().is_empty(),
                in_project: project
                    .map(|project| in_project(project, tool).to_string())
                    .unwrap_or_default(),
                confidence: (pick.confidence * 100.0).round() / 100.0,
            }
        })
        .collect()
}

// ---- Picks an agent saved in the project ------------------------------------

#[derive(Debug, Default, Deserialize)]
struct PicksFile {
    #[serde(default)]
    goal: String,
    #[serde(default)]
    picks: Vec<PickLine>,
}

#[derive(Debug, Default, Deserialize)]
struct PickLine {
    #[serde(default)]
    name: String,
    #[serde(default)]
    why: String,
}

/// One pick an agent saved, set against the shelf.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PickRow {
    pub name: String,
    pub why: String,
    /// False for a name the shelf does not have: shown as "not on your shelf".
    pub on_shelf: bool,
    /// True when Tool Shelf has a copy on this computer, so it can be ticked.
    pub can_add: bool,
    /// The shelf entry's own name when it differs, such as "comfyui (your skill)".
    pub shelf_name: String,
    pub in_project: String,
    /// False for a tool that is not a skill: a note of a choice, with nothing to copy.
    pub is_skill: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct PicksView {
    pub goal: String,
    pub picks: Vec<PickRow>,
}

/// The most picks read from the file.
const MAX_PICKS: usize = 50;

/// Everything picked for a project, from the shared picks file and the older
/// per-agent ones. A missing or unreadable file holds none.
pub fn read_picks(project: &Path, tools: &[Tool]) -> Option<PicksView> {
    crate::picks::picks_files(project)
        .iter()
        .filter_map(|path| std::fs::read_to_string(path).ok())
        .filter_map(|text| picks_view(&text, project, tools))
        .reduce(|mut all, more| {
            if all.goal.is_empty() {
                all.goal = more.goal;
            }
            for pick in more.picks {
                if !all.picks.iter().any(|have| slug(&have.name) == slug(&pick.name)) {
                    all.picks.push(pick);
                }
            }
            all
        })
}

/// The picks in a file's text, set against the shelf.
pub fn picks_view(text: &str, project: &Path, tools: &[Tool]) -> Option<PicksView> {
    let file: PicksFile = serde_json::from_str(text.trim().trim_start_matches('\u{feff}')).ok()?;
    let mut seen = std::collections::HashSet::new();
    let picks = file
        .picks
        .into_iter()
        .filter(|pick| !pick.name.trim().is_empty() && seen.insert(slug(&pick.name)))
        .take(MAX_PICKS)
        .map(|pick| {
            let skill = find_skill(tools, &pick.name);
            let tool = tools
                .iter()
                .find(|tool| tool.name.eq_ignore_ascii_case(pick.name.trim()))
                .or(skill);
            PickRow {
                is_skill: skill.is_some(),
                why: pick.why.trim().to_string(),
                on_shelf: tool.is_some(),
                can_add: skill.is_some_and(|tool| !tool.local_path.trim().is_empty()),
                shelf_name: tool.map(|tool| tool.name.clone()).unwrap_or_default(),
                in_project: skill
                    .map(|tool| in_project(project, tool).to_string())
                    .unwrap_or_default(),
                name: pick.name.trim().to_string(),
            }
        })
        .collect();
    Some(PicksView {
        goal: file.goal.trim().to_string(),
        picks,
    })
}

// ---- Prompts ----------------------------------------------------------------

/// The Send to Claude text for one skill. It names the skill, says where to
/// read it from, asks before replacing anything, and asks for a report. The
/// text goes to the clipboard only; it is never saved in a project.
pub fn skill_prompt(tool: &Tool, project: Option<&Path>) -> String {
    let folder = agent_skills_dir("claude-code").unwrap_or(".claude/skills");
    let place = match project {
        Some(path) => format!("the project at {}", path.display()),
        None => "this project".to_string(),
    };
    let folder_name = Path::new(&tool.local_path)
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| slug(&tool.name));
    let read = if !tool.local_path.trim().is_empty() {
        format!(
            "It is one of my own skills. Read it from this folder on my computer: {}\n   Copy the whole folder, every file in it.",
            tool.local_path
        )
    } else {
        format!(
            "Load it with the read_skill tool from the tool-shelf MCP server: call read_skill with the name \"{}\". It returns the SKILL.md text, plus the repo, the branch, skill_dir and files, which are that skill's own files in the repo. Each path in files starts with skill_dir. Save SKILL.md, then fetch each other listed file from that repo and branch and save it inside the new folder under its path with the skill_dir part taken off the front (so skills/x/scripts/a.py becomes scripts/a.py).",
            tool.name
        )
    };
    format!(
        "Add the skill \"{name}\" to {place}.\n\n\
1. {read}\n\
2. Put it in {folder}/{folder_name}/ inside {place}, keeping the folder name and the file names.\n\
3. If {folder}/{folder_name}/ already exists and is different, stop and ask me before replacing it. If I say yes, keep the old copy: move it to .claude/.toolshelf-old/skills/ (beside the skills folder, never inside it) and never delete it.\n\
4. Do not write any path from my computer into the project.\n\
5. When you are done, tell me which files you copied and where.\n",
        name = tool.name,
    )
}

/// The Ask Claude text for the Project kit: recommend skills with the
/// tool-shelf router, save the picks, and add only the ones the person approves.
pub fn ask_claude_prompt(project: Option<&Path>, goal: &str) -> String {
    let place = match project {
        Some(path) => format!("the project at {}", path.display()),
        None => "this project".to_string(),
    };
    let about = if goal.trim().is_empty() {
        "Work out what the project is by looking at it.".to_string()
    } else {
        format!("The project is: {}", goal.trim())
    };
    let picks = crate::picks::PICKS_PATH;
    format!(
        "Recommend skills for {place} using the tool-shelf MCP server.\n\n\
{about}\n\n\
1. Call recommend_skills with the goal{path}. It only reads; it copies nothing.\n\
2. Show me the list: each skill's name and why, and which ones are mine (yours: true).\n\
3. Save your picks to {picks} inside the project, as {{\"goal\": \"what the project is\", \"picks\": [{{\"name\": \"skill name\", \"why\": \"one line\"}}]}}, so I can review them in the Tool Shelf app. Do not put any path from my computer in that file.\n\
4. Wait for my yes on each skill. Add only the ones I approve into .claude/skills/, keeping the folder names. Ask before replacing anything that is already there, and keep the old copy: move it to .claude/.toolshelf-old/skills/ (beside the skills folder, never inside it), never delete it.\n\
5. Tell me what you added.\n",
        path = match project {
            Some(path) => format!(" and project_path {}", path.display()),
            None => String::new(),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::my_skills::{merge_my_skills, LocalSkill};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct Tmp(PathBuf);

    impl Tmp {
        fn new() -> Self {
            let n = COUNTER.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!("toolshelf-kit-{}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Tmp(dir)
        }
        fn path(&self) -> &Path {
            &self.0
        }
        fn skill(&self, rel: &str, body: &str) -> PathBuf {
            let dir = self.0.join(rel);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("SKILL.md"), body).unwrap();
            dir
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn named_skill(root: &Tmp, name: &str, description: &str) -> PathBuf {
        root.skill(name, &format!("---\nname: {name}\ndescription: {description}\n---\n# {name}\n"))
    }

    fn shelf(name: &str, kind: &str) -> Tool {
        serde_json::from_value(serde_json::json!({
            "name": name, "repo": "example/shelf", "summary": format!("{name} summary"),
            "description": format!("{name} does a job. More."), "kind": kind,
            "topics": ["coding"], "category": "Coding",
        }))
        .unwrap()
    }

    fn own_on_shelf(tools: &mut Vec<Tool>, root: &Tmp) {
        let skills: Vec<LocalSkill> = scan(root.path());
        merge_my_skills(tools, &skills);
    }

    #[test]
    fn the_agents_offered_are_the_confirmed_ones_with_friendly_names() {
        let choices = agent_choices();
        let labels: Vec<&str> = choices.iter().map(|choice| choice.label).collect();
        assert_eq!(labels, ["Claude Code", "Codex", "Cursor"]);
        assert_eq!(choices[0].id, "claude-code");
        assert_eq!(choices[0].folder, ".claude/skills");
        assert_eq!(choices.len(), AGENTS.len());
        assert_eq!(agent_label("nope"), "");
    }

    #[test]
    fn the_state_counts_each_folder_and_each_name_once() {
        let one = Tmp::new();
        let two = Tmp::new();
        named_skill(&one, "alpha", "First");
        named_skill(&one, "shared", "In both folders");
        named_skill(&two, "shared", "In both folders");
        named_skill(&two, "beta", "Second");
        let file = crate::my_skills::add_folder("", two.path());
        let state = my_skills_state(one.path().to_str(), &file);
        assert_eq!(state.folders.len(), 2);
        assert_eq!((state.folders[0].count, state.folders[0].from_env), (2, true));
        assert_eq!((state.folders[1].count, state.folders[1].from_env), (2, false));
        assert_eq!(state.total, 3, "'shared' is one skill");
        let empty = my_skills_state(None, "");
        assert!(empty.folders.is_empty());
        assert_eq!(empty.total, 0);
        // A saved folder that is gone is still listed, with none in it.
        let gone = crate::my_skills::add_folder("", &one.path().join("not-there"));
        assert_eq!(my_skills_state(None, &gone).folders[0].count, 0);
    }

    #[test]
    fn the_total_is_the_number_of_own_skills_on_the_shelf() {
        let one = Tmp::new();
        named_skill(&one, "alpha", "First");
        named_skill(&one, "ComfyUI", "Run image jobs");
        named_skill(&one, "skill-creator", "Make skills");
        let mut tools = vec![shelf("ComfyUI", "app"), shelf("skill-creator", "skill")];
        own_on_shelf(&mut tools, &one);
        let state = my_skills_state(one.path().to_str(), "");
        assert_eq!(tools.iter().filter(|tool| tool.mine).count(), state.total);
        assert_eq!(state.total, 3);
    }

    #[test]
    fn only_usual_folders_that_hold_a_skill_and_are_not_in_use_are_suggested() {
        let home = Tmp::new();
        let claude = home.path().join(".claude").join("skills");
        std::fs::create_dir_all(claude.join("one")).unwrap();
        std::fs::write(claude.join("one").join("SKILL.md"), "# One\n\nA skill.\n").unwrap();
        // Exists but holds no skill.
        std::fs::create_dir_all(home.path().join(".agents").join("skills")).unwrap();
        // Holds a skill, and is already in use.
        let codex = home.path().join(".codex").join("skills");
        std::fs::create_dir_all(codex.join("two")).unwrap();
        std::fs::write(codex.join("two").join("SKILL.md"), "# Two\n\nA skill.\n").unwrap();
        let got = folder_suggestions(home.path(), std::slice::from_ref(&codex));
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].count, 1);
        assert!(got[0].path.replace('\\', "/").ends_with(".claude/skills"));
        if cfg!(windows) {
            assert!(!got[0].path.contains('/'), "Windows shows backslashes throughout: {}", got[0].path);
        }
        assert!(folder_suggestions(&home.path().join("no-home"), &[]).is_empty());
    }

    #[test]
    fn recent_projects_keep_the_newest_first_once_each_and_at_most_eight() {
        let mut text = String::new();
        for n in 0..10 {
            text = remember_project(&text, Path::new(&format!("C:/p/{n}")));
        }
        let got = read_recent(&text);
        assert_eq!(got.len(), RECENT_MAX);
        assert_eq!(got[0], PathBuf::from("C:/p/9"));
        text = remember_project(&text, Path::new("C:/p/5/"));
        let got = read_recent(&text);
        assert_eq!(got[0], PathBuf::from("C:/p/5/"));
        assert_eq!(got.iter().filter(|path| path_key(path) == path_key(Path::new("C:/p/5"))).count(), 1);
        assert!(read_recent("not json").is_empty());
        assert!(read_recent("").is_empty());
        assert!(read_recent("{\"recent\": 3}").is_empty());
        let tmp = Tmp::new();
        let text = remember_project("", tmp.path());
        assert_eq!(existing_recent(&text), [tmp.path().to_path_buf()]);
        let text = remember_project(&text, &tmp.path().join("gone"));
        assert_eq!(existing_recent(&text), [tmp.path().to_path_buf()], "a folder that is gone is dropped");
    }

    #[test]
    fn a_skill_is_found_by_name_or_folder_and_a_skill_beats_an_app_of_the_same_name() {
        let root = Tmp::new();
        named_skill(&root, "comfyui", "Run image jobs");
        let mut tools = vec![shelf("ComfyUI", "app")];
        own_on_shelf(&mut tools, &root);
        assert_eq!(find_skill(&tools, "comfyui").unwrap().name, "comfyui (your skill)");
        assert_eq!(find_skill(&tools, "ComfyUI").unwrap().name, "comfyui (your skill)");
        assert_eq!(find_skill(&tools, "comfyui (your skill)").unwrap().name, "comfyui (your skill)");
        assert!(find_skill(&tools, "").is_none());
        assert!(find_skill(&tools, "nothing here").is_none());
        // An app alone is not a skill.
        assert!(find_skill(&[shelf("Blender", "app")], "Blender").is_none());
    }

    #[test]
    fn adding_copies_checks_records_and_never_writes_a_path() {
        let root = Tmp::new();
        let project = Tmp::new();
        named_skill(&root, "photo-cleaner", "Clean photos");
        std::fs::create_dir_all(root.path().join("photo-cleaner").join("scripts")).unwrap();
        std::fs::write(root.path().join("photo-cleaner").join("scripts").join("run.py"), "print(1)\n").unwrap();
        let mut tools = Vec::new();
        own_on_shelf(&mut tools, &root);

        let first = add_skill(&tools, "photo-cleaner", project.path(), "claude-code", false).unwrap();
        assert_eq!(first.status, "copied");
        assert_eq!(first.files, 2);
        assert_eq!(first.destination, ".claude/skills/photo-cleaner");
        assert_eq!(first.message, "Added 2 files. Copy checked against your shelf.");
        assert!(project.path().join(".claude/skills/photo-cleaner/scripts/run.py").is_file());
        let record = std::fs::read_to_string(project.path().join(".claude/skills/.toolshelf.json")).unwrap();
        assert!(record.contains("\"my-skills\"") && record.contains("photo-cleaner"));
        assert!(!record.contains(root.path().to_string_lossy().as_ref()), "{record}");
        assert!(!record.contains(':') || !record.contains('\\'), "{record}");

        let again = add_skill(&tools, "photo-cleaner", project.path(), "claude-code", false).unwrap();
        assert_eq!(again.status, "already_current");

        // The same skill for another agent goes to that agent's folder.
        let cursor = add_skill(&tools, "photo-cleaner", project.path(), "cursor", false).unwrap();
        assert_eq!(cursor.destination, ".cursor/skills/photo-cleaner");

        // A different copy in the project is a question, not an error and not a change.
        std::fs::write(project.path().join(".claude/skills/photo-cleaner/SKILL.md"), "edited").unwrap();
        let clash = add_skill(&tools, "photo-cleaner", project.path(), "claude-code", false).unwrap();
        assert_eq!(clash.status, "conflict");
        assert!(clash.message.contains("different") && clash.message.contains("kept"));
        assert_eq!(
            std::fs::read_to_string(project.path().join(".claude/skills/photo-cleaner/SKILL.md")).unwrap(),
            "edited"
        );
        let replaced = add_skill(&tools, "photo-cleaner", project.path(), "claude-code", true).unwrap();
        assert_eq!(replaced.status, "replaced");
        let old = replaced.old_copy.expect("old copy is kept");
        assert_eq!(std::fs::read_to_string(project.path().join(&old).join("SKILL.md")).unwrap(), "edited");
    }

    #[test]
    fn adding_a_skill_with_no_copy_here_or_to_a_missing_project_says_what_to_do() {
        let root = Tmp::new();
        named_skill(&root, "mine-one", "Mine");
        let mut tools = vec![shelf("shelf-only", "skill")];
        own_on_shelf(&mut tools, &root);
        let project = Tmp::new();
        let none = add_skill(&tools, "shelf-only", project.path(), "claude-code", false).unwrap_err();
        assert!(none.contains("Send to Claude"), "{none}");
        let gone = add_skill(&tools, "mine-one", &project.path().join("gone"), "claude-code", false).unwrap_err();
        assert!(gone.contains("Pick the folder again"), "{gone}");
        let agent = add_skill(&tools, "mine-one", project.path(), "vim", false).unwrap_err();
        assert!(agent.contains("does not know"), "{agent}");
    }

    #[test]
    fn an_update_only_replaces_an_out_of_date_copy_and_keeps_the_old_one() {
        let root = Tmp::new();
        let project = Tmp::new();
        let dir = named_skill(&root, "tidy", "Tidy up");
        let mut tools = Vec::new();
        own_on_shelf(&mut tools, &root);
        add_skill(&tools, "tidy", project.path(), "claude-code", false).unwrap();
        let current = update_project_skill(&tools, "tidy", project.path(), "claude-code").unwrap_err();
        assert!(current.contains("up to date"), "{current}");

        std::fs::write(dir.join("SKILL.md"), "---\nname: tidy\ndescription: Tidy up v2\n---\n").unwrap();
        let done = update_project_skill(&tools, "tidy", project.path(), "claude-code").unwrap();
        assert_eq!(done.status, "replaced");
        assert!(done.old_copy.is_some());
        let status = project_status(project.path(), "claude-code", &tools);
        assert_eq!(status[0].state, SkillState::Current);

        // An edit made in the project is never overwritten by an update.
        std::fs::write(project.path().join(".claude/skills/tidy/SKILL.md"), "mine").unwrap();
        std::fs::write(dir.join("SKILL.md"), "---\nname: tidy\ndescription: v3\n---\n").unwrap();
        let blocked = update_project_skill(&tools, "tidy", project.path(), "claude-code").unwrap_err();
        assert!(blocked.contains("edited in this project"), "{blocked}");
        assert_eq!(std::fs::read_to_string(project.path().join(".claude/skills/tidy/SKILL.md")).unwrap(), "mine");
        assert!(update_project_skill(&tools, "ghost", project.path(), "claude-code").unwrap_err().contains("not in this project"));
    }

    #[test]
    fn suggestions_come_from_the_routers_ranking_and_say_whether_a_copy_exists() {
        let root = Tmp::new();
        named_skill(&root, "invoice-writer", "Draft and send invoices to clients and track who has paid.");
        let mut tools = vec![
            {
                let mut tool = shelf("pdf-forms", "skill");
                tool.summary = "Fill in and read PDF forms.".into();
                tool.description = "Fill in and read PDF forms.".into();
                tool.keywords = vec!["pdf".into(), "forms".into()];
                tool
            },
        ];
        own_on_shelf(&mut tools, &root);
        let project = Tmp::new();
        let found = suggest(&tools, "send an invoice to a client", Some(project.path()));
        assert!(!found.is_empty());
        assert_eq!(found[0].name, "invoice-writer");
        assert!(found[0].yours && found[0].can_add);
        assert_eq!(found[0].in_project, "no");
        assert!(found[0].why.contains("invoices"));
        let direct = recommend_skills(&tools, "send an invoice to a client", MAX_SUGGESTED);
        assert_eq!(found.len(), direct.len(), "the same function as the router");
        let forms = suggest(&tools, "fill in a PDF form", None);
        let pdf = forms.iter().find(|item| item.name == "pdf-forms").expect("shelf skill is suggested");
        assert!(!pdf.can_add && !pdf.yours, "no copy on this computer");
        assert_eq!(pdf.in_project, "");
        assert!(suggest(&tools, "   ", None).is_empty());
    }

    #[test]
    fn saved_picks_are_read_and_unknown_names_cannot_be_added() {
        let root = Tmp::new();
        named_skill(&root, "invoice-writer", "Write invoices");
        let mut tools = vec![shelf("shelf-skill", "skill")];
        own_on_shelf(&mut tools, &root);
        let project = Tmp::new();
        let dir = project.path().join(".claude").join("skills");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(".toolshelf-picks.json"),
            "\u{feff}{\"goal\": \"A billing site\", \"picks\": [{\"name\": \"invoice-writer\", \"why\": \"Writes the invoices\"}, {\"name\": \"Invoice-Writer\"}, {\"name\": \"shelf-skill\", \"why\": \"On the shelf\"}, {\"name\": \"made-up\", \"why\": \"Not real\"}, {\"why\": \"no name\"}]}",
        )
        .unwrap();
        let view = read_picks(project.path(), &tools).expect("the file is read");
        assert_eq!(view.goal, "A billing site");
        assert_eq!(view.picks.len(), 3, "a repeat and a nameless line are dropped");
        assert!(view.picks[0].on_shelf && view.picks[0].can_add);
        assert_eq!(view.picks[0].why, "Writes the invoices");
        assert!(view.picks[1].on_shelf && !view.picks[1].can_add, "on the shelf with no copy here");
        assert!(!view.picks[2].on_shelf && !view.picks[2].can_add);
        assert_eq!(view.picks[2].name, "made-up");
        // The shared picks file comes first, and holds tools as well as skills.
        let blender = crate::picks::pick_for(&shelf("Blender", "app"), "2026-12-31");
        let again = crate::picks::pick_for(&shelf("shelf-skill", "skill"), "2026-12-31");
        crate::picks::add_picks(project.path(), &[blender, again]).unwrap();
        tools.push(shelf("Blender", "app"));
        let both = read_picks(project.path(), &tools).unwrap();
        let names: Vec<&str> = both.picks.iter().map(|pick| pick.name.as_str()).collect();
        assert_eq!(names, ["Blender", "shelf-skill", "invoice-writer", "made-up"]);
        assert_eq!(both.goal, "A billing site");
        assert!(both.picks[0].on_shelf && !both.picks[0].is_skill && !both.picks[0].can_add);
        assert!(both.picks[1].is_skill);
        // No file, and a file that is not JSON, are no picks.
        assert!(read_picks(root.path(), &tools).is_none());
        assert!(picks_view("not json", project.path(), &tools).is_none());
        assert!(picks_view("{}", project.path(), &tools).unwrap().picks.is_empty());
    }

    #[test]
    fn the_send_to_claude_text_names_the_skill_where_to_read_it_and_to_ask_first() {
        let mut own = shelf("photo-cleaner", "skill");
        own.mine = true;
        own.local_path = "D:/my-skills/photo-cleaner".into();
        let text = skill_prompt(&own, None);
        assert!(text.contains("\"photo-cleaner\""), "{text}");
        assert!(text.contains("D:/my-skills/photo-cleaner"), "{text}");
        assert!(text.contains(".claude/skills/photo-cleaner/"), "{text}");
        assert!(text.contains("ask me before replacing"), "{text}");
        assert!(text.contains("tell me which files"), "{text}");
        assert!(text.contains(".claude/.toolshelf-old/skills/"), "old copies go beside the skills folder: {text}");
        assert!(!text.contains("read_skill"), "an own skill is read from its folder: {text}");

        let shelf_skill = shelf("pdf-forms", "skill");
        let text = skill_prompt(&shelf_skill, Some(Path::new("D:/work/site")));
        assert!(text.contains("read_skill"), "{text}");
        assert!(text.contains("tool-shelf"), "{text}");
        assert!(text.contains("D:/work/site"), "{text}");
        assert!(text.contains(".claude/skills/pdf-forms/"), "{text}");
    }

    #[test]
    fn the_ask_claude_text_asks_for_picks_in_the_file_and_a_yes_before_copying() {
        let text = ask_claude_prompt(Some(Path::new("D:/work/site")), "A billing website");
        assert!(text.contains("recommend_skills"), "{text}");
        assert!(text.contains("A billing website"), "{text}");
        assert!(text.contains("project_path D:/work/site"), "{text}");
        assert!(text.contains(".toolshelf/picks.json"), "{text}");
        assert!(text.contains("Wait for my yes"), "{text}");
        assert!(text.contains("keep the old copy"), "{text}");
        assert!(text.contains(".claude/.toolshelf-old/skills/"), "{text}");
        let none = ask_claude_prompt(None, "  ");
        assert!(none.contains("looking at it") && !none.contains("project_path"), "{none}");
    }
}
