//! Parse links, GitHub repos, websites, and saved posts into editable drafts
//! for the person's own `my-tools.jsonl` file.
//!
//! Pure functions only: network calls live in the Tauri layer so everything
//! here is fast and deterministic in unit tests.

use crate::Tool;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv6Addr};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum InputKind {
    GitHubRepo,
    HuggingFace,
    Website,
    SavedPost,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedInput {
    pub kind: InputKind,
    pub primary_url: String,
    pub repo: String,
    pub urls: Vec<String>,
    pub note_text: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolDraft {
    pub name: String,
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub how_used: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub cost: String,
    #[serde(default)]
    pub source_note: String,
    #[serde(default)]
    pub category: String,
}

const VALID_TOPICS: &[&str] = &[
    "3d", "video", "pictures", "audio", "writing", "coding", "web", "agents", "skills",
    "connectors", "models", "data", "automation", "safety", "money", "games", "design", "research",
];

const VALID_KINDS: &[&str] = &["tool", "app", "skill", "mcp", "model", "library"];
const VALID_COSTS: &[&str] = &["free", "freemium", "paid", "unknown"];

fn clean_url_tail(raw: &str) -> &str {
    raw.trim_end_matches(|c: char| matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | ')' | ']' | '>' | '"' | '\''))
}

/// Pull all `http://` and `https://` URLs out of free text in order, deduped.
pub fn extract_urls(text: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for token in text.split_whitespace() {
        let trimmed = token.trim_start_matches(|c: char| matches!(c, '(' | '[' | '<' | '"' | '\''));
        if let Some(rest) = trimmed
            .strip_prefix("https://")
            .or_else(|| trimmed.strip_prefix("http://"))
        {
            let scheme = if trimmed.starts_with("https://") {
                "https://"
            } else {
                "http://"
            };
            let cleaned = clean_url_tail(&format!("{scheme}{rest}")).to_string();
            if cleaned.len() > scheme.len() && !urls.iter().any(|u: &String| u.eq_ignore_ascii_case(&cleaned)) {
                urls.push(cleaned);
            }
        }
    }
    urls
}

fn valid_slug_part(part: &str) -> bool {
    !part.is_empty()
        && part.len() <= 100
        && part != "."
        && part != ".."
        && part
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Parse `owner/repo` from a GitHub URL or shorthand.
pub fn github_repo_from_str(raw: &str) -> Option<String> {
    let s = raw.trim().trim_end_matches('/');
    let rest = if let Some(after) = s
        .strip_prefix("https://github.com/")
        .or_else(|| s.strip_prefix("http://github.com/"))
        .or_else(|| s.strip_prefix("https://www.github.com/"))
        .or_else(|| s.strip_prefix("http://www.github.com/"))
        .or_else(|| s.strip_prefix("github.com/"))
    {
        after
    } else if !s.contains("://") && !s.contains(' ') && s.matches('/').count() == 1 {
        s
    } else {
        return None;
    };
    let clean = rest.split(['?', '#']).next().unwrap_or(rest);
    let mut parts = clean.split('/').filter(|p| !p.is_empty());
    let owner = parts.next()?;
    let repo_raw = parts.next()?;
    let repo = repo_raw.strip_suffix(".git").unwrap_or(repo_raw);
    if !valid_slug_part(owner) || !valid_slug_part(repo) {
        return None;
    }
    // Skip non-repo GitHub sections
    if matches!(
        owner.to_ascii_lowercase().as_str(),
        "topics" | "explore" | "settings" | "orgs" | "marketplace" | "features" | "sponsors" | "search"
    ) {
        return None;
    }
    Some(format!("{owner}/{repo}"))
}

fn is_huggingface_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("https://huggingface.co/") || lower.starts_with("http://huggingface.co/")
}

/// Classify what the person pasted into the Add Tool box.
pub fn classify_input(raw: &str) -> ParsedInput {
    let text = raw.trim();
    let urls = extract_urls(text);
    let single_token = !text.contains(char::is_whitespace);

    if single_token {
        if let Some(repo) = github_repo_from_str(text) {
            return ParsedInput {
                kind: InputKind::GitHubRepo,
                primary_url: format!("https://github.com/{repo}"),
                repo,
                urls: if urls.is_empty() {
                    Vec::new()
                } else {
                    urls
                },
                note_text: String::new(),
            };
        }
        if let Some(first) = urls.first() {
            let kind = if is_huggingface_url(first) {
                InputKind::HuggingFace
            } else {
                InputKind::Website
            };
            return ParsedInput {
                kind,
                primary_url: first.clone(),
                repo: String::new(),
                urls,
                note_text: String::new(),
            };
        }
    }

    // Saved post or multi-line note: pick a GitHub repo link inside it first if present.
    let mut primary = urls.first().cloned().unwrap_or_default();
    let mut repo = String::new();
    for url in &urls {
        if let Some(found) = github_repo_from_str(url) {
            repo = found;
            primary = format!("https://github.com/{repo}");
            break;
        }
    }
    ParsedInput {
        kind: InputKind::SavedPost,
        primary_url: primary,
        repo,
        urls,
        note_text: text.to_string(),
    }
}

fn ipv4_blocked(ip: std::net::Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_multicast()
        || ip.is_broadcast()
        || o[0] == 0
        || (o[0] == 100 && (64..=127).contains(&o[1])) // CGNAT
        || (o[0] == 192 && o[1] == 0 && o[2] == 2) // TEST-NET-1
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19)) // benchmark
        || (o[0] == 198 && o[1] == 51 && o[2] == 100) // TEST-NET-2
        || (o[0] == 203 && o[1] == 0 && o[2] == 113) // TEST-NET-3
        || o[0] >= 240
}

fn ipv6_blocked(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return ipv4_blocked(v4);
    }
    let seg = ip.segments();
    ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (seg[0] & 0xfe00) == 0xfc00 // unique local fc00::/7
        || (seg[0] & 0xffc0) == 0xfe80 // link-local fe80::/10
}

/// Refuse non-HTTP(S) schemes, credentials in URLs, localhost, `.local`, and
/// private/loopback/link-local/metadata IP addresses before making a fetch.
pub fn validate_public_url(raw: &str) -> Result<String, String> {
    let url = raw.trim();
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .ok_or_else(|| "Only http:// and https:// links are allowed.".to_string())?;
    if url.contains(char::is_whitespace) || url.chars().any(char::is_control) {
        return Err("That link contains spaces or invalid characters.".into());
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    if authority.is_empty() {
        return Err("That link is missing a website address.".into());
    }
    if authority.contains('@') {
        return Err("Links with embedded login credentials are not allowed.".into());
    }
    let host = if let Some(after) = authority.strip_prefix('[') {
        after
            .split(']')
            .next()
            .ok_or_else(|| "Invalid IPv6 host in link.".to_string())?
    } else {
        authority.split(':').next().unwrap_or("")
    };
    let host_l = host.trim_end_matches('.').to_ascii_lowercase();
    if host_l.is_empty() {
        return Err("That link is missing a host.".into());
    }
    if host_l == "localhost"
        || host_l.ends_with(".localhost")
        || host_l.ends_with(".local")
        || host_l.ends_with(".internal")
        || host_l == "metadata.google.internal"
    {
        return Err("Local and internal addresses are blocked for remote fetches.".into());
    }
    if let Ok(ip) = host_l.parse::<IpAddr>() {
        let blocked = match ip {
            IpAddr::V4(v4) => ipv4_blocked(v4),
            IpAddr::V6(v6) => ipv6_blocked(v6),
        };
        if blocked {
            return Err("Private, loopback, and metadata IP addresses are blocked.".into());
        }
        return Ok(url.to_string());
    }
    if !host_l.contains('.') {
        return Err("That link does not look like a public website address.".into());
    }
    Ok(url.to_string())
}

/// Normalize a URL for deduplication (lowercase host, strip trailing slash and fragment).
pub fn normalize_link(raw: &str) -> String {
    let trimmed = raw.trim().split('#').next().unwrap_or(raw.trim());
    let Some(pos) = trimmed.find("://") else {
        return trimmed.trim_end_matches('/').to_ascii_lowercase();
    };
    let scheme = trimmed[..pos].to_ascii_lowercase();
    let rest = &trimmed[pos + 3..];
    let (auth, path) = match rest.find(['/', '?']) {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, ""),
    };
    let path_clean = path.trim_end_matches('/');
    format!("{scheme}://{}{path_clean}", auth.to_ascii_lowercase())
}

fn home_topic_from_tags(tags: &[String], text: &str) -> String {
    let has = |words: &[&str]| {
        tags.iter().any(|t| words.iter().any(|w| t.eq_ignore_ascii_case(w)))
            || words.iter().any(|w| text.to_ascii_lowercase().contains(w))
    };
    if has(&["mcp", "mcp-server", "model-context-protocol"]) {
        "connectors".into()
    } else if has(&["skills", "claude-skills", "agent-skills", "skill.md"]) {
        "skills".into()
    } else if has(&["blender", "3d", "gltf", "glb", "threejs", "mesh", "rigging", "unreal"]) {
        "3d".into()
    } else if has(&["video", "ffmpeg", "davinci", "remotion", "animation", "editing"]) {
        "video".into()
    } else if has(&["comfyui", "image", "photo", "diffusion", "flux", "vision", "upscale"]) {
        "pictures".into()
    } else if has(&["audio", "voice", "tts", "whisper", "music", "sound"]) {
        "audio".into()
    } else if has(&["ai-agents", "agent", "agents", "agentic", "hermes", "harness"]) {
        "agents".into()
    } else if has(&["llm", "gguf", "ollama", "model", "quantization", "transformers"]) {
        "models".into()
    } else {
        "coding".into()
    }
}

/// Build an editable draft from a GitHub REST API repo response.
pub fn parse_github_repo(json: &str, fallback_repo: &str) -> Result<ToolDraft, String> {
    let val: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("GitHub response was not valid JSON: {e}"))?;
    let full_name = val
        .get("full_name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_repo)
        .to_string();
    let name = val
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| full_name.rsplit('/').next().unwrap_or(&full_name))
        .to_string();
    let desc = val
        .get("description")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let lang = val
        .get("language")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let mut keywords: Vec<String> = val
        .get("topics")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|t| t.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if !lang.is_empty() && !keywords.iter().any(|k| k.eq_ignore_ascii_case(&lang)) {
        keywords.push(lang.clone());
    }
    let clean_name = name.replace(['-', '_'], " ");
    if !keywords.iter().any(|k| k.eq_ignore_ascii_case(&clean_name)) {
        keywords.push(clean_name);
    }
    let html_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("https://github.com/{full_name}"));
    let license_spdx = val
        .get("license")
        .and_then(|l| l.get("spdx_id"))
        .and_then(|s| s.as_str())
        .unwrap_or("");
    let cost = if matches!(license_spdx, "MIT" | "Apache-2.0" | "BSD-2-Clause" | "BSD-3-Clause" | "GPL-3.0" | "MPL-2.0" | "ISC") {
        "free"
    } else {
        "unknown"
    };
    let topic = home_topic_from_tags(&keywords, &desc);
    let kind = if topic == "connectors" {
        "mcp"
    } else if topic == "skills" {
        "skill"
    } else if topic == "models" {
        "model"
    } else {
        "tool"
    };
    let summary = if desc.is_empty() {
        format!("GitHub repository {full_name}.")
    } else {
        desc.clone()
    };
    Ok(ToolDraft {
        name,
        repo: full_name,
        link: html_url,
        summary,
        description: desc,
        how_used: "Open the repo and follow its README. Nobody has checked this one yet.".into(),
        keywords,
        kind: kind.into(),
        topic,
        cost: cost.into(),
        source_note: if license_spdx.is_empty() {
            "Added from GitHub link.".into()
        } else {
            format!("Added from GitHub link (license: {license_spdx}).")
        },
        category: "Added by you".into(),
    })
}

fn decode_entities(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ")
}

fn extract_tag_body(html_lower: &str, html: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let start = html_lower.find(&open)?;
    let after_open = html_lower[start..].find('>')? + start + 1;
    let close = format!("</{tag}>");
    let end = html_lower[after_open..].find(&close)? + after_open;
    let text = decode_entities(html[after_open..end].trim())
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    (!text.is_empty()).then_some(text)
}

fn extract_attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    for quote in ['"', '\''] {
        let needle = format!("{name}={quote}");
        if let Some(pos) = lower.find(&needle) {
            let start = pos + needle.len();
            if let Some(end) = tag[start..].find(quote) {
                return Some(decode_entities(tag[start..start + end].trim()));
            }
        }
    }
    None
}

fn extract_meta_content(html: &str, keys: &[&str]) -> Option<String> {
    let mut rest = html;
    while let Some(pos) = rest.to_ascii_lowercase().find("<meta") {
        let slice = &rest[pos..];
        let Some(end) = slice.find('>') else {
            break;
        };
        let tag = &slice[..=end];
        let meta_name = extract_attr(tag, "property")
            .or_else(|| extract_attr(tag, "name"))
            .unwrap_or_default()
            .to_ascii_lowercase();
        if keys.iter().any(|k| meta_name == *k) {
            if let Some(content) = extract_attr(tag, "content") {
                let cleaned = content.split_whitespace().collect::<Vec<_>>().join(" ");
                if !cleaned.is_empty() {
                    return Some(cleaned);
                }
            }
        }
        rest = &slice[end + 1..];
    }
    None
}

fn host_short_name(url: &str) -> String {
    let rest = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or(url);
    rest.strip_prefix("www.").unwrap_or(rest).to_string()
}

/// Build an editable draft from fetched HTML metadata.
pub fn parse_html_meta(html: &str, url: &str) -> ToolDraft {
    let lower = html.to_ascii_lowercase();
    let title = extract_meta_content(html, &["og:title", "twitter:title"])
        .or_else(|| extract_tag_body(&lower, html, "title"))
        .unwrap_or_else(|| host_short_name(url));
    let desc = extract_meta_content(html, &["description", "og:description", "twitter:description"])
        .unwrap_or_default();
    let kw_raw = extract_meta_content(html, &["keywords"]).unwrap_or_default();
    let mut keywords: Vec<String> = kw_raw
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(12)
        .collect();
    if keywords.is_empty() {
        let host = host_short_name(url);
        if !host.is_empty() {
            keywords.push(host);
        }
    }
    let clean_title = title.chars().take(80).collect::<String>().trim().to_string();
    let summary = if desc.is_empty() {
        format!("Website added from {url}")
    } else {
        desc.chars().take(240).collect::<String>().trim().to_string()
    };
    let topic = home_topic_from_tags(&keywords, &format!("{clean_title} {desc}"));
    ToolDraft {
        name: clean_title,
        repo: String::new(),
        link: url.to_string(),
        summary,
        description: desc,
        how_used: "Open the linked page to read its docs and setup steps.".into(),
        keywords,
        kind: "tool".into(),
        topic,
        cost: "unknown".into(),
        source_note: "Added from website link.".into(),
        category: "Added by you".into(),
    }
}

/// Build an editable draft from pasted post text (Instagram/X/blog caption).
pub fn draft_from_post(parsed: &ParsedInput) -> ToolDraft {
    let first_line = parsed
        .note_text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("http"))
        .unwrap_or("Saved post tool");
    let name = first_line
        .chars()
        .take(60)
        .collect::<String>()
        .trim()
        .to_string();
    let desc = parsed
        .note_text
        .chars()
        .take(600)
        .collect::<String>()
        .trim()
        .to_string();
    let topic = home_topic_from_tags(&[], &desc);
    ToolDraft {
        name: if name.is_empty() { "Saved post tool".into() } else { name },
        repo: parsed.repo.clone(),
        link: parsed.primary_url.clone(),
        summary: desc.lines().next().unwrap_or("Saved post").chars().take(200).collect(),
        description: desc,
        how_used: "Review the saved post and linked URL. Nobody has checked this one yet.".into(),
        keywords: vec![],
        kind: "tool".into(),
        topic,
        cost: "unknown".into(),
        source_note: "Added from pasted saved post.".into(),
        category: "Added by you".into(),
    }
}

/// Produce one `my-tools.jsonl` line from an edited draft.
pub fn build_manual_entry(draft: &ToolDraft, today: &str, shelf: &[Tool]) -> String {
    let base_name = draft.name.trim();
    let fallback = if !draft.repo.is_empty() {
        draft.repo.rsplit('/').next().unwrap_or(&draft.repo).to_string()
    } else if !draft.link.is_empty() {
        host_short_name(&draft.link)
    } else {
        "untitled-tool".to_string()
    };
    let mut name = if base_name.is_empty() {
        fallback
    } else {
        base_name.to_string()
    };
    let clash = shelf.iter().any(|t| {
        t.name.eq_ignore_ascii_case(&name)
            && ((draft.repo.is_empty() || !t.repo.eq_ignore_ascii_case(&draft.repo))
                && (draft.link.is_empty() || !normalize_link(&t.link).eq(&normalize_link(&draft.link))))
    });
    if clash && !draft.repo.is_empty() {
        name = draft.repo.clone();
    } else if clash {
        name = format!("{name} (yours)");
    }

    let topic = VALID_TOPICS
        .iter()
        .find(|t| t.eq_ignore_ascii_case(draft.topic.trim()))
        .copied()
        .unwrap_or("coding");
    let kind = VALID_KINDS
        .iter()
        .find(|k| k.eq_ignore_ascii_case(draft.kind.trim()))
        .copied()
        .unwrap_or("tool");
    let cost = VALID_COSTS
        .iter()
        .find(|c| c.eq_ignore_ascii_case(draft.cost.trim()))
        .copied()
        .unwrap_or("unknown");

    let summary = if draft.summary.trim().is_empty() {
        if draft.description.trim().is_empty() {
            "Added by you. No summary yet.".to_string()
        } else {
            draft.description.trim().chars().take(200).collect()
        }
    } else {
        draft.summary.trim().to_string()
    };
    let description = if draft.description.trim().is_empty() {
        summary.clone()
    } else {
        draft.description.trim().to_string()
    };
    let how_used = if draft.how_used.trim().is_empty() {
        "Open the link and follow its docs. Nobody has checked this one yet.".to_string()
    } else {
        draft.how_used.trim().to_string()
    };
    let mut keywords: Vec<String> = draft
        .keywords
        .iter()
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .collect();
    if keywords.is_empty() {
        keywords.push(name.replace(['-', '_'], " "));
    }
    let note_prefix = if draft.source_note.trim().is_empty() {
        "You added this manually".to_string()
    } else {
        draft.source_note.trim().trim_end_matches('.').to_string()
    };
    let category = if draft.category.trim().is_empty() {
        "Added by you".to_string()
    } else {
        draft.category.trim().to_string()
    };
    let link = if !draft.link.trim().is_empty() {
        draft.link.trim().to_string()
    } else if !draft.repo.trim().is_empty() {
        format!("https://github.com/{}", draft.repo.trim())
    } else {
        String::new()
    };

    serde_json::json!({
        "name": name,
        "repo": draft.repo.trim(),
        "link": link,
        "shelf": null,
        "category": category,
        "summary": summary,
        "description": description,
        "how_used": how_used,
        "keywords": keywords,
        "note": format!("{note_prefix} on {today}. Not checked."),
        "kind": kind,
        "topics": [topic],
        "content_status": "partial",
        "cost": cost,
        "cost_note": if cost == "unknown" {
            "Not checked yet. Read the maker's license and pricing before you rely on it."
        } else {
            "Entered by you. Verify on the maker's pricing page."
        },
        "cost_source": link,
        "unchecked": true,
    })
    .to_string()
}

/// Build an OpenAI-compatible chat request asking a local model to clean up
/// and categorize a tool draft as strict JSON.
pub fn autofill_request(draft: &ToolDraft, raw_input: &str, model: &str) -> serde_json::Value {
    let sys = "You organize tools for a personal catalog. Return ONLY a single JSON object with keys: name, summary, description, how_used, keywords (array of 4-8 short strings), kind (one of tool, app, skill, mcp, model, library), topic (one of 3d, video, pictures, audio, writing, coding, web, agents, skills, connectors, models, data, automation, safety, money, games, design, research), cost (one of free, freemium, paid, unknown). Do not invent facts you do not see in the input.";
    let user = format!(
        "Draft:\nname: {}\nrepo: {}\nlink: {}\nsummary: {}\ndescription: {}\nRaw input:\n{}",
        draft.name,
        draft.repo,
        draft.link,
        draft.summary,
        draft.description,
        raw_input.chars().take(2000).collect::<String>()
    );
    serde_json::json!({
        "model": model,
        "temperature": 0.1,
        "messages": [
            { "role": "system", "content": sys },
            { "role": "user", "content": user }
        ]
    })
}

fn extract_json_object(text: &str) -> Option<&str> {
    let trimmed = text.trim();
    let start = trimmed.find('{')?;
    let end = trimmed.rfind('}')?;
    (end >= start).then_some(&trimmed[start..=end])
}

/// Parse an OpenAI-compatible chat completion response and overlay valid fields onto `base`.
pub fn parse_autofill_response(body: &str, base: &ToolDraft) -> Result<ToolDraft, String> {
    let envelope: serde_json::Value =
        serde_json::from_str(body).map_err(|e| format!("Local AI returned invalid JSON: {e}"))?;
    let content = envelope
        .pointer("/choices/0/message/content")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Local AI response had no message content.".to_string())?;
    let json_slice = extract_json_object(content)
        .ok_or_else(|| "Local AI did not return a JSON object.".to_string())?;
    let obj: serde_json::Value = serde_json::from_str(json_slice)
        .map_err(|e| format!("Could not parse AI JSON fields: {e}"))?;

    let mut out = base.clone();
    let take_str = |key: &str| {
        obj.get(key)
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    };
    if let Some(v) = take_str("name") {
        out.name = v;
    }
    if let Some(v) = take_str("summary") {
        out.summary = v;
    }
    if let Some(v) = take_str("description") {
        out.description = v;
    }
    if let Some(v) = take_str("how_used") {
        out.how_used = v;
    }
    if let Some(arr) = obj.get("keywords").and_then(|v| v.as_array()) {
        let kws: Vec<String> = arr
            .iter()
            .filter_map(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        if !kws.is_empty() {
            out.keywords = kws;
        }
    }
    if let Some(v) = take_str("kind") {
        if VALID_KINDS.iter().any(|k| k.eq_ignore_ascii_case(&v)) {
            out.kind = v.to_ascii_lowercase();
        }
    }
    if let Some(v) = take_str("topic") {
        if VALID_TOPICS.iter().any(|t| t.eq_ignore_ascii_case(&v)) {
            out.topic = v.to_ascii_lowercase();
        }
    }
    if let Some(v) = take_str("cost") {
        if VALID_COSTS.iter().any(|c| c.eq_ignore_ascii_case(&v)) {
            out.cost = v.to_ascii_lowercase();
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_jsonl;

    #[test]
    fn classifies_github_urls_shorthand_websites_and_posts() {
        let gh = classify_input("https://github.com/sakalond/StableGen/");
        assert_eq!(gh.kind, InputKind::GitHubRepo);
        assert_eq!(gh.repo, "sakalond/StableGen");

        let short = classify_input("mrdoob/three.js");
        assert_eq!(short.kind, InputKind::GitHubRepo);
        assert_eq!(short.repo, "mrdoob/three.js");
        assert_eq!(short.primary_url, "https://github.com/mrdoob/three.js");

        let hf = classify_input("https://huggingface.co/minishlab/potion-base-8M");
        assert_eq!(hf.kind, InputKind::HuggingFace);

        let web = classify_input("https://blender.org/download/");
        assert_eq!(web.kind, InputKind::Website);

        let post = classify_input("Cool 3D rigging tool I saw on IG!\nCheck https://github.com/acme/rig-it.");
        assert_eq!(post.kind, InputKind::SavedPost);
        assert_eq!(post.repo, "acme/rig-it");
        assert_eq!(post.urls, vec!["https://github.com/acme/rig-it"]);
    }

    #[test]
    fn rejects_private_loopback_metadata_and_non_http_urls() {
        assert!(validate_public_url("https://github.com/acme/tool").is_ok());
        assert!(validate_public_url("file:///C:/Windows/win.ini").is_err());
        assert!(validate_public_url("http://127.0.0.1:8080/v1").is_err());
        assert!(validate_public_url("http://localhost:8765").is_err());
        assert!(validate_public_url("http://169.254.169.254/latest/meta-data/").is_err());
        assert!(validate_public_url("http://10.0.0.5/secret").is_err());
        assert!(validate_public_url("http://192.168.1.1/").is_err());
        assert!(validate_public_url("http://[::1]/").is_err());
        assert!(validate_public_url("http://[::ffff:127.0.0.1]/").is_err());
        assert!(validate_public_url("https://user:pass@example.com").is_err());
        assert!(validate_public_url("https://intranet/").is_err());
    }

    #[test]
    fn parses_github_repo_and_html_metadata() {
        let gh_json = r#"{
            "name": "StableGen",
            "full_name": "sakalond/StableGen",
            "description": "AI texturing add-on inside Blender",
            "topics": ["blender", "3d"],
            "language": "Python",
            "html_url": "https://github.com/sakalond/StableGen",
            "license": {"spdx_id": "MIT"}
        }"#;
        let draft = parse_github_repo(gh_json, "sakalond/StableGen").unwrap();
        assert_eq!(draft.name, "StableGen");
        assert_eq!(draft.topic, "3d");
        assert_eq!(draft.cost, "free");
        assert!(draft.keywords.iter().any(|k| k == "Python"));

        let html = r#"<html><head><title>Sculpt Studio &amp; Rig</title><meta property="og:description" content="Browser 3D sculpting tool for GLB models"><meta name="keywords" content="sculpt, 3d, glb"></head></html>"#;
        let web = parse_html_meta(html, "https://example.com/sculpt");
        assert_eq!(web.name, "Sculpt Studio & Rig");
        assert_eq!(web.topic, "3d");
        assert!(web.summary.contains("Browser 3D sculpting"));
        assert_eq!(web.keywords, vec!["sculpt", "3d", "glb"]);
    }

    #[test]
    fn builds_unchecked_manual_entry_and_handles_name_clash() {
        let shelf = parse_jsonl(r#"{"name":"Sculpt","repo":"other/sculpt","summary":"x","topics":["3d"],"kind":"tool"}"#).unwrap();
        let draft = ToolDraft {
            name: "Sculpt".into(),
            link: "https://example.com/sculpt".into(),
            summary: "Browser sculpting".into(),
            topic: "3d".into(),
            kind: "app".into(),
            cost: "freemium".into(),
            ..Default::default()
        };
        let line = build_manual_entry(&draft, "2026-12-30", &shelf);
        let parsed = parse_jsonl(&line).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].name, "Sculpt (yours)");
        assert!(parsed[0].unchecked);
        assert_eq!(parsed[0].cost, "freemium");
        assert_eq!(parsed[0].kind, "app");
        assert_eq!(parsed[0].link, "https://example.com/sculpt");
    }

    #[test]
    fn parses_openai_autofill_json_wrapped_in_markdown_fence() {
        let base = ToolDraft {
            name: "mytool".into(),
            link: "https://example.com".into(),
            ..Default::default()
        };
        let body = serde_json::json!({
            "choices": [{
                "message": {
                    "content": "```json\n{\"name\":\"RigMaster\",\"summary\":\"Auto-rigs GLB characters\",\"keywords\":[\"rig\",\"glb\",\"blender\"],\"topic\":\"3d\",\"kind\":\"tool\",\"cost\":\"free\"}\n```"
                }
            }]
        })
        .to_string();
        let filled = parse_autofill_response(&body, &base).unwrap();
        assert_eq!(filled.name, "RigMaster");
        assert_eq!(filled.topic, "3d");
        assert_eq!(filled.cost, "free");
        assert_eq!(filled.keywords, vec!["rig", "glb", "blender"]);
    }
}
