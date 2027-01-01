//! Look for shelf tools that are already on this computer, and say how sure
//! that is. Only names are compared: installed programs, commands, and the
//! connectors and plugins an AI app lists. Nothing is run, and nothing leaves
//! the computer. The person confirms the answer before it is saved.

use crate::Tool;
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The names found on this computer, before they are matched to the shelf.
#[derive(Debug, Clone, Default)]
pub struct Seen {
    /// Programs Windows lists as installed, with any version in the name.
    pub apps: Vec<String>,
    /// PATH folders, in order.
    pub path_dirs: Vec<PathBuf>,
    /// What a program file can end with, such as `.EXE`.
    pub extensions: Vec<String>,
    pub connectors: Vec<String>,
    pub plugins: Vec<String>,
}

/// One shelf tool that is, or may be, on this computer.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Finding {
    pub name: String,
    /// False when the person has to answer.
    pub sure: bool,
    /// How it was found, in a few words: "Windows app".
    pub via: String,
    /// For a tool that is not sure: what was found and why it is unclear.
    pub why: String,
    /// What the saved list says: yes, no, or nothing yet.
    pub answer: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq, Eq)]
pub struct PcScan {
    pub found: Vec<Finding>,
    /// Well-known programs on this computer that the shelf does not have.
    pub not_on_shelf: Vec<String>,
}

/// Programs many people have that the shelf may not list yet. Only these are
/// ever named as missing, so a scan does not read out everything installed.
pub(crate) const WELL_KNOWN: [&str; 16] = [
    "Adobe After Effects",
    "Adobe Audition",
    "Adobe Illustrator",
    "Adobe Lightroom",
    "Adobe Lightroom Classic",
    "Adobe Photoshop",
    "Adobe Premiere Pro",
    "CapCut",
    "DaVinci Resolve",
    "Descript",
    "Docker Desktop",
    "OBS Studio",
    "Obsidian",
    "Topaz Photo AI",
    "Topaz Video AI",
    "Unity Hub",
];

/// Shelf tools whose command is also the name of a Python package that has
/// nothing to do with them.
const SAME_NAME_IN_PYTHON: [&str; 1] = ["httpx"];

const NOT_MARK: &str = "# not:";
const FILE_HEADER: &str = "# Tools on this PC. One tool name per line, spelled as on the shelf.";

/// Lowercase words only: "yt-dlp" and "YT DLP" are the same name.
fn plain(name: &str) -> String {
    name.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A program's name without the version Windows adds to it.
fn program_name(name: &str) -> String {
    let text = plain(name);
    let mut words: Vec<&str> = text.split(' ').collect();
    while words.len() > 1 {
        let last = words[words.len() - 1];
        let number = last.trim_start_matches('v').chars().all(|c| c.is_ascii_digit());
        if number || ["version", "x64", "x86", "bit", "user"].contains(&last) {
            words.pop();
        } else {
            break;
        }
    }
    words.join(" ")
}

/// "comfy" and "comfyui", "discord" and "discord.js": the same word with at
/// most two letters more. Short names match too much, so they never count.
fn close_name(program: &str, tool: &str) -> bool {
    let (a, b) = (program.replace(' ', ""), tool.replace(' ', ""));
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    short.len() >= 5 && long.starts_with(&short) && long.len() - short.len() <= 2
}

/// Every command on the PATH and the folder it runs from. The first folder wins.
fn commands(seen: &Seen) -> HashMap<String, PathBuf> {
    let mut found = HashMap::new();
    for dir in &seen.path_dirs {
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        for entry in entries.flatten() {
            let file = entry.file_name().to_string_lossy().to_lowercase();
            let name = if seen.extensions.is_empty() {
                Some(file.as_str())
            } else {
                seen.extensions.iter().find_map(|ext| file.strip_suffix(&ext.to_lowercase()))
            };
            if let Some(name) = name.filter(|name| !name.is_empty()) {
                found.entry(name.to_string()).or_insert_with(|| dir.clone());
            }
        }
    }
    found
}

fn in_python_scripts(dir: &Path) -> bool {
    let parts: Vec<String> = dir.iter().map(|part| part.to_string_lossy().to_lowercase()).collect();
    parts.last().is_some_and(|last| last == "scripts") && parts.iter().any(|part| part.contains("python"))
}

enum Evidence {
    Sure(&'static str),
    Ask(String),
}

fn evidence(tool: &Tool, seen: &Seen, programs: &[(String, &str)], commands: &HashMap<String, PathBuf>) -> Option<Evidence> {
    use Evidence::{Ask, Sure};
    let name = plain(&tool.name);
    let shown = &tool.name;
    let kind = tool.kind.as_str();
    if programs.iter().any(|(program, _)| *program == name) {
        return Some(Sure("Windows app"));
    }
    if !matches!(kind, "skill" | "model") {
        let command = tool.name.to_lowercase().replace(' ', "-");
        if let Some(dir) = commands.get(&command) {
            if !SAME_NAME_IN_PYTHON.contains(&command.as_str()) || !in_python_scripts(dir) {
                return Some(Sure("Command line"));
            }
            return Some(Ask(format!(
                "I found a command named {shown}, but it came with Python. The one on the shelf is a different tool with the same name."
            )));
        }
    }
    let repo = plain(tool.repo.rsplit('/').next().unwrap_or_default());
    let base = name.strip_suffix(" mcp").unwrap_or(&name);
    let same = |other: &String| {
        let other = plain(other);
        other == name || other == repo || (kind == "mcp" && other == base)
    };
    if seen.connectors.iter().any(same) {
        if kind != "app" {
            return Some(Sure("AI connector"));
        }
        return Some(Ask(format!("I found an AI connector for {shown}, but not the app itself.")));
    }
    if seen.plugins.iter().any(same) {
        if matches!(kind, "skill" | "mcp") {
            return Some(Sure("Plugin"));
        }
        return Some(Ask(format!("I found a {shown} plugin for your AI, but not the {shown} app or command.")));
    }
    if kind == "mcp" {
        let (_, program) = programs.iter().find(|(program, _)| program == base)?;
        return Some(Ask(format!("{program} is installed. I can’t tell if the add-on that lets an AI control it is switched on.")));
    }
    let (_, program) = programs.iter().find(|(program, _)| close_name(program, &name))?;
    Some(Ask(format!("I found an app called “{program}”. That may or may not be {shown}.")))
}

/// The saved file's names, and the ones the person said no to.
fn saved_answers(saved: &str) -> (HashSet<String>, HashSet<String>) {
    let (mut yes, mut no) = (HashSet::new(), HashSet::new());
    for line in saved.lines().map(str::trim).filter(|line| !line.is_empty()) {
        if let Some(name) = line.strip_prefix(NOT_MARK) {
            no.insert(name.trim().to_lowercase());
        } else if !line.starts_with('#') {
            yes.insert(line.to_lowercase());
        }
    }
    (yes, no)
}

/// Match the shelf to what was found. `saved` is the person's own file, so a
/// tool they already answered about comes back with that answer.
pub fn scan_pc(tools: &[Tool], seen: &Seen, saved: &str) -> PcScan {
    let programs: Vec<(String, &str)> =
        seen.apps.iter().map(|app| (program_name(app), app.as_str())).collect();
    let commands = commands(seen);
    let (yes, no) = saved_answers(saved);
    let mut found: Vec<Finding> = Vec::new();
    for tool in tools.iter().filter(|tool| !tool.mine) {
        let key = tool.name.to_lowercase();
        let answer = if yes.contains(&key) {
            Some(true)
        } else if no.contains(&key) {
            Some(false)
        } else {
            None
        };
        let (sure, via, why) = match evidence(tool, seen, &programs, &commands) {
            Some(Evidence::Sure(via)) => (true, via, String::new()),
            _ if answer == Some(true) => (true, "Your list", String::new()),
            Some(Evidence::Ask(why)) => (false, "", why),
            None => continue,
        };
        found.push(Finding { name: tool.name.clone(), sure, via: via.into(), why, answer });
    }
    found.sort_by_key(|finding| finding.name.to_lowercase());

    let shelf: HashSet<String> = tools.iter().map(|tool| plain(&tool.name)).collect();
    let not_on_shelf = WELL_KNOWN
        .iter()
        .filter(|app| {
            let name = plain(app);
            programs.iter().any(|(program, _)| *program == name)
                && !shelf.contains(&name)
                && !name.strip_prefix("adobe ").is_some_and(|short| shelf.contains(short))
        })
        .map(|app| app.to_string())
        .collect();
    PcScan { found, not_on_shelf }
}

/// The new text of the person's file. A name in neither list keeps its line,
/// and so does every comment. A no is kept as a comment, so the next scan does
/// not ask again and nothing else that reads the file sees it as a tool.
pub fn save_answers(previous: &str, yes: &[String], no: &[String]) -> String {
    let answered: HashSet<String> = yes.iter().chain(no).map(|name| name.to_lowercase()).collect();
    let mut kept: Vec<String> = Vec::new();
    let mut nos: Vec<String> = no.to_vec();
    for line in previous.lines() {
        let text = line.trim();
        if let Some(name) = text.strip_prefix(NOT_MARK).map(str::trim) {
            if !answered.contains(&name.to_lowercase()) {
                nos.push(name.to_string());
            }
        } else if !answered.contains(&text.to_lowercase()) {
            kept.push(line.to_string());
        }
    }
    if previous.trim().is_empty() {
        kept = vec![FILE_HEADER.to_string()];
    }
    let mut yes = yes.to_vec();
    for names in [&mut yes, &mut nos] {
        names.sort_by_key(|name| name.to_lowercase());
        names.dedup();
    }
    kept.extend(yes);
    kept.extend(nos.iter().map(|name| format!("{NOT_MARK} {name}")));
    kept.join("\n") + "\n"
}

/// Save the answers to the person's file and keep the old one beside it. A file
/// that is there but cannot be read is left alone.
pub fn save_file(path: &Path, yes: &[String], no: &[String]) -> Result<(), String> {
    let refused = |err: std::io::Error| format!("{}: {err}", path.display());
    let before = match std::fs::read_to_string(path) {
        Ok(text) => {
            std::fs::write(path.with_extension("txt.bak"), &text).map_err(refused)?;
            text
        }
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(err) => return Err(refused(err)),
    };
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(refused)?;
    }
    std::fs::write(path, save_answers(&before, yes, no)).map_err(refused)
}

fn read_json(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

fn keys_of(file: &Value, field: &str) -> Vec<String> {
    file[field].as_object().map(|map| map.keys().cloned().collect()).unwrap_or_default()
}

fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names.dedup();
    names
}

/// The names of the MCP servers Claude Code, Claude Desktop, Cursor and Codex
/// are set up with. Only the names are read out, never a command or a key.
pub fn connector_names(home: &Path, desktop_dirs: &[PathBuf]) -> Vec<String> {
    let mut files = vec![home.join(".claude.json"), home.join(".cursor").join("mcp.json")];
    files.extend(desktop_dirs.iter().map(|dir| dir.join("claude_desktop_config.json")));
    let mut names: Vec<String> =
        files.iter().filter_map(|path| read_json(path)).flat_map(|file| keys_of(&file, "mcpServers")).collect();
    let codex = std::fs::read_to_string(home.join(".codex").join("config.toml")).unwrap_or_default();
    for line in codex.lines() {
        let Some(rest) = line.trim().strip_prefix("[mcp_servers.") else { continue };
        let name = match rest.strip_prefix('"') {
            Some(quoted) => quoted.split('"').next(),
            None => rest.split(['.', ']']).next(),
        };
        names.extend(name.filter(|name| !name.is_empty()).map(str::to_string));
    }
    sorted(names)
}

/// The Claude Code plugins that are installed, without their marketplace.
pub fn plugin_names(home: &Path) -> Vec<String> {
    let file = read_json(&home.join(".claude").join("plugins").join("installed_plugins.json"));
    let names = file.map(|file| keys_of(&file, "plugins")).unwrap_or_default();
    sorted(names.iter().filter_map(|name| name.split('@').next()).map(str::to_string).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mark_on_pc;

    fn tool(name: &str, kind: &str) -> Tool {
        Tool { name: name.into(), kind: kind.into(), ..Tool::default() }
    }

    fn apps(names: &[&str]) -> Seen {
        Seen {
            apps: names.iter().map(|name| name.to_string()).collect(),
            extensions: vec![".EXE".into(), ".CMD".into()],
            ..Seen::default()
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("toolshelf-pc-scan-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn one(tools: &[Tool], seen: &Seen, name: &str) -> Option<Finding> {
        scan_pc(tools, seen, "").found.into_iter().find(|finding| finding.name == name)
    }

    #[test]
    fn an_installed_program_is_sure_whatever_version_its_name_carries() {
        let tools = [tool("Ollama", "app"), tool("Wireshark", "app"), tool("yt-dlp", "tool"), tool("GIMP", "app")];
        let seen = apps(&["Ollama version 0.40.15", "Wireshark 4.6.9 x64", "yt-dlp"]);
        for name in ["Ollama", "Wireshark", "yt-dlp"] {
            let found = one(&tools, &seen, name).unwrap_or_else(|| panic!("{name} not found"));
            assert!(found.sure, "{found:?}");
            assert_eq!(found.via, "Windows app");
        }
        assert_eq!(one(&tools, &seen, "GIMP"), None);
    }

    #[test]
    fn a_program_with_a_close_name_is_asked_about_not_assumed() {
        let tools = [tool("ComfyUI", "app"), tool("discord.js", "library")];
        let seen = apps(&["Comfy 1.4.0", "Discord"]);
        let comfy = one(&tools, &seen, "ComfyUI").unwrap();
        assert!(!comfy.sure);
        assert_eq!(comfy.why, "I found an app called “Comfy 1.4.0”. That may or may not be ComfyUI.");
        assert!(!one(&tools, &seen, "discord.js").unwrap().sure);
    }

    #[test]
    fn a_short_or_unrelated_name_is_not_a_close_name() {
        let tools = [tool("Gitleaks", "tool"), tool("Notion MCP Server Kit", "tool"), tool("OBS Ninja", "app")];
        let seen = apps(&["Git", "Notepad++", "OBS Studio"]);
        assert_eq!(scan_pc(&tools, &seen, "").found, vec![]);
    }

    #[test]
    fn a_command_on_the_path_is_sure_but_never_for_a_skill_or_a_model() {
        let dir = temp("path");
        for file in ["code-review-graph.exe", "hermes.CMD", "notes.txt"] {
            std::fs::write(dir.join(file), "").unwrap();
        }
        let seen = Seen { path_dirs: vec![dir], ..apps(&[]) };
        let tools = [tool("Code Review Graph", "tool"), tool("Hermes", "model"), tool("notes", "tool")];
        let found = scan_pc(&tools, &seen, "").found;
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!((found[0].name.as_str(), found[0].sure, found[0].via.as_str()), ("Code Review Graph", true, "Command line"));
    }

    #[test]
    fn a_python_package_with_the_same_command_name_is_asked_about() {
        let root = temp("clash");
        let scripts = root.join("Python314").join("Scripts");
        let go = root.join("go").join("bin");
        for dir in [&scripts, &go] {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join("httpx.exe"), "").unwrap();
        }
        let tools = [tool("httpx", "tool")];
        let python = one(&tools, &Seen { path_dirs: vec![scripts], ..apps(&[]) }, "httpx").unwrap();
        assert!(!python.sure);
        assert!(python.why.contains("Python"), "{}", python.why);
        assert!(one(&tools, &Seen { path_dirs: vec![go], ..apps(&[]) }, "httpx").unwrap().sure);
    }

    #[test]
    fn connectors_and_plugins_match_by_name_or_by_repo() {
        let mut playwright = tool("Playwright MCP", "mcp");
        playwright.repo = "microsoft/playwright-mcp".into();
        let mut memory = tool("Claude-Mem", "skill");
        memory.repo = "thedotmack/claude-mem".into();
        let tools = [playwright, tool("DaVinci Resolve MCP", "mcp"), memory];
        let seen = Seen {
            connectors: vec!["playwright".into(), "davinci_resolve".into()],
            plugins: vec!["claude-mem".into()],
            ..apps(&[])
        };
        let found = scan_pc(&tools, &seen, "").found;
        let facts: Vec<_> = found.iter().map(|f| (f.name.as_str(), f.sure, f.via.as_str())).collect();
        assert_eq!(facts, [
            ("Claude-Mem", true, "Plugin"),
            ("DaVinci Resolve MCP", true, "AI connector"),
            ("Playwright MCP", true, "AI connector"),
        ]);
    }

    #[test]
    fn a_plugin_for_an_app_does_not_prove_the_app() {
        let seen = Seen { plugins: vec!["figma".into()], ..apps(&[]) };
        let figma = one(&[tool("Figma", "app")], &seen, "Figma").unwrap();
        assert!(!figma.sure);
        assert!(figma.why.contains("plugin") && figma.why.contains("app"), "{}", figma.why);
    }

    #[test]
    fn an_app_does_not_prove_its_connector() {
        let blender = one(&[tool("Blender MCP", "mcp")], &apps(&["Blender"]), "Blender MCP").unwrap();
        assert!(!blender.sure);
        assert!(blender.why.starts_with("Blender is installed."), "{}", blender.why);
    }

    #[test]
    fn the_saved_list_comes_back_with_its_answers() {
        let tools = [tool("Strata", "app"), tool("Blender", "app"), tool("httpx", "tool"), tool("Discord", "app")];
        let found = scan_pc(&tools, &apps(&["Blender", "Discord"]), "# mine\nstrata\n# not: Discord\n").found;
        let strata = found.iter().find(|f| f.name == "Strata").unwrap();
        assert_eq!((strata.sure, strata.via.as_str(), strata.answer), (true, "Your list", Some(true)));
        assert_eq!(found.iter().find(|f| f.name == "Discord").unwrap().answer, Some(false));
        assert_eq!(found.iter().find(|f| f.name == "Blender").unwrap().answer, None);
        assert_eq!(found.len(), 3);
    }

    #[test]
    fn a_persons_own_skills_are_left_to_my_skills() {
        let mut own = tool("Blender", "skill");
        own.mine = true;
        assert_eq!(scan_pc(&[own], &apps(&["Blender"]), "Blender").found, vec![]);
    }

    #[test]
    fn well_known_apps_the_shelf_lacks_are_named_once() {
        let seen = apps(&[
            "Adobe Photoshop 2026", "DaVinci Resolve", "DaVinci Resolve Control Panels", "Descript 2.20.0", "Some Driver 3.1",
        ]);
        assert_eq!(scan_pc(&[], &seen, "").not_on_shelf, ["Adobe Photoshop", "DaVinci Resolve", "Descript"]);
        assert_eq!(scan_pc(&[tool("Descript", "app"), tool("Photoshop", "app")], &seen, "").not_on_shelf, ["DaVinci Resolve"]);
    }

    #[test]
    fn saving_keeps_comments_and_names_it_was_not_asked_about() {
        let before = "# Tools on this PC.\nStrata\nQwen4-35B Mine\nBlender\n# not: Figma\n";
        let yes = ["Figma".to_string(), "Strata".into(), "Ollama".into()];
        let no = ["Blender".to_string(), "httpx".into()];
        let after = save_answers(before, &yes, &no);
        assert_eq!(after, "# Tools on this PC.\nQwen4-35B Mine\nFigma\nOllama\nStrata\n# not: Blender\n# not: httpx\n");
        assert_eq!(save_answers(&after, &yes, &no), after, "saving twice changes nothing");

        let mut tools = [tool("Figma", "app"), tool("Blender", "app"), tool("httpx", "tool")];
        mark_on_pc(&mut tools, &after);
        assert_eq!(tools.map(|t| t.on_pc), [true, false, false], "a no never marks a tool");
    }

    #[test]
    fn a_first_save_explains_the_file() {
        let text = save_answers("", &["Ollama".into()], &[]);
        assert!(text.starts_with('#') && text.ends_with("\nOllama\n"), "{text}");
    }

    #[test]
    fn connector_and_plugin_names_come_from_the_ai_apps_own_files() {
        let home = temp("home");
        let desktop = home.join("desktop");
        for dir in [home.join(".codex"), home.join(".cursor"), home.join(".claude").join("plugins"), desktop.clone()] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(home.join(".claude.json"), "\u{feff}{\"mcpServers\":{\"windows-mcp\":{}}}").unwrap();
        std::fs::write(home.join(".cursor").join("mcp.json"), r#"{"mcpServers":{"linear":{}}}"#).unwrap();
        std::fs::write(
            home.join(".codex").join("config.toml"),
            "model = \"x\"\n[mcp_servers.davinci_resolve]\ncommand = \"a\"\n[mcp_servers.davinci_resolve.env]\nKEY = \"b\"\n[mcp_servers.\"my server\"]\n",
        ).unwrap();
        std::fs::write(desktop.join("claude_desktop_config.json"), r#"{"mcpServers":{"rea":{},"windows-mcp":{}}}"#).unwrap();
        std::fs::write(
            home.join(".claude").join("plugins").join("installed_plugins.json"),
            r#"{"version":2,"plugins":{"claude-mem@thedotmack":[],"figma@official":[]}}"#,
        ).unwrap();

        assert_eq!(connector_names(&home, &[desktop.clone()]), ["davinci_resolve", "linear", "my server", "rea", "windows-mcp"]);
        assert_eq!(plugin_names(&home), ["claude-mem", "figma"]);

        std::fs::write(home.join(".claude.json"), "not json").unwrap();
        assert!(connector_names(&home, &[desktop]).contains(&"rea".to_string()), "one broken file does not stop the rest");
        assert_eq!(plugin_names(Path::new("no-such-folder")), Vec::<String>::new());
    }

    #[test]
    fn saving_keeps_a_copy_of_the_old_file_and_never_replaces_one_it_cannot_read() {
        let dir = temp("save");
        let path = dir.join("new").join("on-this-pc.txt");
        save_file(&path, &["Ollama".into()], &[]).unwrap();
        let first = std::fs::read_to_string(&path).unwrap();
        assert!(first.contains("\nOllama\n"), "{first}");

        save_file(&path, &[], &["Ollama".into()]).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().contains("# not: Ollama"));
        assert_eq!(std::fs::read_to_string(path.with_extension("txt.bak")).unwrap(), first);

        let odd = [0xff, 0xfe, b'S', 0];
        std::fs::write(&path, odd).unwrap();
        assert!(save_file(&path, &["Ollama".into()], &[]).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), odd);
    }
}
