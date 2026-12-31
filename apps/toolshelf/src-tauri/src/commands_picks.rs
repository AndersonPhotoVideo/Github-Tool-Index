//! The Add to project and Copy for agent buttons. They record a choice or make
//! text to paste. Nothing here installs, downloads or runs a tool.

use crate::{current_tools, remember_recent};
use shelf_core::{picks, Tool};
use std::path::Path;

fn find<'a>(tools: &'a [Tool], name: &str) -> Result<&'a Tool, String> {
    tools
        .iter()
        .find(|tool| tool.name == name)
        .ok_or_else(|| format!("'{name}' is not on your shelf."))
}

/// Record tools in the project's picks file. Returns the names that were new.
#[tauri::command(async)]
pub fn project_add_picks(project: String, names: Vec<String>) -> Result<Vec<String>, String> {
    let tools = current_tools()?;
    let today = shelf_core::project::today();
    let chosen = names
        .iter()
        .map(|name| find(&tools, name).map(|tool| picks::pick_for(tool, &today)))
        .collect::<Result<Vec<_>, _>>()?;
    let project = Path::new(&project);
    let added = picks::add_picks(project, &chosen)?;
    remember_recent(project);
    Ok(added)
}

#[tauri::command(async)]
pub fn project_remove_picks(project: String, names: Vec<String>) -> Result<(), String> {
    picks::remove_picks(Path::new(&project), &names)
}

#[tauri::command(async)]
pub fn agent_prompt(name: String) -> Result<String, String> {
    Ok(picks::agent_prompt(find(&current_tools()?, &name)?))
}

/// Everything picked for the project that is on the shelf, as one text.
#[tauri::command(async)]
pub fn project_stack_prompt(project: String) -> Result<String, String> {
    let tools = current_tools()?;
    let view = shelf_core::kit::read_picks(Path::new(&project), &tools).unwrap_or_default();
    let chosen: Vec<&Tool> = view.picks.iter().filter_map(|pick| find(&tools, &pick.shelf_name).ok()).collect();
    if chosen.is_empty() {
        return Err("This project has no picks yet.".into());
    }
    Ok(picks::stack_prompt(&view.goal, &chosen))
}

/// The router's install guide for one tool, as text to paste.
#[tauri::command(async)]
pub fn install_guide_text(name: String) -> Result<String, String> {
    let guide = toolshelf_router::install::install_guide(find(&current_tools()?, &name)?);
    let mut text = format!("Install guide for {name}\n");
    let commands = guide["commands"]
        .as_array()
        .map(|list| list.iter().filter_map(|line| line.as_str()).collect::<Vec<_>>().join("\n"))
        .unwrap_or_default();
    for (label, value) in [
        ("Docs", guide["docs_url"].as_str().unwrap_or_default()),
        ("How it's used", guide["how_to_use"].as_str().unwrap_or_default()),
        ("Good to know", guide["requirements"].as_str().unwrap_or_default()),
        ("Commands", commands.as_str()),
        ("Note", guide["fetch_note"].as_str().unwrap_or_default()),
    ] {
        if !value.is_empty() {
            text.push_str(&format!("\n{label}:\n{value}\n"));
        }
    }
    text.push_str("\nAsk me before installing anything.\n");
    Ok(text)
}
