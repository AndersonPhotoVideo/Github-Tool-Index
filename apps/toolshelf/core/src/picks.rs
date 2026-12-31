//! The tools picked for a project, in one file inside it. The app's Add to
//! project button and an agent write the same shape, so each can read the
//! other's picks. A pick is a note of a choice: nothing is installed.

use crate::{project::stays_inside, Tool};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Where the picks are, relative to the project.
pub const PICKS_PATH: &str = ".toolshelf/picks.json";

#[derive(Debug, Clone, Serialize)]
pub struct Pick {
    pub name: String,
    pub repo: String,
    pub link: String,
    pub why: String,
    pub added: String,
}

/// The pick for one tool. It never holds a path from this computer.
pub fn pick_for(tool: &Tool, today: &str) -> Pick {
    Pick {
        name: tool.name.clone(),
        repo: tool.repo.clone(),
        link: tool.link.clone(),
        why: tool.summary.clone(),
        added: today.into(),
    }
}

/// Every picks file a project can have: the shared one, then the older ones.
pub(crate) fn picks_files(project: &Path) -> Vec<PathBuf> {
    std::iter::once(PICKS_PATH.to_string())
        .chain(crate::project::AGENTS.iter().filter_map(|agent| {
            crate::project::agent_skills_dir(agent).map(|dir| format!("{dir}/.toolshelf-picks.json"))
        }))
        .map(|rel| project.join(rel))
        .collect()
}

fn unreadable(path: &Path) -> String {
    format!("{} is not a picks file Tool Shelf can read, so nothing was changed.", path.display())
}

fn read(path: &Path) -> Result<Value, String> {
    let text = std::fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let mut file: Value = serde_json::from_str(text.trim().trim_start_matches('\u{feff}')).map_err(|_| unreadable(path))?;
    let object = file.as_object_mut().ok_or_else(|| unreadable(path))?;
    if !object.entry("picks").or_insert_with(|| json!([])).is_array() {
        return Err(unreadable(path));
    }
    Ok(file)
}

fn write(path: &Path, file: &Value) -> Result<(), String> {
    let refused = |err: std::io::Error| format!("Tool Shelf cannot write to {}: {err}", path.display());
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(refused)?;
    }
    let text = serde_json::to_string_pretty(file).map_err(|err| err.to_string())?;
    std::fs::write(path, text + "\n").map_err(refused)
}

fn named(pick: &Value, name: &str) -> bool {
    pick["name"].as_str().is_some_and(|have| have.trim().to_lowercase() == name.trim().to_lowercase())
}

/// Add picks to the project's file and return the names that were new to it.
/// Whatever else the file holds is kept.
pub fn add_picks(project: &Path, picks: &[Pick]) -> Result<Vec<String>, String> {
    let root = std::fs::canonicalize(project)
        .ok()
        .filter(|path| path.is_dir())
        .ok_or_else(|| format!("The project folder is not there: {}. Pick the folder again.", project.display()))?;
    let path = project.join(PICKS_PATH);
    if !stays_inside(&path, &root) {
        return Err(format!("{} leads outside the project, so nothing was changed.", path.display()));
    }
    let mut file = if path.exists() { read(&path)? } else { json!({ "goal": "", "picks": [] }) };
    let mut added = Vec::new();
    if let Some(list) = file["picks"].as_array_mut() {
        for pick in picks {
            if !list.iter().any(|have| named(have, &pick.name)) {
                list.push(json!(pick));
                added.push(pick.name.clone());
            }
        }
    }
    if !added.is_empty() {
        write(&path, &file)?;
    }
    Ok(added)
}

/// Take picks out of every picks file in the project. No tool is touched.
pub fn remove_picks(project: &Path, names: &[String]) -> Result<(), String> {
    for path in picks_files(project).into_iter().filter(|path| path.exists()) {
        let mut file = read(&path)?;
        let Some(list) = file["picks"].as_array_mut() else { continue };
        let before = list.len();
        list.retain(|pick| !names.iter().any(|name| named(pick, name)));
        if list.len() != before {
            write(&path, &file)?;
        }
    }
    Ok(())
}

const ASK_FIRST: &str = "Check its docs / install guide first, and ask me before installing anything.";

fn about(tool: &Tool) -> String {
    let place = if tool.repo.is_empty() { &tool.link } else { &tool.repo };
    let place = if place.is_empty() { String::new() } else { format!(" ({place})") };
    format!("{}{place}\n{}\nHow it's used: {}", tool.name, tool.summary, tool.how_used)
}

/// The text to paste to an agent for one tool.
pub fn agent_prompt(tool: &Tool) -> String {
    format!("Use this tool from my Tool Shelf: {}\n{ASK_FIRST}\n", about(tool))
}

/// The text to paste to an agent for everything picked for a project.
pub fn stack_prompt(goal: &str, tools: &[&Tool]) -> String {
    let goal = if goal.trim().is_empty() { String::new() } else { format!("The project: {}\n\n", goal.trim()) };
    let list: Vec<String> = tools.iter().map(|tool| format!("- {}", about(tool).replace('\n', "\n  "))).collect();
    format!("{goal}Use these tools from my Tool Shelf:\n\n{}\n\n{}\n", list.join("\n\n"), ASK_FIRST.replace("its docs", "each tool's docs"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Tmp(PathBuf);
    impl Tmp {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("toolshelf-picks-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Tmp(dir)
        }
        fn text(&self) -> String {
            std::fs::read_to_string(self.0.join(PICKS_PATH)).unwrap()
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn tool(name: &str) -> Tool {
        Tool {
            name: name.into(),
            repo: format!("a/{name}"),
            summary: format!("{name} does a job."),
            how_used: "Run it.".into(),
            local_path: "D:/private/skill".into(),
            ..Tool::default()
        }
    }

    #[test]
    fn a_pick_records_what_why_and_when_and_never_a_path_from_this_computer() {
        let dir = Tmp::new("add");
        let added = add_picks(&dir.0, &[pick_for(&tool("Blender"), "2026-12-31")]).unwrap();
        assert_eq!(added, ["Blender"]);
        let file: serde_json::Value = serde_json::from_str(&dir.text()).unwrap();
        let pick = &file["picks"][0];
        assert_eq!(pick["name"], "Blender");
        assert_eq!(pick["repo"], "a/Blender");
        assert_eq!(pick["why"], "Blender does a job.");
        assert_eq!(pick["added"], "2026-12-31");
        assert!(!dir.text().contains("private"));
        assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1, "only .toolshelf was made");
    }

    #[test]
    fn a_repeat_is_not_added_twice_and_what_an_agent_wrote_is_kept() {
        let dir = Tmp::new("keep");
        std::fs::create_dir_all(dir.0.join(".toolshelf")).unwrap();
        std::fs::write(dir.0.join(PICKS_PATH), "\u{feff}{\"goal\":\"A game\",\"by\":\"agent\",\"picks\":[{\"name\":\"Godot\",\"why\":\"engine\",\"x\":1}]}").unwrap();
        let picks = [pick_for(&tool("godot"), "d"), pick_for(&tool("Blender"), "d"), pick_for(&tool("Blender"), "d")];
        assert_eq!(add_picks(&dir.0, &picks).unwrap(), ["Blender"]);
        let file: serde_json::Value = serde_json::from_str(&dir.text()).unwrap();
        assert_eq!(file["goal"], "A game");
        assert_eq!(file["by"], "agent");
        assert_eq!(file["picks"].as_array().unwrap().len(), 2);
        assert_eq!(file["picks"][0]["x"], 1);
        remove_picks(&dir.0, &["GODOT".into()]).unwrap();
        let file: serde_json::Value = serde_json::from_str(&dir.text()).unwrap();
        assert_eq!(file["picks"].as_array().unwrap().len(), 1);
        assert_eq!(file["by"], "agent");
    }

    #[test]
    fn a_pick_in_an_older_picks_file_can_be_removed_too() {
        let dir = Tmp::new("older");
        let old = dir.0.join(".claude/skills/.toolshelf-picks.json");
        std::fs::create_dir_all(old.parent().unwrap()).unwrap();
        std::fs::write(&old, r#"{"goal":"g","picks":[{"name":"a"},{"name":"b"}]}"#).unwrap();
        remove_picks(&dir.0, &["a".into()]).unwrap();
        let text = std::fs::read_to_string(&old).unwrap();
        assert!(!text.contains("\"a\"") && text.contains("\"b\""), "{text}");
        assert!(!dir.0.join(PICKS_PATH).exists());
    }

    #[test]
    fn a_missing_project_or_a_file_that_is_not_json_is_an_error_and_nothing_is_changed() {
        let dir = Tmp::new("bad");
        let gone = dir.0.join("gone");
        assert!(add_picks(&gone, &[pick_for(&tool("a"), "d")]).unwrap_err().contains("gone"));
        assert!(!gone.exists());
        std::fs::create_dir_all(dir.0.join(".toolshelf")).unwrap();
        for broken in ["{half", "[]", r#"{"picks":"x"}"#] {
            std::fs::write(dir.0.join(PICKS_PATH), broken).unwrap();
            assert!(add_picks(&dir.0, &[pick_for(&tool("a"), "d")]).is_err(), "{broken}");
            assert_eq!(dir.text(), broken);
        }
    }

    #[test]
    fn the_prompt_for_an_agent_names_the_tool_and_asks_before_installing() {
        let mut mixamo = tool("Mixamo");
        mixamo.repo.clear();
        mixamo.link = "https://www.mixamo.com".into();
        let one = agent_prompt(&mixamo);
        assert!(one.starts_with("Use this tool from my Tool Shelf: Mixamo (https://www.mixamo.com)"), "{one}");
        assert!(one.contains("Mixamo does a job.") && one.contains("How it's used: Run it."));
        assert!(one.contains("ask me before installing anything"));
        let many = stack_prompt("A game", &[&mixamo, &tool("Blender")]);
        assert!(many.contains("A game") && many.contains("Mixamo") && many.contains("Blender (a/Blender)"), "{many}");
        assert_eq!(many.matches("ask me before installing anything").count(), 1);
    }
}
