use serde_json::{json, Value};
use shelf_core::Tool;
use std::path::{Path, PathBuf};
use std::time::Duration;

const MAX_CHARS: usize = 60_000;

pub fn slug(name: &str) -> String {
    shelf_core::slug(name)
}

pub fn path_matches_tool(path: &str, tool: &Tool) -> bool {
    let lower = path.replace('\\', "/").to_lowercase();
    let name = slug(&tool.name);
    !name.is_empty() && lower.contains(&name)
}

fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    if depth > 4 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, depth + 1, out);
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.eq_ignore_ascii_case("SKILL.md"))
        {
            out.push(path);
        }
    }
}

fn clip(text: &str) -> (String, bool) {
    if text.chars().count() <= MAX_CHARS {
        return (text.to_string(), false);
    }
    let clipped: String = text.chars().take(MAX_CHARS).collect();
    (clipped, true)
}

struct FoundSkill {
    path: String,
    text: String,
    truncated: bool,
}

fn read_local(dir: &Path, tool: &Tool) -> Option<(Vec<String>, FoundSkill)> {
    let mut files = Vec::new();
    walk(dir, 0, &mut files);
    if files.is_empty() {
        return None;
    }
    let rel = |path: &Path| {
        path.strip_prefix(dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    };
    let names: Vec<String> = files.iter().map(|path| rel(path)).collect();
    let chosen = if files.len() == 1 {
        Some(0)
    } else {
        names.iter().position(|path| path_matches_tool(path, tool))
    }?;
    let raw = String::from_utf8_lossy(&std::fs::read(&files[chosen]).ok()?).to_string();
    let (text, truncated) = clip(&raw);
    Some((
        names,
        FoundSkill {
            path: rel(&files[chosen]),
            text,
            truncated,
        },
    ))
}

fn github_text(url: &str) -> Result<String, String> {
    let mut request = ureq::get(url)
        .set("User-Agent", "ToolShelf")
        .set("Accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(8));
    if let Ok(token) = std::env::var("GITHUB_TOKEN").or_else(|_| std::env::var("GH_TOKEN")) {
        let token = token.trim().to_string();
        if !token.is_empty() {
            request = request.set("Authorization", &format!("Bearer {token}"));
        }
    }
    request
        .call()
        .map_err(|err| err.to_string())?
        .into_string()
        .map_err(|err| err.to_string())
}

fn cache_path(owner: &str, repo: &str) -> PathBuf {
    let safe = format!("{owner}__{repo}")
        .replace('/', "_")
        .replace("..", "_");
    shelf_core::cache_dir()
        .join("skills")
        .join(format!("{safe}.json"))
}

fn write_cache(owner: &str, repo: &str, value: &Value) {
    let path = cache_path(owner, repo);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(text) = serde_json::to_string(value) {
        let _ = std::fs::write(path, text);
    }
}

fn read_cache(owner: &str, repo: &str) -> Option<Value> {
    let text = std::fs::read_to_string(cache_path(owner, repo)).ok()?;
    serde_json::from_str(&text).ok()
}

fn split_repo(repo: &str) -> Option<(&str, &str)> {
    let (owner, name) = repo.split_once('/')?;
    if owner.is_empty() || name.is_empty() || name.contains('/') {
        None
    } else {
        Some((owner, name))
    }
}

/// The folder in the repo that holds the chosen SKILL.md. Empty when the
/// SKILL.md sits at the top of the repo.
fn skill_dir(chosen: &str) -> String {
    chosen
        .trim_start_matches('/')
        .rsplit_once('/')
        .map(|(dir, _)| dir.to_string())
        .unwrap_or_default()
}

/// The repo files that belong to one skill: everything in the folder that
/// holds its SKILL.md, at most 200. A repo can hold many skills, so the whole
/// repo's file list would name other skills' files and can leave this one's
/// out. A SKILL.md at the top of the repo owns the whole repo.
fn files_of_skill(files: &[String], chosen: &str) -> Vec<String> {
    let dir = skill_dir(chosen);
    let prefix = format!("{dir}/");
    files
        .iter()
        .filter(|path| dir.is_empty() || path.trim_start_matches('/').starts_with(&prefix))
        .take(200)
        .cloned()
        .collect()
}

fn fetch_github(tool: &Tool) -> Result<Value, String> {
    if std::env::var("TOOLSHELF_SKILL_OFFLINE").ok().as_deref() == Some("1") {
        return Err("offline".into());
    }
    let (owner, name) = split_repo(&tool.repo)
        .ok_or_else(|| "This entry has no owner/repo to read.".to_string())?;
    let meta: Value = serde_json::from_str(&github_text(&format!(
        "https://api.github.com/repos/{owner}/{name}"
    ))?)
    .map_err(|err| err.to_string())?;
    let branch = meta
        .get("default_branch")
        .and_then(|value| value.as_str())
        .unwrap_or("main")
        .to_string();
    let tree: Value = serde_json::from_str(&github_text(&format!(
        "https://api.github.com/repos/{owner}/{name}/git/trees/{branch}?recursive=1"
    ))?)
    .map_err(|err| err.to_string())?;
    let nodes = tree
        .get("tree")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let files: Vec<String> = nodes
        .iter()
        .filter_map(|node| {
            if node.get("type").and_then(|value| value.as_str()) == Some("blob") {
                node.get("path")
                    .and_then(|value| value.as_str())
                    .map(str::to_string)
            } else {
                None
            }
        })
        .collect();
    let mut skill_paths: Vec<String> = files
        .iter()
        .filter(|path| path.to_lowercase().ends_with("skill.md"))
        .cloned()
        .collect();
    skill_paths.sort_by(|a, b| {
        let rank = |path: &String| if path_matches_tool(path, tool) { 0 } else { 1 };
        rank(a)
            .cmp(&rank(b))
            .then(a.len().cmp(&b.len()))
            .then(a.cmp(b))
    });
    if skill_paths.is_empty() {
        return Err("The repo has no SKILL.md.".into());
    }
    let chosen = skill_paths[0].clone();
    let skill_files = files_of_skill(&files, &chosen);
    let raw_url = format!(
        "https://raw.githubusercontent.com/{owner}/{name}/{branch}/{}",
        chosen.trim_start_matches('/')
    );
    let raw = github_text(&raw_url)?;
    let (text, truncated) = clip(&raw);
    let value = json!({
        "ok": true,
        "name": tool.name,
        "source": "github",
        "repo": tool.repo,
        "branch": branch,
        "skill_path": chosen,
        "skill_paths": skill_paths.iter().take(50).cloned().collect::<Vec<_>>(),
        "skill_dir": skill_dir(&chosen),
        "files": skill_files,
        "truncated": truncated,
        "text": text,
        "docs_url": format!("https://github.com/{}", tool.repo),
    });
    write_cache(owner, name, &value);
    Ok(value)
}

fn docs(tool: &Tool) -> String {
    if tool.link.starts_with("http://") || tool.link.starts_with("https://") {
        tool.link.clone()
    } else if tool.repo.contains('/') {
        format!("https://github.com/{}", tool.repo)
    } else {
        String::new()
    }
}

fn offline(tool: &Tool, message: &str) -> Value {
    json!({
        "ok": false,
        "name": tool.name,
        "source": "unavailable",
        "repo": tool.repo,
        "docs_url": docs(tool),
        "how_to_use": tool.how_used,
        "error": message,
        "skill_paths": [],
        "files": [],
        "text": "",
    })
}

/// The most files listed for one of the person's own skills.
const MAX_OWN_FILES: usize = 200;

/// An own skill, read from its own folder on this computer. Nothing is
/// fetched. The file list is that folder's files only.
fn read_own(tool: &Tool) -> Option<Value> {
    if tool.local_path.trim().is_empty() {
        return None;
    }
    let dir = Path::new(&tool.local_path);
    let file = shelf_core::skill_file(dir)?;
    // An old file saved in another encoding still loads: bytes that are not
    // valid text become a replacement mark instead of failing the whole read.
    let raw = String::from_utf8_lossy(&std::fs::read(&file).ok()?).to_string();
    let (text, truncated) = clip(&raw);
    let files = shelf_core::skill_files(dir, MAX_OWN_FILES);
    let skill_path = file
        .strip_prefix(dir)
        .unwrap_or(&file)
        .to_string_lossy()
        .replace('\\', "/");
    Some(json!({
        "ok": true,
        "name": tool.name,
        "source": "local",
        "yours": true,
        "local_path": tool.local_path,
        "repo": tool.repo,
        "docs_url": docs(tool),
        "skill_path": skill_path,
        "skill_paths": [skill_path],
        "files": files,
        "truncated": truncated,
        "text": text,
    }))
}

/// The skill's instructions. A skill in the person's own folder is read from
/// that folder first. Then a configured local folder is checked. Otherwise the
/// repo's SKILL.md is fetched and cached. Offline, the cache is returned, or a
/// clear message when there is no cache.
pub fn read_skill(tool: &Tool) -> Value {
    if let Some(own) = read_own(tool) {
        return own;
    }
    if let Ok(dir) = std::env::var("TOOLSHELF_SKILLS_DIR") {
        let dir = dir.trim();
        if !dir.is_empty() {
            if let Some((files, skill)) = read_local(Path::new(dir), tool) {
                return json!({
                    "ok": true,
                    "name": tool.name,
                    "source": "local",
                    "repo": tool.repo,
                    "docs_url": docs(tool),
                    "skill_path": skill.path,
                    "skill_paths": files.iter().filter(|path| path.to_lowercase().ends_with("skill.md")).cloned().collect::<Vec<_>>(),
                    "files": files,
                    "truncated": skill.truncated,
                    "text": skill.text,
                });
            }
        }
    }
    let Some((owner, name)) = split_repo(&tool.repo) else {
        return offline(tool, "This entry has no GitHub repo, so there is no SKILL.md to fetch. Use the link and the how-to line.");
    };
    match fetch_github(tool) {
        Ok(value) => value,
        Err(err) => {
            if let Some(mut cached) = read_cache(owner, name) {
                if let Some(object) = cached.as_object_mut() {
                    object.insert("source".into(), json!("cache"));
                    object.insert(
                        "note".into(),
                        json!(format!(
                            "Using the cached copy. The live fetch failed: {err}"
                        )),
                    );
                }
                cached
            } else {
                offline(tool, &format!("Could not fetch SKILL.md ({err}). Nothing is cached yet. Try again when this machine is online, or set TOOLSHELF_SKILLS_DIR to a folder that contains the skill."))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repo_skill_lists_only_its_own_folders_files() {
        let files: Vec<String> = [
            ".gitignore",
            "README.md",
            "skills/pdf/LICENSE.txt",
            "skills/pdf/SKILL.md",
            "skills/skill-creator/SKILL.md",
            "skills/skill-creator/scripts/init.py",
            "skills/skill-creator-extra/SKILL.md",
        ]
        .iter()
        .map(|path| path.to_string())
        .collect();
        assert_eq!(skill_dir("skills/skill-creator/SKILL.md"), "skills/skill-creator");
        assert_eq!(
            files_of_skill(&files, "skills/skill-creator/SKILL.md"),
            vec!["skills/skill-creator/SKILL.md", "skills/skill-creator/scripts/init.py"]
        );
        // A SKILL.md at the top of the repo owns the whole repo.
        assert_eq!(skill_dir("SKILL.md"), "");
        assert_eq!(files_of_skill(&files, "SKILL.md").len(), files.len());
    }

    #[test]
    fn an_own_skill_saved_in_an_old_encoding_still_loads() {
        let dir = std::env::temp_dir().join(format!("toolshelf-oldtext-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // "café" as Windows-1252 bytes: not valid UTF-8.
        std::fs::write(dir.join("SKILL.md"), b"---\nname: caf\xe9\n---\nMake a caf\xe9 menu.\n").unwrap();
        let tool = Tool {
            name: "cafe".into(),
            kind: "skill".into(),
            mine: true,
            local_path: dir.to_string_lossy().to_string(),
            ..Tool::default()
        };
        let value = read_own(&tool).expect("the skill loads");
        assert_eq!(value["ok"], true);
        assert_eq!(value["source"], "local");
        assert!(value["text"].as_str().unwrap().contains("menu"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn sample(name: &str, repo: &str) -> Tool {
        Tool {
            name: name.into(),
            repo: repo.into(),
            shelf: None,
            category: None,
            summary: String::new(),
            description: String::new(),
            how_used: "Read SKILL.md".into(),
            keywords: Vec::new(),
            note: None,
            kind: "skill".into(),
            topics: vec!["skills".into()],
            details: String::new(),
            use_cases: Vec::new(),
            build_ideas: Vec::new(),
            pairs_with: Vec::new(),
            content_status: String::new(),
            on_pc: false,
            unchecked: false,
            link: String::new(),
            outcomes: Vec::new(),
            use_when: Vec::new(),
            cost: String::new(),
            cost_note: String::new(),
            cost_source: String::new(),
            mine: false,
            local_path: String::new(),
        }
    }

    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn local_folder_returns_the_matching_skill() {
        let _guard = ENV_LOCK.lock().unwrap();
        let root =
            std::env::temp_dir().join(format!("toolshelf-skill-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let skill = root.join("skill-creator");
        std::fs::create_dir_all(skill.join("scripts")).unwrap();
        std::fs::write(
            skill.join("SKILL.md"),
            "# Skill creator\n\nWrite a skill from a spec.\n",
        )
        .unwrap();
        std::fs::create_dir_all(root.join("other")).unwrap();
        std::fs::write(root.join("other").join("SKILL.md"), "# Other\n").unwrap();
        let tool = sample("skill-creator", "anthropics/skills");
        let value = {
            std::env::set_var("TOOLSHELF_SKILLS_DIR", &root);
            let value = read_skill(&tool);
            std::env::remove_var("TOOLSHELF_SKILLS_DIR");
            value
        };
        assert_eq!(value["ok"], true, "{value}");
        assert_eq!(value["source"], "local");
        assert!(
            value["text"]
                .as_str()
                .unwrap()
                .contains("Write a skill from a spec"),
            "{value}"
        );
        assert!(
            value["skill_path"]
                .as_str()
                .unwrap()
                .replace('\\', "/")
                .ends_with("skill-creator/SKILL.md"),
            "{value}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn github_skill_returns_instructions_or_a_clear_offline_answer() {
        let _guard = ENV_LOCK.lock().unwrap();
        std::env::remove_var("TOOLSHELF_SKILLS_DIR");
        std::env::set_var("TOOLSHELF_SKILL_OFFLINE", "1");
        let tool = sample("skill-creator", "anthropics/skills");
        if let Some((owner, name)) = split_repo(&tool.repo) {
            let _ = std::fs::remove_file(cache_path(owner, name));
        }
        let value = read_skill(&tool);
        std::env::remove_var("TOOLSHELF_SKILL_OFFLINE");
        assert_eq!(value["ok"], false, "{value}");
        let err = value["error"].as_str().unwrap_or("");
        assert!(
            err.contains("Could not fetch") && err.contains("offline"),
            "{value}"
        );
    }

    #[test]
    fn missing_repo_is_a_graceful_answer() {
        let tool = sample("Lovable", "");
        let value = read_skill(&tool);
        assert_eq!(value["ok"], false, "{value}");
        assert!(
            value["error"].as_str().unwrap().contains("no GitHub"),
            "{value}"
        );
    }

    #[test]
    fn an_own_skill_is_read_from_its_own_folder_and_lists_only_that_folders_files() {
        let root =
            std::env::temp_dir().join(format!("toolshelf-own-skill-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let mine = root.join("mine");
        std::fs::create_dir_all(mine.join("assets")).unwrap();
        std::fs::create_dir_all(mine.join(".git")).unwrap();
        std::fs::write(mine.join("skill.md"), "---\nname: Mine\n---\nDo my thing.\n").unwrap();
        std::fs::write(mine.join("assets").join("a.txt"), "a").unwrap();
        std::fs::write(mine.join(".git").join("HEAD"), "ref").unwrap();
        std::fs::create_dir_all(root.join("neighbour")).unwrap();
        std::fs::write(root.join("neighbour").join("SKILL.md"), "# Not mine\n").unwrap();
        let mut tool = sample("Mine", "");
        tool.mine = true;
        tool.local_path = mine.to_string_lossy().to_string();
        // No repo and no env folder: only the own folder can answer.
        let value = read_skill(&tool);
        assert_eq!(value["ok"], true, "{value}");
        assert_eq!(value["source"], "local");
        assert_eq!(value["yours"], true);
        assert!(value["text"].as_str().unwrap().contains("Do my thing"), "{value}");
        assert_eq!(value["skill_path"], "skill.md");
        let files: Vec<&str> = value["files"].as_array().unwrap().iter().filter_map(|f| f.as_str()).collect();
        assert_eq!(files, ["assets/a.txt", "skill.md"]);

        // A folder that has gone away falls back to the old lookup, then to a clear answer.
        tool.local_path = root.join("gone").to_string_lossy().to_string();
        let value = read_skill(&tool);
        assert_eq!(value["ok"], false, "{value}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
