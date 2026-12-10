use serde_json::{json, Value};
use shelf_core::Tool;
use std::time::Duration;

const COMMANDS: &[&str] = &[
    "npm ",
    "npx ",
    "pnpm ",
    "yarn ",
    "bun ",
    "pip ",
    "pip3 ",
    "pipx ",
    "uv ",
    "uvx ",
    "cargo ",
    "go install",
    "brew ",
    "docker ",
    "curl ",
    "wget ",
    "winget ",
    "choco ",
    "git clone",
    "python ",
    "python3 ",
    "conda ",
    "poetry ",
];

pub fn docs_url(tool: &Tool) -> String {
    if tool.link.starts_with("http://") || tool.link.starts_with("https://") {
        return tool.link.clone();
    }
    if tool.repo.contains('/') && !tool.repo.contains(' ') && !tool.repo.contains("..") {
        return format!("https://github.com/{}", tool.repo);
    }
    String::new()
}

pub fn command_lines(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for raw in text.lines() {
        let mut line = raw.trim();
        if let Some(rest) = line.strip_prefix("$") {
            line = rest.trim();
        }
        if let Some(rest) = line.strip_prefix(">") {
            line = rest.trim();
        }
        line = line.trim_matches('`').trim();
        if line.is_empty() || found.iter().any(|seen: &String| seen == line) {
            continue;
        }
        let lower = line.to_lowercase();
        if COMMANDS.iter().any(|prefix| lower.starts_with(prefix)) {
            found.push(line.to_string());
        }
    }
    found.truncate(12);
    found
}

/// The install or getting-started section, when the README has one.
pub fn readme_excerpt(readme: &str) -> String {
    let lines: Vec<&str> = readme.lines().collect();
    let heads = [
        "## installation",
        "## install",
        "## getting started",
        "## quick start",
        "## quickstart",
        "## setup",
        "## usage",
    ];
    let start = lines.iter().position(|line| {
        let lower = line.trim().to_lowercase();
        heads.iter().any(|head| lower.starts_with(head))
    });
    let Some(start) = start else {
        let head: String = readme.chars().take(1200).collect();
        return head;
    };
    let mut end = lines.len();
    for (index, line) in lines.iter().enumerate().skip(start + 1) {
        let trimmed = line.trim();
        if trimmed.starts_with("## ") || trimmed.starts_with("# ") {
            end = index;
            break;
        }
    }
    let excerpt = lines[start..end].join("\n");
    excerpt.chars().take(4000).collect()
}

fn github_readme(owner: &str, name: &str) -> Result<(String, String), String> {
    let mut request = ureq::get(&format!(
        "https://api.github.com/repos/{owner}/{name}/readme"
    ))
    .set("User-Agent", "ToolShelf")
    .set("Accept", "application/vnd.github.raw")
    .timeout(Duration::from_secs(8));
    if let Ok(token) = std::env::var("GITHUB_TOKEN").or_else(|_| std::env::var("GH_TOKEN")) {
        let token = token.trim().to_string();
        if !token.is_empty() {
            request = request.set("Authorization", &format!("Bearer {token}"));
        }
    }
    let response = request.call().map_err(|err| err.to_string())?;
    let text = response.into_string().map_err(|err| err.to_string())?;
    Ok((text, format!("https://github.com/{owner}/{name}")))
}

/// How to install and run a shelf tool, from its how-to line and, when the
/// machine is online, the install section of its README. This does not
/// install or launch anything.
pub fn install_guide(tool: &Tool) -> Value {
    let docs = docs_url(tool);
    let mut commands = command_lines(&tool.how_used);
    let mut excerpt = String::new();
    let mut source = "how_used";
    let mut fetch_note = String::new();
    if let Some((owner, name)) = tool.repo.split_once('/') {
        if !name.contains('/') {
            match github_readme(owner, name) {
                Ok((readme, _)) => {
                    excerpt = readme_excerpt(&readme);
                    let more = command_lines(&excerpt);
                    for command in more {
                        if !commands.iter().any(|seen| seen == &command) {
                            commands.push(command);
                        }
                    }
                    source = "readme";
                }
                Err(err) => {
                    fetch_note = format!("The README could not be fetched ({err}). The how-to line below is what the shelf has stored.");
                }
            }
        }
    } else if docs.is_empty() {
        fetch_note =
            "This entry has no repo and no docs link. The how-to line is all the shelf has stored."
                .into();
    } else {
        fetch_note = "This entry is not a GitHub repo. Open the docs link. The shelf does not invent an install command.".into();
    }
    json!({
        "ok": true,
        "name": tool.name,
        "kind": tool.kind,
        "docs_url": docs,
        "source": source,
        "how_to_use": tool.how_used,
        "requirements": tool.note.clone().unwrap_or_default(),
        "install_excerpt": excerpt,
        "commands": commands,
        "fetch_note": fetch_note,
        "note": "The router does not install or run this tool. These are the steps and the docs link. Wait for a yes before installing anything.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excerpt_and_commands_come_from_the_text() {
        let readme = "# Tool\n\nHello.\n\n## Installation\n\n```\nnpm install -g demo-tool\n```\n\nThen run it.\n\n## License\n\nMIT\n";
        let excerpt = readme_excerpt(readme);
        assert!(excerpt.contains("npm install -g demo-tool"), "{excerpt}");
        assert!(!excerpt.contains("MIT"), "{excerpt}");
        let commands = command_lines(excerpt.as_str());
        assert_eq!(commands, vec!["npm install -g demo-tool".to_string()]);
        let how =
            command_lines("A person installs it with pip install cool-tool and then runs it.");
        assert!(how.is_empty(), "a sentence is not a command line: {how:?}");
        let how = command_lines("pip install cool-tool");
        assert_eq!(how, vec!["pip install cool-tool".to_string()]);
    }
}
