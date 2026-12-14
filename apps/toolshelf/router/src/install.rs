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

fn looks_like_command(line: &str) -> bool {
    let lower = line.trim().to_lowercase();
    if lower.is_empty() || lower.len() > 220 {
        return false;
    }
    if COMMANDS.iter().any(|prefix| lower.starts_with(prefix)) {
        return true;
    }
    lower.starts_with("./")
        || lower.starts_with("cmake")
        || lower.starts_with("apt-get ")
        || lower.starts_with("apt ")
        || lower.starts_with("pacman ")
        || lower.starts_with("make ")
        || lower.starts_with("msbuild")
}

fn push_command(found: &mut Vec<String>, raw: &str) {
    let mut line = raw.trim();
    if let Some(rest) = line.strip_prefix('$') {
        line = rest.trim();
    }
    if let Some(rest) = line.strip_prefix('>') {
        line = rest.trim();
    }
    line = line.trim_matches('`').trim().trim_end_matches(['.', ',']);
    if line.is_empty() || found.iter().any(|seen| seen == line) || !looks_like_command(line) {
        return;
    }
    let lower = line.to_lowercase();
    if lower.contains("uninstall")
        || lower.contains(" the ")
        || lower.contains(" this ")
        || lower.contains(" installs ")
        || lower.contains("dependencies")
        || line.contains('`')
        || lower.matches(' ').count() > 16
    {
        return;
    }
    if lower.contains("unittest")
        || lower.contains("sample")
        || lower.starts_with("pacman -suy")
        || lower.starts_with("pacman -syu")
    {
        return;
    }
    found.push(line.to_string());
}

pub fn command_lines(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for raw in text.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("```") {
            continue;
        }
        push_command(&mut found, trimmed);
    }
    let mut rest = text;
    while let Some(start) = rest.find('`') {
        rest = &rest[start + 1..];
        let Some(end) = rest.find('`') else { break };
        push_command(&mut found, &rest[..end]);
        rest = &rest[end + 1..];
    }
    let mut html = text;
    while let Some(start) = html.to_lowercase().find("<code>") {
        html = &html[start + 6..];
        let Some(end) = html.to_lowercase().find("</code>") else {
            break;
        };
        push_command(&mut found, &html[..end]);
        html = &html[end + 7..];
    }
    found.truncate(12);
    found
}

fn heading(line: &str) -> Option<(usize, String)> {
    let trimmed = line.trim();
    if !trimmed.starts_with('#') {
        return None;
    }
    let level = trimmed.chars().take_while(|c| *c == '#').count();
    if !(1..=4).contains(&level) {
        return None;
    }
    let title = trimmed[level..].trim();
    if title.is_empty() {
        return None;
    }
    Some((level, title.to_string()))
}

fn heading_rank(title: &str) -> i32 {
    let title = title.trim().to_lowercase();
    if title.contains("build type") {
        return 0;
    }
    if title.contains("install") {
        return 6;
    }
    if title.contains("compil") {
        return 5;
    }
    if title.starts_with("building") || title == "build" || title.starts_with("build ") {
        return 5;
    }
    if title.contains("getting started")
        || title.contains("get started")
        || title.contains("quick start")
        || title.contains("quickstart")
    {
        return 4;
    }
    if title.contains("setup") {
        return 3;
    }
    if title == "usage" || title.starts_with("usage") {
        return 2;
    }
    0
}

/// The best install, build, or usage section. An empty string means the README
/// had no such section. The badge block at the top is not treated as one.
pub fn readme_excerpt(readme: &str) -> String {
    let lines: Vec<&str> = readme.lines().collect();
    let mut best: Option<(i32, usize, usize)> = None;
    for (index, line) in lines.iter().enumerate() {
        let Some((level, title)) = heading(line) else {
            continue;
        };
        let rank = heading_rank(&title);
        if rank == 0 {
            continue;
        }
        let better = match best {
            None => true,
            Some((best_rank, best_level, _)) => {
                rank > best_rank || (rank == best_rank && level > best_level)
            }
        };
        if better {
            best = Some((rank, level, index));
        }
    }
    let Some((_, level, start)) = best else {
        return String::new();
    };
    let mut end = lines.len();
    for (index, line) in lines.iter().enumerate().skip(start + 1) {
        if let Some((next, _)) = heading(line) {
            if next <= level {
                end = index;
                break;
            }
        }
    }
    lines[start..end].join("\n").chars().take(4000).collect()
}

/// A repo-relative markdown link, such as Build/README.md, from a short section.
pub fn guide_url(readme: &str) -> String {
    let mut rest = readme;
    while let Some(start) = rest.find("](") {
        rest = &rest[start + 2..];
        let Some(end) = rest.find(')') else { break };
        let url = rest[..end].trim();
        rest = &rest[end + 1..];
        let lower = url.to_lowercase();
        if lower.starts_with("https://") && (lower.contains("doc") || lower.contains("/docs")) {
            return url.to_string();
        }
    }
    String::new()
}

pub fn relative_doc(excerpt: &str) -> Option<String> {
    if excerpt.len() > 900 {
        return None;
    }
    let mut rest = excerpt;
    while let Some(start) = rest.find("](") {
        rest = &rest[start + 2..];
        let end = rest.find(')')?;
        let path = rest[..end].trim();
        rest = &rest[end + 1..];
        if path.starts_with("http") || path.contains(' ') || !path.to_lowercase().ends_with(".md") {
            continue;
        }
        let path = path.trim_start_matches("./").to_string();
        if path.contains("..") {
            continue;
        }
        return Some(path);
    }
    None
}

fn github_raw(url: &str) -> Result<String, String> {
    let mut request = ureq::get(url)
        .set("User-Agent", "ToolShelf")
        .set("Accept", "application/vnd.github.raw")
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

fn github_readme(owner: &str, name: &str) -> Result<String, String> {
    github_raw(&format!(
        "https://api.github.com/repos/{owner}/{name}/readme"
    ))
}

fn github_file(owner: &str, name: &str, path: &str) -> Result<String, String> {
    github_raw(&format!(
        "https://api.github.com/repos/{owner}/{name}/contents/{path}"
    ))
}

pub fn strip_html(text: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in text.chars() {
        if c == '<' {
            in_tag = true;
            continue;
        }
        if c == '>' && in_tag {
            in_tag = false;
            if !out.ends_with('\n') {
                out.push('\n');
            }
            continue;
        }
        if !in_tag {
            out.push(c);
        }
    }
    let mut cleaned = String::new();
    let mut blank = 0;
    for line in out.lines() {
        let line = line.trim();
        if line.is_empty() {
            blank += 1;
            if blank <= 1 && !cleaned.is_empty() {
                cleaned.push('\n');
            }
            continue;
        }
        blank = 0;
        cleaned.push_str(line);
        cleaned.push('\n');
    }
    cleaned.trim().to_string()
}

fn source_build(excerpt: &str) -> bool {
    let Some(heading) = excerpt.lines().find(|line| line.trim().starts_with('#')) else {
        return false;
    };
    let heading = heading.to_lowercase();
    heading.contains("compil") || heading.contains("from source") || heading.contains("building")
}

fn how_to_download(how: &str) -> bool {
    let how = how.to_lowercase();
    how.contains("download") || how.contains("double-click") || how.contains("double click")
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
    let mut guide = String::new();
    if let Some((owner, name)) = tool.repo.split_once('/') {
        if !name.contains('/') {
            match github_readme(owner, name) {
                Ok(readme) => {
                    guide = guide_url(&readme);
                    excerpt = readme_excerpt(&readme);
                    if let Some(path) = relative_doc(&excerpt) {
                        if let Ok(nested) = github_file(owner, name, &path) {
                            let nested_excerpt = readme_excerpt(&nested);
                            if nested_excerpt.len() > excerpt.len() {
                                excerpt = nested_excerpt;
                            }
                        }
                    }
                    for command in command_lines(&excerpt) {
                        if !commands.iter().any(|seen| seen == &command) {
                            commands.push(command);
                        }
                    }
                    commands.truncate(12);
                    excerpt = strip_html(&excerpt);
                    source = "readme";
                    if source_build(&excerpt) && how_to_download(&tool.how_used) {
                        excerpt = tool.how_used.clone();
                        commands = command_lines(&tool.how_used);
                        source = "how_used";
                        fetch_note = "The README section is for compiling from source. The steps here are how to get the app and run it.".into();
                    } else if commands.is_empty() {
                        fetch_note = if guide.is_empty() {
                            "No install or run commands were found in the README or the how-to line. The how-to line is how the shelf says a person uses it.".into()
                        } else {
                            format!("No install or run commands were found in the README. Use the how-to line, and the docs at {guide}.")
                        };
                    }
                }
                Err(err) => {
                    fetch_note = if commands.is_empty() {
                        format!("The README could not be fetched ({err}). No install commands were found in the shelf how-to either.")
                    } else {
                        format!("The README could not be fetched ({err}). The commands below are the shelf's own install steps.")
                    };
                }
            }
        }
    } else if docs.is_empty() {
        fetch_note = "This entry has no repo and no docs link. No install commands were found. The how-to line is all the shelf has stored.".into();
    } else if commands.is_empty() {
        fetch_note = "This entry is not a GitHub repo. No install commands were found. Open the docs link. The shelf does not invent an install command.".into();
    }
    if excerpt.trim().is_empty() && !tool.how_used.trim().is_empty() {
        excerpt = tool.how_used.clone();
        if !fetch_note.to_lowercase().contains("could not be fetched") {
            source = "how_used";
            fetch_note = if guide.is_empty() {
                "The README has no install section. These steps are the shelf's own how-to.".into()
            } else {
                format!(
                    "The README has no install section. These steps are the shelf's own how-to. Docs: {guide}"
                )
            };
        }
    }
    excerpt = strip_html(&excerpt);
    if excerpt.trim().is_empty() && commands.is_empty() && fetch_note.is_empty() {
        fetch_note = "No install or run steps were found in the README or the how-to line.".into();
    }
    let commands_found = !commands.is_empty();
    json!({
        "ok": true,
        "name": tool.name,
        "kind": tool.kind,
        "docs_url": docs,
        "guide_url": guide,
        "source": source,
        "how_to_use": tool.how_used,
        "requirements": tool.note.clone().unwrap_or_default(),
        "install_excerpt": excerpt,
        "commands": commands,
        "commands_found": commands_found,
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
        let badges = "[![Build](https://example.com/badge.svg)](https://example.com)\n# Tool\n\nA library.\n";
        assert!(
            readme_excerpt(badges).is_empty(),
            "{}",
            readme_excerpt(badges)
        );
        let compiling = "# Tool\n\n## Compiling\n\nFor build instructions go to the [Build](Build/README.md) section.\n\nRun `cmake --build .`\n";
        let excerpt = readme_excerpt(compiling);
        assert!(excerpt.contains("cmake --build"), "{excerpt}");
        assert_eq!(relative_doc(&excerpt).as_deref(), Some("Build/README.md"));
        assert!(command_lines(&excerpt)
            .iter()
            .any(|line| line.contains("cmake --build")));
        let started = "# Remotion\n\n## Get started\n\n```console\nnpx create-video@latest\n```\n\n## License\n\nMIT\n";
        let excerpt = readme_excerpt(started);
        assert!(excerpt.contains("npx create-video@latest"), "{excerpt}");
        assert!(command_lines(&excerpt)
            .iter()
            .any(|line| line.contains("npx create-video@latest")));
        let junk = "curl -fsSL https://voicestudio.sh/install | sh\ncurl -fsSL https://voicestudio.sh/install | sh -s -- --uninstall\nbun run dev` installs the JavaScript dependencies and the Python ones.\n";
        let kept = command_lines(junk);
        assert!(
            kept.iter()
                .any(|line| line.contains("voicestudio.sh/install")),
            "{kept:?}"
        );
        assert!(
            kept.iter()
                .all(|line| !line.to_lowercase().contains("uninstall")
                    && !line.contains('`')
                    && !line.to_lowercase().contains("dependencies")),
            "{kept:?}"
        );
        let offline = shelf_core::parse_jsonl(
            r#"{"name":"Offline Demo","repo":"no-such-owner-toolshelf/does-not-exist-zz","shelf":"E","category":"Video, image & creative","summary":"demo","description":"demo","how_used":"npm install demo-tool","keywords":["demo"]}"#,
        )
        .unwrap()
        .pop()
        .unwrap();
        let guide = install_guide(&offline);
        let commands: Vec<&str> = guide["commands"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|item| item.as_str())
            .collect();
        assert!(
            commands
                .iter()
                .any(|line| line.contains("npm install demo-tool")),
            "fetch failure dropped the shelf steps: {commands:?} note={}",
            guide["fetch_note"]
        );
        assert!(
            guide["fetch_note"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .contains("could not be fetched"),
            "{}",
            guide["fetch_note"]
        );
    }

    #[test]
    fn jolt_and_supabase_guides_are_usable() {
        let tools = shelf_core::bundled_tools();
        for name in ["Jolt Physics", "Supabase", "Godot", "Remotion"] {
            let tool = tools.iter().find(|item| item.name == name).unwrap();
            let value = install_guide(tool);
            let excerpt = value["install_excerpt"].as_str().unwrap_or("");
            let note = value["fetch_note"].as_str().unwrap_or("");
            let commands: Vec<&str> = value["commands"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|item| item.as_str())
                .collect();
            assert!(
                !excerpt.contains("cla-assistant"),
                "{name} excerpt is badges: {excerpt}"
            );
            assert!(
                !excerpt.contains("<li")
                    && !excerpt.contains("<details")
                    && !excerpt.contains("<p"),
                "{name} HTML left in excerpt"
            );
            if value["source"] == "readme" {
                if name == "Jolt Physics" {
                    assert!(
                        commands.iter().any(|line| line.contains("cmake")),
                        "{name} commands: {commands:?}\n{excerpt}"
                    );
                    assert!(
                        !commands.iter().any(|line| {
                            let lower = line.to_lowercase();
                            lower.contains("unittest")
                                || lower.contains("sample")
                                || lower.starts_with("pacman -suy")
                                || lower.starts_with("pacman -syu")
                        }),
                        "{name} sample or upgrade commands: {commands:?}"
                    );
                }
                if commands.is_empty() {
                    let lower = note.to_lowercase();
                    assert!(
                        lower.contains("no install") || lower.contains("no shell"),
                        "{name} note: {note}"
                    );
                }
            } else {
                assert!(
                    note.to_lowercase().contains("could not be fetched")
                        || note.to_lowercase().contains("no install")
                        || note.to_lowercase().contains("compiling from source")
                        || note.to_lowercase().contains("how-to"),
                    "{note}"
                );
            }
            assert!(!value["how_to_use"].as_str().unwrap_or("").is_empty());
            if name == "Godot" {
                assert!(excerpt.to_lowercase().contains("download"), "{excerpt}");
            }
            if name == "Remotion" {
                assert!(
                    commands.iter().any(|line| line.contains("create-video"))
                        || excerpt.to_lowercase().contains("create-video"),
                    "{name} commands={commands:?}\n{excerpt}"
                );
            }
            if name == "Supabase" {
                assert!(
                    excerpt.to_lowercase().contains("hosted")
                        || excerpt.to_lowercase().contains("postgres"),
                    "{excerpt}"
                );
            }
        }
    }
}
