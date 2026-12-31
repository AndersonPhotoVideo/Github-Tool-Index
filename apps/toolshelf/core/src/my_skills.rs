//! A person's own skills folders, read as one more layer on the shelf.
//!
//! The shared list is checked and public. The folders a person points Tool
//! Shelf at are private: the choice is saved in their own `my-skills.json`,
//! the skills are read from disk each time, and none of it is ever written to
//! `tools.jsonl`. A skill that is also on the shared list keeps the checked
//! entry and is only marked as theirs.

use crate::{cache_dir, Tool};
use std::path::{Path, PathBuf};

/// One skill found on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalSkill {
    /// `name` from the frontmatter, or the folder's name when there is none.
    pub name: String,
    /// `description` from the frontmatter, or the first plain paragraph.
    pub description: String,
    /// The skill's own folder, the one that holds SKILL.md.
    pub folder: PathBuf,
}

impl LocalSkill {
    /// The skill folder's own name, which may differ from `name`.
    pub fn folder_name(&self) -> String {
        self.folder
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default()
    }
}

/// The router's rule for comparing names: lowercase, letters and digits, one
/// dash between the rest.
pub fn slug(name: &str) -> String {
    let joined = |keep: &dyn Fn(char) -> bool| {
        name.to_lowercase()
            .chars()
            .map(|c| if keep(c) { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-")
    };
    // Letters and digits of any script, so a name in Chinese, Greek or
    // Cyrillic keeps its letters.
    let letters = joined(&|c| c.is_alphanumeric());
    if !letters.is_empty() {
        return letters;
    }
    // A name with no letters at all (an emoji, a symbol) keeps itself, so two
    // different such names never collapse into the same empty key.
    joined(&|c| !c.is_whitespace() && c != '-')
}

/// Where the chosen folders are kept. It is never uploaded.
pub fn my_skills_path() -> PathBuf {
    cache_dir().join("my-skills.json")
}

/// A folder as a comparable string: one kind of slash, no trailing slash, and
/// no difference in letter case on Windows.
pub fn path_key(path: &Path) -> String {
    let mut text = path.to_string_lossy().to_string();
    if cfg!(windows) {
        text = text.replace('\\', "/").to_lowercase();
    }
    while text.len() > 1 && text.ends_with('/') {
        text.pop();
    }
    text
}

/// The folders in a `my-skills.json` text. A bad or empty text means none.
pub fn read_folders(text: &str) -> Vec<PathBuf> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text.trim().trim_start_matches('\u{feff}'))
    else {
        return Vec::new();
    };
    value
        .get("folders")
        .and_then(|folders| folders.as_array())
        .map(|folders| {
            folders
                .iter()
                .filter_map(|folder| folder.as_str())
                .map(str::trim)
                .filter(|folder| !folder.is_empty())
                .map(PathBuf::from)
                .collect()
        })
        .unwrap_or_default()
}

fn folders_text(folders: &[PathBuf]) -> String {
    let list: Vec<String> = folders
        .iter()
        .map(|folder| folder.to_string_lossy().to_string())
        .collect();
    let mut text = serde_json::to_string_pretty(&serde_json::json!({ "folders": list }))
        .unwrap_or_else(|_| "{\"folders\":[]}".into());
    text.push('\n');
    text
}

/// The file text with one more folder. A folder already in it is not added twice.
pub fn add_folder(text: &str, path: &Path) -> String {
    let mut folders = read_folders(text);
    if !folders.iter().any(|have| path_key(have) == path_key(path)) {
        folders.push(path.to_path_buf());
    }
    folders_text(&folders)
}

/// The file text without one folder.
pub fn remove_folder(text: &str, path: &Path) -> String {
    let folders: Vec<PathBuf> = read_folders(text)
        .into_iter()
        .filter(|have| path_key(have) != path_key(path))
        .collect();
    folders_text(&folders)
}

/// The folders to read: `TOOLSHELF_SKILLS_DIR` first when it is set and not
/// blank, then the saved ones, each once.
pub fn configured_folders(env: Option<&str>, file_text: &str) -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    let from_env = env.map(str::trim).filter(|dir| !dir.is_empty()).map(PathBuf::from);
    for folder in from_env.into_iter().chain(read_folders(file_text)) {
        if !folders.iter().any(|have| path_key(have) == path_key(&folder)) {
            folders.push(folder);
        }
    }
    folders
}

/// The lines under one key that are part of its value: indented or blank.
fn continuation<'a>(lines: &[&'a str], from: usize) -> Vec<&'a str> {
    let mut rest: Vec<&str> = Vec::new();
    for line in &lines[from..] {
        if line.trim().is_empty() || line.starts_with(' ') || line.starts_with('\t') {
            rest.push(line);
        } else {
            break;
        }
    }
    while rest.last().is_some_and(|line| line.trim().is_empty()) {
        rest.pop();
    }
    rest
}

/// How many space characters of any kind a line starts with.
fn leading_spaces(line: &str) -> usize {
    line.chars().take_while(|c| c.is_whitespace()).count()
}

/// The line without its first `count` space characters. It steps one whole
/// character at a time, so a wide space (non-breaking, full-width) is never
/// cut in the middle.
fn without_indent(line: &str, count: usize) -> &str {
    let mut rest = line;
    for _ in 0..count {
        match rest.chars().next() {
            Some(c) if c.is_whitespace() => rest = &rest[c.len_utf8()..],
            _ => break,
        }
    }
    rest
}

/// A `>` (folded) or `|` (literal) block: the lines without their common indent.
fn block_value(folded: bool, rest: &[&str]) -> String {
    let indent = rest
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| leading_spaces(line))
        .min()
        .unwrap_or(0);
    let lines: Vec<&str> = rest
        .iter()
        .map(|line| without_indent(line, indent).trim_end())
        .collect();
    if !folded {
        return lines.join("\n").trim().to_string();
    }
    let mut paragraphs: Vec<Vec<&str>> = vec![Vec::new()];
    for line in lines {
        if line.is_empty() {
            if paragraphs.last().is_some_and(|last| !last.is_empty()) {
                paragraphs.push(Vec::new());
            }
        } else {
            paragraphs.last_mut().unwrap().push(line);
        }
    }
    paragraphs
        .iter()
        .filter(|lines| !lines.is_empty())
        .map(|lines| lines.join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A plain or quoted value, which may wrap onto indented lines.
fn plain_value(first: &str, rest: &[&str]) -> String {
    let joined = std::iter::once(first.trim())
        .chain(rest.iter().map(|line| line.trim()))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    let bytes = joined.as_bytes();
    if joined.len() >= 2 && bytes[0] == b'"' && bytes[joined.len() - 1] == b'"' {
        let mut out = String::new();
        let mut chars = joined[1..joined.len() - 1].chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        }
        return out;
    }
    if joined.len() >= 2 && bytes[0] == b'\'' && bytes[joined.len() - 1] == b'\'' {
        return joined[1..joined.len() - 1].replace("''", "'");
    }
    joined
}

/// `name` and `description` from the lines between the two `---` marks.
fn header_fields(lines: &[&str]) -> (String, String) {
    let (mut name, mut description) = (String::new(), String::new());
    for (at, line) in lines.iter().enumerate() {
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_lowercase();
        if key != "name" && key != "description" {
            continue;
        }
        let value = value.trim();
        let rest = continuation(lines, at + 1);
        let text = if value.starts_with('>') || value.starts_with('|') {
            block_value(value.starts_with('>'), &rest)
        } else {
            plain_value(value, &rest)
        };
        if key == "name" {
            name = text;
        } else {
            description = text;
        }
    }
    (name, description)
}

/// The first paragraph of a body that is not a heading, on one line.
fn first_paragraph(body: &[&str]) -> String {
    let mut paragraph: Vec<&str> = Vec::new();
    for line in body.iter().map(|line| line.trim()).chain(std::iter::once("")) {
        if line.is_empty() {
            if !paragraph.is_empty() && !paragraph[0].starts_with('#') && !paragraph[0].starts_with("```") {
                return paragraph.join(" ");
            }
            paragraph.clear();
        } else {
            paragraph.push(line);
        }
    }
    String::new()
}

/// What the frontmatter and body of one SKILL.md say: `(name, description)`.
/// `folder_name` is the fallback name. Handles a BOM, Windows line ends, quoted
/// values and folded or literal blocks; no YAML crate is needed for this.
pub fn read_skill_text(text: &str, folder_name: &str) -> (String, String) {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = text.lines().collect();
    let (mut name, mut description) = (String::new(), String::new());
    let mut body_from = 0;
    if lines.first().is_some_and(|line| line.trim_end() == "---") {
        if let Some(close) = lines.iter().skip(1).position(|line| line.trim_end() == "---") {
            let close = close + 1;
            (name, description) = header_fields(&lines[1..close]);
            body_from = close + 1;
        }
    }
    let name = name.trim().to_string();
    // A name that leaves nothing to compare by (blank, or only dashes) is no
    // name: the folder's name is used.
    let name = if slug(&name).is_empty() { folder_name.to_string() } else { name };
    let description = description.trim().to_string();
    let description = if description.is_empty() {
        first_paragraph(&lines[body_from.min(lines.len())..])
    } else {
        description
    };
    (name, description)
}

/// Folders a scan never goes into.
fn skipped(name: &str) -> bool {
    name.starts_with('.') || name.eq_ignore_ascii_case("node_modules") || name.eq_ignore_ascii_case("target")
}

/// True for a symlink or, on Windows, a junction or any other reparse point.
pub(crate) fn is_link(entry: &std::fs::DirEntry) -> bool {
    let Ok(kind) = entry.file_type() else {
        return true;
    };
    if kind.is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if let Ok(meta) = entry.metadata() {
            return meta.file_attributes() & 0x400 != 0;
        }
    }
    false
}

/// The SKILL.md in a folder, in any letter case.
pub fn skill_file(dir: &Path) -> Option<PathBuf> {
    let mut found: Option<PathBuf> = None;
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.eq_ignore_ascii_case("skill.md") || is_link(&entry) {
            continue;
        }
        if !entry.file_type().map(|kind| kind.is_file()).unwrap_or(false) {
            continue;
        }
        if name == "SKILL.md" {
            return Some(entry.path());
        }
        found.get_or_insert(entry.path());
    }
    found
}

/// The files in a skill folder as paths relative to it, written with `/`,
/// sorted, at most `max`. `.git` and `node_modules` are skipped and links are
/// not followed.
pub fn skill_files(dir: &Path, max: usize) -> Vec<String> {
    fn collect(root: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if is_link(&entry) || name == ".git" || name.eq_ignore_ascii_case("node_modules") {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                collect(root, &entry.path(), out);
            } else if kind.is_file() {
                if let Ok(rel) = entry.path().strip_prefix(root) {
                    out.push(rel.to_string_lossy().replace('\\', "/"));
                }
            }
        }
    }
    let mut files = Vec::new();
    collect(dir, dir, &mut files);
    files.sort();
    files.truncate(max);
    files
}

/// The start of a SKILL.md. The name and description come first, so a long
/// file is not read whole.
fn read_head(path: &Path) -> Option<String> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path).ok()?.take(32 * 1024).read_to_end(&mut bytes).ok()?;
    Some(String::from_utf8_lossy(&bytes).to_string())
}

fn walk(dir: &Path, level: usize, out: &mut Vec<LocalSkill>) {
    if let Some(file) = skill_file(dir) {
        let folder_name = dir
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        let text = read_head(&file).unwrap_or_default();
        let (name, description) = read_skill_text(&text, &folder_name);
        out.push(LocalSkill {
            name,
            description,
            folder: dir.to_path_buf(),
        });
        return;
    }
    if level >= 2 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
        if !is_dir || is_link(&entry) || skipped(&name) {
            continue;
        }
        walk(&entry.path(), level + 1, out);
    }
}

/// Every skill under `folder`, sorted by name. A folder that holds a SKILL.md
/// is one skill and is not searched deeper. Otherwise its subfolders are
/// searched, two levels down at most. Links are not followed.
pub fn scan(folder: &Path) -> Vec<LocalSkill> {
    let mut found = Vec::new();
    walk(folder, 0, &mut found);
    found.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.folder.cmp(&b.folder))
    });
    found
}

/// The description cut to about 200 characters on a word boundary.
fn short(description: &str) -> String {
    let flat = description.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= 200 {
        return flat;
    }
    let mut cut: String = flat.chars().take(200).collect();
    if !flat.chars().nth(200).is_some_and(char::is_whitespace) {
        if let Some(space) = cut.rfind(' ') {
            cut.truncate(space);
        }
    }
    format!("{}…", cut.trim_end())
}

/// The shelf entry for one own skill. It is personal: `mine` and `local_path`
/// are set, and it is never written to the shared list.
pub fn skill_tool(skill: &LocalSkill) -> Tool {
    let fallback = "A skill from your own skills folder.";
    let description = if skill.description.trim().is_empty() {
        fallback.to_string()
    } else {
        skill.description.trim().to_string()
    };
    let keywords: Vec<String> = skill
        .name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    Tool {
        name: skill.name.clone(),
        repo: String::new(),
        shelf: None,
        category: Some("My skills".into()),
        summary: short(&description),
        description,
        how_used: "Call read_skill with this name to load it from your own skills folder.".into(),
        keywords,
        kind: "skill".into(),
        topics: vec!["skills".into()],
        content_status: "partial".into(),
        on_pc: true,
        unchecked: false,
        cost: "free".into(),
        cost_note: "Your own skill, on this computer.".into(),
        mine: true,
        local_path: skill.folder.to_string_lossy().to_string(),
        ..Tool::default()
    }
}

/// The mark added to an own skill's name when the shelf already has a tool,
/// app, connector, model or library with that name. It keeps both entries
/// reachable by name.
const YOUR_SKILL: &str = " (your skill)";

/// Put own skills on the shelf. A shelf entry of kind "skill" with the same
/// name keeps its checked text and is only marked as the person's own. When
/// the same name belongs to anything else (an app, a tool, a connector, a model
/// or a library), that entry is left exactly as it was and the skill is added as
/// its own entry named "<name> (your skill)", so no two entries share a name.
/// Two own skills with one name keep the first.
pub fn merge_my_skills(tools: &mut Vec<Tool>, skills: &[LocalSkill]) {
    let mut skill_at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut taken: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (index, tool) in tools.iter().enumerate() {
        let key = slug(&tool.name);
        if tool.kind == "skill" {
            skill_at.entry(key.clone()).or_insert(index);
        }
        taken.insert(key);
    }
    let mut own: std::collections::HashSet<String> = std::collections::HashSet::new();
    for skill in skills {
        let key = slug(&skill.name);
        // A skill is never dropped for its name: when even the folder name
        // is only dashes, the name itself is the key.
        let key = if key.is_empty() { skill.name.trim().to_lowercase() } else { key };
        if key.is_empty() || !own.insert(key.clone()) {
            continue;
        }
        if let Some(index) = skill_at.get(&key).copied() {
            let tool = &mut tools[index];
            tool.mine = true;
            tool.on_pc = true;
            tool.local_path = skill.folder.to_string_lossy().to_string();
            continue;
        }
        let mut entry = skill_tool(skill);
        if taken.contains(&key) {
            let base = format!("{}{YOUR_SKILL}", skill.name.trim());
            let mut name = base.clone();
            let mut extra = 1;
            while taken.contains(&slug(&name)) {
                extra += 1;
                name = format!("{base} {extra}");
            }
            entry.name = name;
        }
        taken.insert(slug(&entry.name));
        skill_at.insert(slug(&entry.name), tools.len());
        tools.push(entry);
    }
}

/// Scan every configured folder, in order: the env one, then the saved ones.
pub fn load_my_skills_from(env: Option<&str>, file_text: &str) -> Vec<LocalSkill> {
    configured_folders(env, file_text)
        .iter()
        .flat_map(|folder| scan(folder))
        .collect()
}

/// Scan this person's folders: the env one and the saved ones.
pub fn load_my_skills() -> Vec<LocalSkill> {
    let env = std::env::var("TOOLSHELF_SKILLS_DIR").ok();
    let file = std::fs::read_to_string(my_skills_path()).unwrap_or_default();
    load_my_skills_from(env.as_deref(), &file)
}

/// Merge this person's own skills into `tools`. A fresh install with no
/// folder set changes nothing.
pub fn apply_my_skills(tools: &mut Vec<Tool>) {
    merge_my_skills(tools, &load_my_skills());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    /// A temp folder that goes away when the test ends. Tests never touch the
    /// real ToolShelf folder or a real skills folder.
    struct Tmp(PathBuf);

    impl Tmp {
        fn new() -> Self {
            let n = COUNTER.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!(
                "toolshelf-myskills-{}-{n}",
                std::process::id()
            ));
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

    #[test]
    fn a_skill_named_without_plain_letters_is_still_listed() {
        // Names in other scripts keep their letters; a name that is only a
        // symbol keeps itself, so it never collapses to nothing.
        assert_eq!(slug("Blender Workflow!"), "blender-workflow");
        assert_eq!(slug("写作助手"), "写作助手");
        assert_eq!(slug("Café Menu"), "café-menu");
        assert_eq!(slug("🚀"), "🚀");
        assert_eq!(slug("🚀 🎨"), "🚀-🎨");
        assert_eq!(slug("   "), "");

        let shelf = Tmp::new();
        shelf.skill("writing-helper", "---\nname: 写作助手\ndescription: Helps with writing.\n---\n");
        shelf.skill("rocket", "---\nname: 🚀\ndescription: Launch things.\n---\n");
        shelf.skill("paint", "---\nname: 🎨\ndescription: Paint things.\n---\n");
        shelf.skill("plain", "---\nname: plain\ndescription: Plain.\n---\n");
        let skills = scan(shelf.path());
        assert_eq!(skills.len(), 4);
        let mut tools: Vec<Tool> = Vec::new();
        merge_my_skills(&mut tools, &skills);
        let mut names: Vec<String> = tools.iter().map(|tool| tool.name.clone()).collect();
        names.sort();
        assert_eq!(names, vec!["plain", "写作助手", "🎨", "🚀"]);
    }

    #[test]
    fn a_name_of_only_dashes_falls_back_to_the_folder_and_is_never_dropped() {
        // A dash-only name gives no key to compare by, so the folder name is used.
        let (name, _) = read_skill_text("---\nname: \"- -\"\ndescription: d\n---\n", "only-dashes");
        assert_eq!(name, "only-dashes");

        let shelf = Tmp::new();
        shelf.skill("only-dashes", "---\nname: \"- -\"\ndescription: Dashes.\n---\n");
        // Even a folder whose own name is only dashes is still listed.
        shelf.skill("--", "---\nname: \"---\"\ndescription: More dashes.\n---\n");
        let skills = scan(shelf.path());
        assert_eq!(skills.len(), 2);
        let mut tools: Vec<Tool> = Vec::new();
        merge_my_skills(&mut tools, &skills);
        let mut names: Vec<String> = tools.iter().map(|tool| tool.name.clone()).collect();
        names.sort();
        assert_eq!(names, vec!["--", "only-dashes"]);
    }

    #[test]
    fn an_odd_space_after_the_indent_does_not_crash_the_reader() {
        // A non-breaking space is 2 bytes and a full-width space is 3, so
        // cutting the indent by byte count lands inside the character.
        let folded = "---\nname: wrap\ndescription: >\n  First line\n \u{a0}second line\n---\nbody\n";
        let (name, description) = read_skill_text(folded, "nbsp-skill");
        assert_eq!(name, "wrap");
        assert_eq!(description, "First line second line");

        let literal = "---\nname: wide\ndescription: |\n  First line\n \u{3000}second line\n \u{a0}\n---\n";
        let (name, description) = read_skill_text(literal, "wide-skill");
        assert_eq!(name, "wide");
        assert_eq!(description, "First line\nsecond line");
    }

    fn named(skills: &[LocalSkill]) -> Vec<String> {
        skills.iter().map(|skill| skill.name.clone()).collect()
    }

    fn sk(name: &str, description: &str, folder: &Path) -> LocalSkill {
        LocalSkill {
            name: name.into(),
            description: description.into(),
            folder: folder.to_path_buf(),
        }
    }

    fn shelf_tool(name: &str) -> Tool {
        serde_json::from_value(serde_json::json!({
            "name": name, "repo": "example/shelf", "summary": "checked entry",
            "kind": "tool", "topics": ["coding"], "category": "Coding",
        }))
        .unwrap()
    }

    #[test]
    fn the_shared_list_never_sets_the_personal_fields() {
        let listed = include_str!("../../../../tools.jsonl");
        let mut lines = 0;
        for line in listed.lines().filter(|line| !line.trim().is_empty()) {
            let tool: Tool = serde_json::from_str(line.trim().trim_start_matches('\u{feff}'))
                .expect("a line of tools.jsonl parses");
            assert!(!tool.mine, "{} is marked mine", tool.name);
            assert!(tool.local_path.is_empty(), "{} has a local path", tool.name);
            lines += 1;
        }
        assert!(lines > 100, "{lines}");
        assert!(!listed.contains("\"mine\""), "the shared list names the field");
        assert!(!listed.contains("local_path"), "the shared list names the field");
    }

    #[test]
    fn the_saved_folders_sit_in_the_persons_own_folder() {
        assert_eq!(my_skills_path(), cache_dir().join("my-skills.json"));
    }

    #[test]
    fn a_flat_shelf_of_skills_is_listed_by_name() {
        let tmp = Tmp::new();
        tmp.skill("zeta", "---\nname: zeta\ndescription: Last one\n---\n# Zeta\n");
        tmp.skill("alpha", "---\nname: alpha\ndescription: First one\n---\n# Alpha\n");
        tmp.skill("Mid", "# Mid\n\nA middle skill.\n");
        let found = scan(tmp.path());
        assert_eq!(named(&found), ["alpha", "Mid", "zeta"]);
        assert_eq!(found[0].description, "First one");
        assert_eq!(found[0].folder, tmp.path().join("alpha"));
        assert_eq!(found[0].folder_name(), "alpha");
    }

    #[test]
    fn a_folder_that_is_itself_one_skill_is_one_skill_and_not_searched_deeper() {
        let tmp = Tmp::new();
        tmp.skill("", "---\nname: whole\ndescription: The folder itself\n---\n");
        tmp.skill("inner", "---\nname: inner\ndescription: Inside a skill\n---\n");
        let found = scan(tmp.path());
        assert_eq!(named(&found), ["whole"]);
        assert_eq!(found[0].folder, tmp.path());
    }

    #[test]
    fn skills_two_levels_down_are_found_and_three_levels_are_not() {
        let tmp = Tmp::new();
        tmp.skill("group/deep-skill", "---\nname: deep-skill\n---\n");
        tmp.skill("group/more/too-deep", "---\nname: too-deep\n---\n");
        tmp.skill("top", "---\nname: top\n---\n");
        assert_eq!(named(&scan(tmp.path())), ["deep-skill", "top"]);
    }

    #[test]
    fn a_skill_folder_is_not_searched_for_more_skills() {
        let tmp = Tmp::new();
        tmp.skill("outer", "---\nname: outer\n---\n");
        tmp.skill("outer/examples/sample", "---\nname: sample\n---\n");
        assert_eq!(named(&scan(tmp.path())), ["outer"]);
    }

    #[test]
    fn hidden_node_modules_and_target_folders_are_skipped() {
        let tmp = Tmp::new();
        tmp.skill(".hidden", "---\nname: hidden\n---\n");
        tmp.skill("node_modules/pkg", "---\nname: pkg\n---\n");
        tmp.skill("target", "---\nname: target-skill\n---\n");
        tmp.skill("group/.git/x", "---\nname: git-skill\n---\n");
        tmp.skill("visible", "---\nname: visible\n---\n");
        assert_eq!(named(&scan(tmp.path())), ["visible"]);
    }

    #[test]
    fn skill_md_is_found_in_any_letter_case() {
        let tmp = Tmp::new();
        let dir = tmp.path().join("lower");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("skill.md"), "---\nname: lower\n---\n").unwrap();
        assert_eq!(named(&scan(tmp.path())), ["lower"]);
    }

    #[test]
    fn an_empty_folder_and_a_missing_folder_hold_no_skills() {
        let tmp = Tmp::new();
        assert!(scan(tmp.path()).is_empty());
        assert!(scan(&tmp.path().join("not-there")).is_empty());
        std::fs::write(tmp.path().join("README.md"), "# Not a skill folder").unwrap();
        assert!(scan(tmp.path()).is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn a_junction_is_not_followed() {
        let tmp = Tmp::new();
        let outside = Tmp::new();
        outside.skill("secret", "---\nname: secret\n---\n");
        tmp.skill("real", "---\nname: real\n---\n");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(tmp.path().join("linked"))
            .arg(outside.path())
            .output();
        if !made.map(|out| out.status.success()).unwrap_or(false) {
            eprintln!("could not make a junction here; skipped");
            return;
        }
        assert_eq!(named(&scan(tmp.path())), ["real"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlink_is_not_followed() {
        let tmp = Tmp::new();
        let outside = Tmp::new();
        outside.skill("secret", "---\nname: secret\n---\n");
        tmp.skill("real", "---\nname: real\n---\n");
        std::os::unix::fs::symlink(outside.path(), tmp.path().join("linked")).unwrap();
        assert_eq!(named(&scan(tmp.path())), ["real"]);
    }

    #[test]
    fn a_bom_and_windows_line_ends_are_read() {
        let (name, description) = read_skill_text(
            "\u{feff}---\r\nname: crlf-skill\r\ndescription: Works on Windows\r\n---\r\n# Title\r\n",
            "folder",
        );
        assert_eq!(name, "crlf-skill");
        assert_eq!(description, "Works on Windows");
    }

    #[test]
    fn quoted_folded_and_literal_descriptions_are_read() {
        let (name, description) =
            read_skill_text("---\nname: \"Quoted Name\"\ndescription: 'It''s quoted'\n---\n", "f");
        assert_eq!(name, "Quoted Name");
        assert_eq!(description, "It's quoted");

        let (_, description) = read_skill_text(
            "---\nname: x\ndescription: \"Say \\\"hi\\\" now\"\n---\n",
            "f",
        );
        assert_eq!(description, "Say \"hi\" now");

        let folded = "---\nname: folded\ndescription: >\n  First line\n  second line\n\n  new paragraph\nother: 1\n---\n";
        let (_, description) = read_skill_text(folded, "f");
        assert_eq!(description, "First line second line\nnew paragraph");

        let literal = "---\nname: literal\ndescription: |-\n  Line one\n  Line two\nlicense: MIT\n---\n";
        let (_, description) = read_skill_text(literal, "f");
        assert_eq!(description, "Line one\nLine two");

        let plain_wrapped = "---\nname: wrapped\ndescription: Use when a long\n  sentence wraps onto a second line.\n---\n";
        let (_, description) = read_skill_text(plain_wrapped, "f");
        assert_eq!(description, "Use when a long sentence wraps onto a second line.");
    }

    #[test]
    fn a_missing_frontmatter_falls_back_to_the_folder_name_and_first_paragraph() {
        let (name, description) = read_skill_text(
            "# Heading\n\nThis skill does the thing\nover two lines.\n\nSecond paragraph.\n",
            "my-folder",
        );
        assert_eq!(name, "my-folder");
        assert_eq!(description, "This skill does the thing over two lines.");

        // A header with no name, or an unclosed one, is no header.
        let (name, description) = read_skill_text("---\nlicense: MIT\n---\nBody text.\n", "f2");
        assert_eq!(name, "f2");
        assert_eq!(description, "Body text.");
        let (name, _) = read_skill_text("---\nname: never closed\nBody\n", "f3");
        assert_eq!(name, "f3");
        let (name, description) = read_skill_text("", "f4");
        assert_eq!((name.as_str(), description.as_str()), ("f4", ""));
    }

    #[test]
    fn an_own_skill_becomes_a_shelf_entry_that_says_where_it_lives() {
        let long = "word ".repeat(80);
        let skill = sk("Photo Cleaner", long.trim(), Path::new("C:/skills/photo-cleaner"));
        let tool = skill_tool(&skill);
        assert_eq!(tool.name, "Photo Cleaner");
        assert_eq!(tool.kind, "skill");
        assert_eq!(tool.category.as_deref(), Some("My skills"));
        assert_eq!(tool.shelf, None);
        assert_eq!(tool.topics, ["skills"]);
        assert_eq!(tool.keywords, ["photo", "cleaner"]);
        assert_eq!(tool.description, long.trim());
        assert!(tool.summary.chars().count() <= 205, "{}", tool.summary);
        assert!(tool.summary.len() < tool.description.len());
        assert!(tool.summary.ends_with('…'), "{}", tool.summary);
        assert!(tool.summary.starts_with("word word"));
        assert!(tool.how_used.contains("read_skill"));
        assert_eq!(tool.cost, "free");
        assert_eq!(tool.cost_note, "Your own skill, on this computer.");
        assert!(tool.on_pc && tool.mine && !tool.unchecked);
        assert_eq!(tool.local_path, "C:/skills/photo-cleaner");
        assert_eq!(tool.content_status, "partial");
        assert_eq!(tool.repo, "");

        let short = skill_tool(&sk("tiny", "One short line.", Path::new("/s/tiny")));
        assert_eq!(short.summary, "One short line.");
        assert!(!skill_tool(&sk("none", "", Path::new("/s/none"))).summary.is_empty());
    }

    #[test]
    fn a_name_the_shelf_already_has_keeps_the_checked_entry_and_marks_it() {
        let mut tools = vec![shelf_kind("Skill Creator", "skill"), shelf_tool("Other")];
        let own = [
            sk("skill-creator", "my copy", Path::new("/mine/skill-creator")),
            sk("brand-new", "only mine", Path::new("/mine/brand-new")),
        ];
        merge_my_skills(&mut tools, &own);
        assert_eq!(tools.len(), 3);
        let checked = &tools[0];
        assert_eq!(checked.name, "Skill Creator");
        assert_eq!(checked.repo, "example/shelf", "the checked entry stays");
        assert_eq!(checked.summary, "checked entry");
        assert!(checked.mine && checked.on_pc);
        assert_eq!(checked.local_path, "/mine/skill-creator");
        assert!(!tools[1].mine, "an unrelated entry is untouched");
        assert!(tools[1].local_path.is_empty());
        assert_eq!(tools[2].name, "brand-new");
        assert!(tools[2].mine);
    }

    fn shelf_kind(name: &str, kind: &str) -> Tool {
        serde_json::from_value(serde_json::json!({
            "name": name, "repo": "example/shelf", "summary": "checked entry",
            "kind": kind, "topics": ["coding"], "category": "Coding",
        }))
        .unwrap()
    }

    #[test]
    fn an_own_skill_with_an_apps_name_is_added_beside_the_app_and_does_not_mark_it() {
        for kind in ["app", "tool", "mcp", "model", "library"] {
            let mut tools = vec![shelf_kind("ComfyUI", kind), shelf_tool("Other")];
            let own = [sk("comfyui", "Run image jobs in ComfyUI.", Path::new("/mine/comfyui"))];
            merge_my_skills(&mut tools, &own);
            assert_eq!(tools.len(), 3, "{kind}");
            let app = &tools[0];
            assert_eq!(app.name, "ComfyUI", "{kind}");
            assert_eq!(app.kind, kind);
            assert!(!app.mine && app.local_path.is_empty() && !app.on_pc, "{kind}: the app is untouched");
            assert_eq!(app.summary, "checked entry");
            let skill = &tools[2];
            assert_eq!(skill.name, "comfyui (your skill)", "{kind}");
            assert_eq!(skill.kind, "skill");
            assert!(skill.mine && skill.on_pc);
            assert_eq!(skill.local_path, "/mine/comfyui");
            let slugs: std::collections::HashSet<String> = tools.iter().map(|tool| slug(&tool.name)).collect();
            assert_eq!(slugs.len(), tools.len(), "{kind}: no two names collide");
        }
    }

    #[test]
    fn when_the_shelf_has_an_app_and_a_skill_of_one_name_the_skill_is_the_one_marked() {
        let mut tools = vec![shelf_kind("ComfyUI", "app"), shelf_kind("comfyui", "skill")];
        merge_my_skills(&mut tools, &[sk("ComfyUI", "mine", Path::new("/mine/comfyui"))]);
        assert_eq!(tools.len(), 2);
        assert!(!tools[0].mine, "the app is not marked");
        assert!(tools[1].mine && tools[1].local_path == "/mine/comfyui");
    }

    #[test]
    fn the_added_name_stays_unique_even_when_the_shelf_already_uses_it() {
        let mut tools = vec![shelf_kind("Blender", "app"), shelf_kind("blender (your skill)", "tool")];
        merge_my_skills(&mut tools, &[sk("blender", "mine", Path::new("/mine/blender"))]);
        assert_eq!(tools.len(), 3);
        assert_eq!(tools[2].name, "blender (your skill) 2");
        assert!(tools[2].mine && tools[2].kind == "skill");
    }

    #[test]
    fn two_own_skills_with_one_name_keep_the_first_folder() {
        let mut tools = Vec::new();
        let own = [
            sk("dup", "one", Path::new("/first/dup")),
            sk("Dup", "two", Path::new("/second/dup")),
        ];
        merge_my_skills(&mut tools, &own);
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].local_path, "/first/dup");
    }

    #[test]
    fn the_env_folder_comes_first_and_each_folder_is_listed_once() {
        let file = r#"{"folders": ["C:/b", "C:/a", "C:/b"]}"#;
        let got = configured_folders(Some("C:/a"), file);
        assert_eq!(got, [PathBuf::from("C:/a"), PathBuf::from("C:/b")]);
        assert_eq!(configured_folders(Some("  "), file).len(), 2);
        assert_eq!(configured_folders(None, file)[0], PathBuf::from("C:/b"));
        assert_eq!(configured_folders(Some("C:/x"), "not json"), [PathBuf::from("C:/x")]);
        assert!(configured_folders(None, "").is_empty());
    }

    #[test]
    fn a_bad_or_missing_file_means_no_folders() {
        assert!(read_folders("").is_empty());
        assert!(read_folders("not json").is_empty());
        assert!(read_folders("[1,2]").is_empty());
        assert!(read_folders(r#"{"folders": "C:/a"}"#).is_empty());
        assert_eq!(
            read_folders("\u{feff}{\"folders\": [\"C:/a\", 3, \"\", \"  \"]}"),
            [PathBuf::from("C:/a")]
        );
    }

    #[test]
    fn folders_are_added_once_and_removed() {
        let one = add_folder("", Path::new("C:/skills/one"));
        assert_eq!(read_folders(&one), [PathBuf::from("C:/skills/one")]);
        let again = add_folder(&one, Path::new("C:/skills/one/"));
        assert_eq!(read_folders(&again).len(), 1, "a trailing slash is the same folder");
        let two = add_folder(&again, Path::new("C:/skills/two"));
        assert_eq!(read_folders(&two).len(), 2);
        let left = remove_folder(&two, Path::new("C:/skills/one"));
        assert_eq!(read_folders(&left), [PathBuf::from("C:/skills/two")]);
        assert!(read_folders(&remove_folder("junk", Path::new("C:/x"))).is_empty());
        if cfg!(windows) {
            assert_eq!(read_folders(&add_folder(&two, Path::new("c:\\SKILLS\\One"))).len(), 2);
        }
    }

    #[test]
    fn loading_scans_every_configured_folder() {
        let first = Tmp::new();
        let second = Tmp::new();
        first.skill("one", "---\nname: one\ndescription: In the first folder\n---\n");
        second.skill("two", "---\nname: two\n---\n");
        let file = add_folder("", second.path());
        let got = load_my_skills_from(first.path().to_str(), &file);
        assert_eq!(named(&got), ["one", "two"]);
        assert!(load_my_skills_from(None, "").is_empty());
    }
}
