//! Keeping the shared tool list current without a new app: check a fetched
//! list before trusting it, swap it in whole, and keep the one before it.
//! Only data comes in this way, never the app itself.

use crate::{parse_jsonl, Tool};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// The newest list format this app reads. A list says it needs a newer app
/// with a higher `schema_version` on any of its lines.
pub const SCHEMA_VERSION: u64 = 1;

const REQUIRED: &[&str] = &[
    "name", "repo", "shelf", "category", "summary", "description", "how_used", "keywords", "kind", "topics", "cost",
];

/// What the list's address answered.
pub enum Reply {
    NotModified,
    List { text: String, etag: String },
}

#[derive(Debug, PartialEq, Eq)]
pub enum ListError {
    Newer,
    Bad(String),
}

/// How one check for a new list ended.
#[derive(Debug, PartialEq, Eq)]
pub enum Refresh {
    Unchanged,
    Updated { count: usize, added: Vec<String> },
    Rejected(String),
    NeedsNewApp,
    Offline(String),
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct State {
    etag: String,
    /// Unix seconds when the saved list was last known to be the newest.
    as_of: Option<u64>,
    /// Why the last fetched list was refused, if it was.
    problem: String,
}

/// The tools in a fetched list, or why it must not replace one of `current` tools.
pub fn check_list(text: &str, current: usize) -> Result<Vec<Tool>, ListError> {
    let lines: Vec<(usize, Result<serde_json::Value, _>)> = text
        .lines()
        .enumerate()
        .map(|(index, line)| (index + 1, line.trim().trim_start_matches('\u{feff}')))
        .filter(|(_, line)| !line.is_empty())
        .map(|(number, line)| (number, serde_json::from_str(line)))
        .collect();
    let version = |value: &serde_json::Value| value["schema_version"].as_u64().unwrap_or(0);
    if lines.iter().any(|(_, line)| line.as_ref().is_ok_and(|value| version(value) > SCHEMA_VERSION)) {
        return Err(ListError::Newer);
    }
    for (number, line) in &lines {
        let value = line.as_ref().map_err(|err| ListError::Bad(format!("line {number}: {err}")))?;
        if let Some(field) = REQUIRED.iter().find(|field| value.get(**field).is_none()) {
            return Err(ListError::Bad(format!("line {number} has no {field}")));
        }
    }
    if lines.is_empty() || lines.len() * 2 < current {
        return Err(ListError::Bad(format!("it has {} tools and the list here has {current}", lines.len())));
    }
    parse_jsonl(text).map_err(ListError::Bad)
}

fn read_list(path: &Path) -> Option<(String, Vec<Tool>)> {
    let text = std::fs::read_to_string(path).ok()?;
    let tools = parse_jsonl(&text).ok().filter(|tools| !tools.is_empty())?;
    Some((text, tools))
}

fn saved(dir: &Path) -> Option<(String, Vec<Tool>)> {
    read_list(&dir.join("tools.jsonl")).or_else(|| read_list(&dir.join("tools.previous.jsonl")))
}

/// The last good list saved here. A damaged one falls back to the one before it.
pub fn saved_list(dir: &Path) -> Option<String> {
    saved(dir).map(|(text, _)| text)
}

fn read_state(dir: &Path) -> State {
    std::fs::read_to_string(dir.join("list-state.json"))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Unix seconds when the saved list was last known to be the newest one.
pub fn updated_at(dir: &Path) -> Option<u64> {
    read_state(dir).as_of
}

/// Write beside the target, then move into place, so no reader sees half a file.
fn write_whole(path: &Path, text: &str) -> std::io::Result<()> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.new", std::process::id()));
    let fresh = path.with_file_name(name);
    std::fs::write(&fresh, text)?;
    std::fs::rename(&fresh, path).inspect_err(|_| {
        let _ = std::fs::remove_file(&fresh);
    })
}

fn save(dir: &Path, text: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join("tools.jsonl");
    if let Some((current, _)) = read_list(&path) {
        write_whole(&dir.join("tools.previous.jsonl"), &current)?;
    }
    write_whole(&path, text)
}

/// Ask for a newer list and save it when it is good. `get` is given the saved
/// list's ETag, or nothing. Anything that goes wrong leaves the saved list as it was.
pub fn refresh(dir: &Path, bundled: &str, now: u64, get: impl FnOnce(&str) -> Result<Reply, String>) -> Refresh {
    let mut state = read_state(dir);
    let have = read_list(&dir.join("tools.jsonl"));
    let etag = if have.is_some() { state.etag.clone() } else { String::new() };
    let (text, etag) = match get(&etag) {
        Err(why) => return Refresh::Offline(why),
        Ok(Reply::NotModified) => {
            state.as_of = Some(now);
            state.problem.clear();
            save_state(dir, &state);
            return Refresh::Unchanged;
        }
        Ok(Reply::List { text, etag }) => (text, etag),
    };
    let (current_text, current) = saved(dir)
        .unwrap_or_else(|| (bundled.to_string(), parse_jsonl(bundled).unwrap_or_default()));
    let outcome = match check_list(&text, current.len()) {
        Err(ListError::Newer) => {
            state.problem = "The list needs a newer app.".into();
            Refresh::NeedsNewApp
        }
        Err(ListError::Bad(why)) => {
            state.problem = why.clone();
            Refresh::Rejected(why)
        }
        Ok(tools) => {
            let same = text == current_text;
            if !same || have.is_none() {
                if let Err(err) = save(dir, &text) {
                    return Refresh::Rejected(format!("it could not be saved: {err}"));
                }
            }
            state = State { etag, as_of: Some(now), problem: String::new() };
            let known: std::collections::HashSet<&str> = current.iter().map(|tool| tool.name.as_str()).collect();
            let added = tools.iter().filter(|tool| !known.contains(tool.name.as_str())).map(|tool| tool.name.clone()).collect();
            if same { Refresh::Unchanged } else { Refresh::Updated { count: tools.len(), added } }
        }
    };
    save_state(dir, &state);
    outcome
}

fn save_state(dir: &Path, state: &State) {
    let _ = std::fs::create_dir_all(dir);
    if let Ok(text) = serde_json::to_string(state) {
        let _ = write_whole(&dir.join("list-state.json"), &text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    struct Tmp(PathBuf);
    impl Tmp {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("toolshelf-list-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Tmp(dir)
        }
    }
    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn line(name: &str) -> String {
        format!(
            r#"{{"name":"{name}","repo":"a/{name}","shelf":"E","category":"c","summary":"s","description":"d","how_used":"h","keywords":["k"],"kind":"tool","topics":["3d"],"cost":"free"}}"#
        )
    }
    fn list(names: &[&str]) -> String {
        names.iter().map(|name| line(name) + "\n").collect()
    }
    fn reply(text: String) -> Result<Reply, String> {
        Ok(Reply::List { text, etag: "\"v1\"".into() })
    }

    #[test]
    fn the_shared_list_passes_its_own_check() {
        let text = include_str!("../../../../tools.jsonl");
        let count = crate::bundled_tools().len();
        assert_eq!(check_list(text, count).unwrap().len(), count);
    }

    #[test]
    fn a_new_tool_arrives_is_named_and_the_old_list_is_kept_beside_it() {
        let dir = Tmp::new("new");
        let old = list(&["A", "B"]);
        let got = refresh(&dir.0, &old, 100, |etag| {
            assert_eq!(etag, "", "nothing saved yet, so there is no tag to send");
            reply(list(&["A", "B", "UniRig"]))
        });
        assert_eq!(got, Refresh::Updated { count: 3, added: vec!["UniRig".into()] });
        assert_eq!(saved_list(&dir.0).unwrap(), list(&["A", "B", "UniRig"]));
        assert_eq!(updated_at(&dir.0), Some(100));
        refresh(&dir.0, &old, 200, |_| reply(list(&["A", "B", "UniRig", "Mixamo"])));
        // A damaged list falls back to the one before it.
        std::fs::write(dir.0.join("tools.jsonl"), "{broken").unwrap();
        assert_eq!(saved_list(&dir.0).unwrap(), list(&["A", "B", "UniRig"]));
        assert!(std::fs::read_dir(&dir.0).unwrap().all(|f| !f.unwrap().path().to_string_lossy().ends_with(".new")));
    }

    #[test]
    fn an_unchanged_list_sends_its_tag_and_changes_nothing() {
        let dir = Tmp::new("same");
        let text = list(&["A", "B"]);
        assert_eq!(refresh(&dir.0, &text, 100, |_| reply(text.clone())), Refresh::Unchanged, "same as the built-in list");
        let got = refresh(&dir.0, &text, 200, |etag| {
            assert_eq!(etag, "\"v1\"");
            Ok(Reply::NotModified)
        });
        assert_eq!(got, Refresh::Unchanged);
        assert_eq!(updated_at(&dir.0), Some(200), "checked and still current");
        std::fs::remove_file(dir.0.join("tools.jsonl")).unwrap();
        refresh(&dir.0, &text, 300, |etag| {
            assert_eq!(etag, "", "a tag is useless once the list it names is gone");
            reply(text.clone())
        });
    }

    #[test]
    fn a_broken_cut_off_or_incomplete_list_is_refused_and_the_reason_is_logged() {
        let dir = Tmp::new("bad");
        let good = list(&["A", "B", "C", "D"]);
        refresh(&dir.0, &good, 100, |_| reply(good.clone()));
        let missing = good.replace(r#","cost":"free""#, "");
        for (text, word) in [("{oops".to_string(), "line 1"), (list(&["A"]), "1 tool"), (String::new(), "0 tools"), (missing, "cost")] {
            let got = refresh(&dir.0, &good, 200, |_| reply(text));
            let Refresh::Rejected(why) = got else { panic!("{word}: {got:?}") };
            assert!(why.contains(word), "{why}");
            assert_eq!(saved_list(&dir.0).unwrap(), good);
            assert!(std::fs::read_to_string(dir.0.join("list-state.json")).unwrap().contains(word));
        }
        assert_eq!(updated_at(&dir.0), Some(100));
    }

    #[test]
    fn a_list_made_for_a_newer_app_is_left_alone() {
        let dir = Tmp::new("schema");
        let old = list(&["A", "B"]);
        let newer = old.replacen('{', r#"{"schema_version":2,"#, 1);
        assert_eq!(refresh(&dir.0, &old, 1, |_| reply(newer)), Refresh::NeedsNewApp);
        assert_eq!(saved_list(&dir.0), None);
        let same = list(&["A", "B", "C"]).replacen('{', r#"{"schema_version":1,"#, 1);
        assert!(matches!(refresh(&dir.0, &old, 1, |_| reply(same)), Refresh::Updated { .. }));
        // A newer list may also change the shape of a field.
        assert_eq!(check_list(r#"{"schema_version":3,"name":["x"]}"#, 1), Err(ListError::Newer));
    }

    #[test]
    fn no_network_keeps_what_there_is() {
        let dir = Tmp::new("offline");
        assert_eq!(refresh(&dir.0, &list(&["A"]), 1, |_| Err("no route".into())), Refresh::Offline("no route".into()));
        assert_eq!(updated_at(&dir.0), None);
    }
}
