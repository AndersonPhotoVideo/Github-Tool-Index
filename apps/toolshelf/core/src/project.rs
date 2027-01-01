//! Adding a skill to a project, and telling whether the copy there is current.
//!
//! The app copies a skill's folder into the project's own skills folder, checks
//! the copy against the source, and writes a small record next to it. The record
//! holds names, hashes and dates only: a project may be a public git repo, so no
//! path from this computer ever goes into it. A copy that is replaced is moved
//! aside, never deleted. The router only reads this module's status functions.

use crate::my_skills::{is_link, skill_file, slug};
use crate::Tool;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The agents whose project skills folder is confirmed, in the order the app
/// offers them.
pub const AGENTS: &[&str] = &["claude-code", "codex", "cursor"];

/// The folder inside a project where an agent looks for skills, or nothing when
/// that agent is not confirmed. Each entry here comes from the agent's own docs:
/// - claude-code: https://docs.claude.com/en/docs/claude-code/skills
///   (project skills live in `.claude/skills/<name>/SKILL.md`)
/// - codex: https://developers.openai.com/codex/skills (Codex scans
///   `.agents/skills` from the working directory up to the repo root)
/// - cursor: https://cursor.com/docs/skills (project skills live in
///   `.cursor/skills/`, one folder per skill with SKILL.md)
pub fn agent_skills_dir(agent: &str) -> Option<&'static str> {
    match agent {
        "claude-code" => Some(".claude/skills"),
        "codex" => Some(".agents/skills"),
        "cursor" => Some(".cursor/skills"),
        _ => None,
    }
}

/// Where replaced copies go, beside an agent's skills folder.
const OLD_COPIES: &str = ".toolshelf-old";

/// Folders that are never copied or hashed.
fn left_out(name: &str) -> bool {
    name == ".git" || name.eq_ignore_ascii_case("node_modules")
}

/// Every file under `dir` as (relative path with `/`, full path), sorted by the
/// relative path. Links are not followed and `.git` and `node_modules` are left out.
fn tree_files(dir: &Path) -> std::io::Result<Vec<(String, PathBuf)>> {
    fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().to_string();
            if is_link(&entry) || left_out(&name) {
                continue;
            }
            let kind = entry.file_type()?;
            if kind.is_dir() {
                collect(root, &entry.path(), out)?;
            } else if kind.is_file() {
                let rel = entry
                    .path()
                    .strip_prefix(root)
                    .map(|rel| rel.to_string_lossy().replace('\\', "/"))
                    .unwrap_or(name);
                out.push((rel, entry.path()));
            }
        }
        Ok(())
    }
    if !std::fs::metadata(dir)?.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not a folder",
        ));
    }
    let mut files = Vec::new();
    collect(dir, dir, &mut files)?;
    files.sort();
    Ok(files)
}

/// A hash of everything in a skill folder: SHA-256 over the sorted relative
/// paths and the bytes of every file. `.git` and `node_modules` are skipped and
/// links are not followed. Each path and each file is length-prefixed, so
/// moving a byte from one file to the next changes the hash.
pub fn tree_hash(folder: &Path) -> std::io::Result<String> {
    let mut hasher = Sha256::new();
    for (rel, path) in tree_files(folder)? {
        let bytes = std::fs::read(&path)?;
        hasher.update((rel.len() as u64).to_le_bytes());
        hasher.update(rel.as_bytes());
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CopyOutcome {
    /// The skill was not in the project. It is now.
    Copied,
    /// The project already had an identical copy. Nothing was touched.
    AlreadyCurrent,
    /// A different copy was moved aside and this one put in its place.
    Replaced,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CopyReport {
    pub outcome: CopyOutcome,
    /// How many files the skill holds.
    pub files: usize,
    /// The skill folder's hash, the same for the source and the copy.
    pub hash: String,
    /// The skill's folder name, which is also its name in the record.
    pub name: String,
    /// Where the copy is, in the project, written with `/`. Never absolute.
    pub destination: String,
    /// Where the replaced copy went, relative to the project.
    pub old_copy: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CopyError {
    /// The project folder is not there.
    NoProject(String),
    /// The skill folder is not there, or has no SKILL.md.
    NoSource(String),
    /// Not an agent whose skills folder is confirmed.
    UnknownAgent(String),
    /// The project has a different copy and replacing was not allowed.
    Conflict(String),
    /// The source and the destination are the same folder or hold each other.
    Overlap(String),
    /// The copy does not match the source. Nothing was left in the project.
    HashMismatch(String),
    /// Anything the disk refused.
    Io(String),
}

impl std::fmt::Display for CopyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CopyError::NoProject(path) => {
                write!(f, "The project folder is not there: {path}. Pick the folder again.")
            }
            CopyError::NoSource(path) => write!(
                f,
                "That skill folder is missing or has no SKILL.md in it: {path}."
            ),
            CopyError::UnknownAgent(agent) => write!(
                f,
                "Tool Shelf does not know where '{agent}' keeps a project's skills, so nothing was added."
            ),
            CopyError::Conflict(name) => write!(
                f,
                "The project already has a different '{name}'. Nothing was changed. Replace it to keep the shelf's version; the old copy is kept."
            ),
            CopyError::Overlap(why) => write!(f, "{why} Nothing was changed."),
            CopyError::HashMismatch(name) => write!(
                f,
                "The copy of '{name}' does not match the original, so nothing was added to the project. Try again."
            ),
            CopyError::Io(why) => write!(f, "The disk refused: {why}"),
        }
    }
}

impl std::error::Error for CopyError {}

impl From<std::io::Error> for CopyError {
    fn from(err: std::io::Error) -> Self {
        CopyError::Io(err.to_string())
    }
}

/// True when `path` is inside the project once links are followed. The
/// nearest piece of it that already exists is the one checked, so nothing has
/// to be made first to find out.
pub(crate) fn stays_inside(path: &Path, project_abs: &Path) -> bool {
    let mut nearest = path;
    while std::fs::symlink_metadata(nearest).is_err() {
        match nearest.parent() {
            Some(parent) => nearest = parent,
            None => break,
        }
    }
    std::fs::canonicalize(nearest)
        .map(|real| real.starts_with(project_abs))
        .unwrap_or(false)
}

/// Copy the skill folder `src` into the project's skills folder for `agent`.
///
/// The destination is `<project>/<agent folder>/<the source folder's name>`.
/// An identical copy there is left alone (`AlreadyCurrent`). A different copy
/// is a `Conflict` unless `replace` is true, and then it is moved to
/// `<parent of the agent folder>/.toolshelf-old/skills/<name>-<unix seconds>`
/// (for Claude Code `.claude/.toolshelf-old/skills/...`), beside the skills folder
/// and not inside it, so no agent can load an old copy as a second skill. It is
/// never deleted. The new
/// copy is made beside the destination, checked against the source with
/// `tree_hash`, and only then put in place, so a failed copy leaves nothing.
/// Nothing is written outside the destination, and a source that holds the
/// destination or sits inside it is refused.
pub fn copy_skill(
    src: &Path,
    project: &Path,
    agent: &str,
    replace: bool,
) -> Result<CopyReport, CopyError> {
    copy_inner(src, project, agent, replace, &|_| {})
}

/// `copy_skill`, with a hook that runs on the new copy before it is checked, so
/// a test can damage the copy.
fn copy_inner(
    src: &Path,
    project: &Path,
    agent: &str,
    replace: bool,
    after_copy: &dyn Fn(&Path),
) -> Result<CopyReport, CopyError> {
    let dir = agent_skills_dir(agent).ok_or_else(|| CopyError::UnknownAgent(agent.to_string()))?;
    let project_abs = std::fs::canonicalize(project)
        .ok()
        .filter(|path| path.is_dir())
        .ok_or_else(|| CopyError::NoProject(project.display().to_string()))?;
    let src_abs = std::fs::canonicalize(src)
        .ok()
        .filter(|path| path.is_dir() && skill_file(path).is_some())
        .ok_or_else(|| CopyError::NoSource(src.display().to_string()))?;
    let name = src_abs
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| CopyError::NoSource(src.display().to_string()))?;
    let skills = project_abs.join(dir);
    let dest = skills.join(&name);
    if dest.starts_with(&src_abs) {
        return Err(CopyError::Overlap(
            "That skill folder is, or holds, the place the copy would go.".into(),
        ));
    }
    if src_abs.starts_with(&dest) {
        return Err(CopyError::Overlap(
            "That skill folder sits inside the place the copy would go.".into(),
        ));
    }

    let src_hash = tree_hash(&src_abs)?;
    let files = tree_files(&src_abs)?.len();
    let in_project = |rel: String, old: Option<String>, outcome| CopyReport {
        outcome,
        files,
        hash: src_hash.clone(),
        name: name.clone(),
        destination: rel,
        old_copy: old,
    };
    let destination = format!("{dir}/{name}");
    let exists = std::fs::symlink_metadata(&dest).is_ok();
    if exists {
        let identical = dest.is_dir() && tree_hash(&dest).ok().as_deref() == Some(src_hash.as_str());
        if identical {
            return Ok(in_project(destination, None, CopyOutcome::AlreadyCurrent));
        }
        if !replace {
            return Err(CopyError::Conflict(name));
        }
    }

    // Check where the skills folder really leads before making any part of
    // it: the nearest piece that already exists must be inside the project.
    if !stays_inside(&skills, &project_abs) {
        return Err(CopyError::Overlap(format!(
            "The skills folder {dir} leads outside the project."
        )));
    }

    std::fs::create_dir_all(&skills)?;
    let inside = std::fs::canonicalize(&skills)
        .map(|path| path.starts_with(&project_abs))
        .unwrap_or(false);
    if !inside {
        return Err(CopyError::Overlap(format!(
            "The skills folder {dir} leads outside the project."
        )));
    }

    // Copy beside the destination, check it, then put it in place.
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let temp = skills.join(format!(".toolshelf-tmp-{name}-{}-{}", std::process::id(), stamp.as_nanos()));
    let copied = (|| -> Result<(), CopyError> {
        for (rel, from) in tree_files(&src_abs)? {
            let to = temp.join(&rel);
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::copy(&from, &to)?;
        }
        std::fs::create_dir_all(&temp)?;
        after_copy(&temp);
        if tree_hash(&temp)? != src_hash {
            return Err(CopyError::HashMismatch(name.clone()));
        }
        Ok(())
    })();
    if let Err(err) = copied {
        // Only the temporary copy this call made is removed.
        let _ = std::fs::remove_dir_all(&temp);
        return Err(err);
    }

    let mut old_copy = None;
    let mut moved_to: Option<PathBuf> = None;
    if exists {
        let old_dir = skills
            .parent()
            .unwrap_or(&project_abs)
            .join(OLD_COPIES)
            .join("skills");
        // The old copy holds the person's own edits, so it must stay inside
        // the project too. Checked before anything is made or moved.
        if !stays_inside(&old_dir, &project_abs) {
            let _ = std::fs::remove_dir_all(&temp);
            return Err(CopyError::Overlap(format!(
                "The folder for old copies ({OLD_COPIES}) leads outside the project."
            )));
        }
        let moved = std::fs::create_dir_all(&old_dir).and_then(|_| {
            let mut target = old_dir.join(format!("{name}-{}", stamp.as_secs()));
            let mut extra = 1;
            while std::fs::symlink_metadata(&target).is_ok() {
                extra += 1;
                target = old_dir.join(format!("{name}-{}-{extra}", stamp.as_secs()));
            }
            std::fs::rename(&dest, &target).map(|_| target)
        });
        match moved {
            Ok(target) => {
                let parent = dir.rsplit_once('/').map(|(parent, _)| parent).unwrap_or("");
                old_copy = Some(format!(
                    "{parent}/{OLD_COPIES}/skills/{}",
                    target.file_name().unwrap_or_default().to_string_lossy()
                ));
                moved_to = Some(target);
            }
            Err(err) => {
                let _ = std::fs::remove_dir_all(&temp);
                return Err(err.into());
            }
        }
    }
    if let Err(err) = std::fs::rename(&temp, &dest) {
        if let Some(old) = &moved_to {
            let _ = std::fs::rename(old, &dest);
        }
        let _ = std::fs::remove_dir_all(&temp);
        return Err(err.into());
    }
    let outcome = if old_copy.is_some() {
        CopyOutcome::Replaced
    } else {
        CopyOutcome::Copied
    };
    Ok(in_project(destination, old_copy, outcome))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordEntry {
    /// `my-skills`, or `github:owner/repo`.
    pub source: String,
    pub hash: String,
    /// YYYY-MM-DD.
    pub added: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Record {
    #[serde(default)]
    skills: BTreeMap<String, RecordEntry>,
}

/// Today as YYYY-MM-DD, in UTC.
pub fn today() -> String {
    let days = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_secs() / 86_400)
        .unwrap_or(0) as i64;
    // Days since 1970-01-01 to a calendar date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// The record file for an agent, relative to the project.
pub fn record_rel_path(agent: &str) -> Option<String> {
    agent_skills_dir(agent).map(|dir| format!("{dir}/.toolshelf.json"))
}

/// What the record file says. A bad or missing file is an empty record.
pub fn read_record(text: &str) -> BTreeMap<String, RecordEntry> {
    serde_json::from_str::<Record>(text.trim().trim_start_matches('\u{feff}'))
        .map(|record| record.skills)
        .unwrap_or_default()
}

fn read_record_file(project: &Path, agent: &str) -> BTreeMap<String, RecordEntry> {
    record_rel_path(agent)
        .and_then(|rel| std::fs::read_to_string(project.join(rel)).ok())
        .map(|text| read_record(&text))
        .unwrap_or_default()
}

/// Write one skill into the project's record file: its name, where it came
/// from, the hash of the copy, and the date. Never a path.
pub fn record_skill(
    project: &Path,
    agent: &str,
    name: &str,
    source: &str,
    hash: &str,
    added: &str,
) -> Result<(), String> {
    let rel = record_rel_path(agent)
        .ok_or_else(|| format!("Tool Shelf does not know where '{agent}' keeps a project's skills."))?;
    if name.trim().is_empty() || name.contains('/') || name.contains('\\') {
        return Err(format!("'{name}' is not a skill folder name."));
    }
    let mut record = read_record_file(project, agent);
    record.insert(
        name.to_string(),
        RecordEntry {
            source: source.to_string(),
            hash: hash.to_string(),
            added: added.to_string(),
        },
    );
    let path = project.join(rel);
    let mut text = serde_json::to_string_pretty(&Record { skills: record })
        .map_err(|err| err.to_string())?;
    text.push('\n');
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| format!("The disk refused: {err}"))?;
    }
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, text)
        .and_then(|_| std::fs::rename(&temp, &path))
        .map_err(|err| format!("The disk refused: {err}"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillState {
    /// Added from the shelf, and neither side has changed since.
    Current,
    /// The shelf's copy changed since this one was added. The project's did not.
    OutOfDate,
    /// The project's copy was edited after it was added.
    ChangedInProject,
    /// Not added by Tool Shelf: no entry in the record.
    NotFromShelf,
}

impl SkillState {
    pub fn as_str(self) -> &'static str {
        match self {
            SkillState::Current => "current",
            SkillState::OutOfDate => "out_of_date",
            SkillState::ChangedInProject => "changed_in_project",
            SkillState::NotFromShelf => "not_from_shelf",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectSkill {
    /// The skill folder's name.
    pub name: String,
    /// Where it is, relative to the project, written with `/`.
    pub folder: String,
    pub state: SkillState,
    /// What the record says it came from, when it has an entry.
    pub source: Option<String>,
}

/// The skill folders directly inside a project's skills folder, by name.
fn skill_dirs(skills: &Path) -> Vec<(String, PathBuf)> {
    let Ok(entries) = std::fs::read_dir(skills) else {
        return Vec::new();
    };
    let mut found: Vec<(String, PathBuf)> = entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            !name.starts_with('.')
                && !is_link(entry)
                && entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false)
                && skill_file(&entry.path()).is_some()
        })
        .map(|entry| (entry.file_name().to_string_lossy().to_string(), entry.path()))
        .collect();
    found.sort();
    found
}

/// The shelf entry with a copy on this computer that a project folder came from.
pub fn shelf_copy<'a>(shelf_tools: &'a [Tool], name: &str) -> Option<&'a Tool> {
    shelf_tools.iter().find(|tool| {
        !tool.local_path.trim().is_empty()
            && (slug(&tool.name) == slug(name)
                || Path::new(&tool.local_path)
                    .file_name()
                    .is_some_and(|folder| folder.to_string_lossy().eq_ignore_ascii_case(name)))
    })
}

fn state_of(folder: &Path, entry: Option<&RecordEntry>, shelf_hash: Option<&str>) -> SkillState {
    let Some(entry) = entry else {
        return SkillState::NotFromShelf;
    };
    if tree_hash(folder).ok().as_deref() != Some(entry.hash.as_str()) {
        return SkillState::ChangedInProject;
    }
    match shelf_hash {
        Some(hash) if hash != entry.hash => SkillState::OutOfDate,
        _ => SkillState::Current,
    }
}

/// Every skill folder in the project's skills folder for `agent`, with where it
/// stands against the record and the shelf. A project edit counts before a
/// shelf change, so an update never overwrites the person's own edits unasked.
pub fn project_status(project: &Path, agent: &str, shelf_tools: &[Tool]) -> Vec<ProjectSkill> {
    let Some(dir) = agent_skills_dir(agent) else {
        return Vec::new();
    };
    let record = read_record_file(project, agent);
    skill_dirs(&project.join(dir))
        .into_iter()
        .map(|(name, folder)| {
            let entry = record.get(&name);
            let shelf_hash = shelf_copy(shelf_tools, &name)
                .and_then(|tool| tree_hash(Path::new(&tool.local_path)).ok());
            ProjectSkill {
                state: state_of(&folder, entry, shelf_hash.as_deref()),
                folder: format!("{dir}/{name}"),
                source: entry.map(|entry| entry.source.clone()),
                name,
            }
        })
        .collect()
}

/// For the router: is this shelf skill already in the project, and how does
/// that copy stand? One of `no`, `current`, `out_of_date`, `changed_in_project`.
/// Looks in every confirmed agent's skills folder. Reads only. A copy with no
/// record is `current` when it matches the shelf's own copy and
/// `changed_in_project` otherwise, so nothing is overwritten unasked.
pub fn in_project(project: &Path, tool: &Tool) -> &'static str {
    let shelf_hash = (!tool.local_path.trim().is_empty())
        .then(|| tree_hash(Path::new(&tool.local_path)).ok())
        .flatten();
    for agent in AGENTS {
        let Some(dir) = agent_skills_dir(agent) else {
            continue;
        };
        let record = read_record_file(project, agent);
        for (name, folder) in skill_dirs(&project.join(dir)) {
            let same_skill = slug(&name) == slug(&tool.name)
                || Path::new(&tool.local_path)
                    .file_name()
                    .is_some_and(|own| own.to_string_lossy().eq_ignore_ascii_case(&name));
            if !same_skill {
                continue;
            }
            let state = match record.get(&name) {
                Some(entry) => state_of(&folder, Some(entry), shelf_hash.as_deref()),
                None if shelf_hash.is_some() && tree_hash(&folder).ok() == shelf_hash => {
                    SkillState::Current
                }
                None => SkillState::ChangedInProject,
            };
            return state.as_str();
        }
    }
    "no"
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct Tmp(PathBuf);

    impl Tmp {
        fn new() -> Self {
            let n = COUNTER.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!(
                "toolshelf-project-{}-{n}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Tmp(dir)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// A skill folder with a SKILL.md, a nested file and a script.
    fn make_skill(root: &Path, name: &str, body: &str) -> PathBuf {
        let dir = root.join(name);
        write(&dir.join("SKILL.md"), body);
        write(&dir.join("scripts").join("run.py"), "print('hi')\n");
        write(&dir.join("notes").join("a.txt"), "alpha");
        dir
    }

    fn project() -> Tmp {
        Tmp::new()
    }

    fn shelf_tool(name: &str, local: &Path) -> Tool {
        serde_json::from_value(serde_json::json!({
            "name": name, "kind": "skill", "mine": true,
            "local_path": local.to_string_lossy(),
        }))
        .unwrap()
    }

    #[cfg(windows)]
    #[test]
    fn a_skills_folder_that_leads_outside_the_project_is_refused_and_nothing_is_made_there() {
        let shelf = Tmp::new();
        let proj = project();
        let outside = Tmp::new();
        let src = make_skill(shelf.path(), "probe", "# probe\n");
        let target = outside.path().join("claude_target");
        std::fs::create_dir_all(&target).unwrap();
        let link = proj.path().join(".claude");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&target)
            .output()
            .expect("mklink runs");
        assert!(made.status.success(), "junction not made: {}", String::from_utf8_lossy(&made.stderr));

        let err = copy_skill(&src, proj.path(), "claude-code", false).unwrap_err();
        assert!(matches!(err, CopyError::Overlap(_)), "{err}");
        assert!(
            std::fs::read_dir(&target).unwrap().next().is_none(),
            "nothing may be created outside the project"
        );
    }

    #[cfg(windows)]
    #[test]
    fn an_old_copies_folder_that_leads_outside_the_project_stops_the_replace() {
        let shelf = Tmp::new();
        let proj = project();
        let outside = Tmp::new();
        let src = make_skill(shelf.path(), "swap", "# shelf version\n");
        let dest = proj.path().join(".claude/skills/swap");
        write(&dest.join("SKILL.md"), "# the project's edited version\n");
        let target = outside.path().join("far");
        std::fs::create_dir_all(&target).unwrap();
        let link = proj.path().join(".claude").join(".toolshelf-old");
        let made = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(&link)
            .arg(&target)
            .output()
            .expect("mklink runs");
        assert!(made.status.success(), "junction not made: {}", String::from_utf8_lossy(&made.stderr));

        let err = copy_skill(&src, proj.path(), "claude-code", true).unwrap_err();
        assert!(matches!(err, CopyError::Overlap(_)), "{err}");
        assert!(
            std::fs::read_dir(&target).unwrap().next().is_none(),
            "the old copy must not be moved outside the project"
        );
        // The project's copy is still in place, untouched, and no temp copy is left.
        assert_eq!(
            std::fs::read_to_string(dest.join("SKILL.md")).unwrap(),
            "# the project's edited version\n"
        );
        let left: Vec<String> = std::fs::read_dir(proj.path().join(".claude/skills"))
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(left, vec!["swap"]);
    }

    #[test]
    fn each_confirmed_agent_has_its_own_skills_folder() {
        assert_eq!(agent_skills_dir("claude-code"), Some(".claude/skills"));
        assert_eq!(agent_skills_dir("codex"), Some(".agents/skills"));
        assert_eq!(agent_skills_dir("cursor"), Some(".cursor/skills"));
        assert_eq!(agent_skills_dir("some-new-agent"), None);
        assert_eq!(agent_skills_dir(""), None);
        for agent in AGENTS {
            assert!(agent_skills_dir(agent).is_some(), "{agent}");
        }
    }

    #[test]
    fn the_tree_hash_follows_content_and_paths_and_skips_git_and_node_modules() {
        let tmp = Tmp::new();
        let one = make_skill(tmp.path(), "one", "# One\n");
        let two = make_skill(tmp.path(), "two", "# One\n");
        let base = tree_hash(&one).unwrap();
        assert_eq!(base.len(), 64);
        assert_eq!(base, tree_hash(&two).unwrap(), "same files, same hash");

        write(&two.join(".git").join("HEAD"), "ref");
        write(&two.join("node_modules").join("x").join("y.js"), "1");
        assert_eq!(base, tree_hash(&two).unwrap(), ".git and node_modules do not count");

        write(&two.join("notes").join("a.txt"), "alpha!");
        assert_ne!(base, tree_hash(&two).unwrap(), "a changed byte changes it");
        write(&two.join("notes").join("a.txt"), "alpha");
        assert_eq!(base, tree_hash(&two).unwrap());

        std::fs::rename(two.join("notes").join("a.txt"), two.join("notes").join("b.txt")).unwrap();
        assert_ne!(base, tree_hash(&two).unwrap(), "a renamed file changes it");

        // Moving a byte from one file's end to the next file's start is a change.
        let left = tmp.path().join("left");
        write(&left.join("a"), "bc");
        write(&left.join("b"), "d");
        let right = tmp.path().join("right");
        write(&right.join("a"), "b");
        write(&right.join("b"), "cd");
        assert_ne!(tree_hash(&left).unwrap(), tree_hash(&right).unwrap());
        assert!(tree_hash(&tmp.path().join("missing")).is_err());
    }

    #[test]
    fn a_fresh_copy_lands_in_the_agents_folder_and_matches_the_source() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "photo-skill", "# Photo\n");
        write(&src.join(".git").join("config"), "x");
        write(&src.join("node_modules").join("m.js"), "x");

        let report = copy_skill(&src, proj.path(), "claude-code", false).unwrap();
        assert_eq!(report.outcome, CopyOutcome::Copied);
        assert_eq!(report.files, 3);
        assert_eq!(report.name, "photo-skill");
        assert_eq!(report.destination, ".claude/skills/photo-skill");
        assert_eq!(report.old_copy, None);
        let dest = proj.path().join(".claude").join("skills").join("photo-skill");
        assert!(dest.join("SKILL.md").is_file());
        assert_eq!(std::fs::read_to_string(dest.join("scripts").join("run.py")).unwrap(), "print('hi')\n");
        assert!(!dest.join(".git").exists() && !dest.join("node_modules").exists());
        assert_eq!(report.hash, tree_hash(&src).unwrap());
        assert_eq!(report.hash, tree_hash(&dest).unwrap());
        let leftovers: Vec<_> = std::fs::read_dir(dest.parent().unwrap())
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(leftovers, ["photo-skill"], "no temp folders are left behind");

        let other = copy_skill(&src, proj.path(), "codex", false).unwrap();
        assert_eq!(other.destination, ".agents/skills/photo-skill");
        assert!(proj.path().join(".agents/skills/photo-skill/SKILL.md").is_file());
    }

    #[test]
    fn copying_an_identical_skill_again_touches_nothing() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "same", "# Same\n");
        copy_skill(&src, proj.path(), "claude-code", false).unwrap();
        let again = copy_skill(&src, proj.path(), "claude-code", true).unwrap();
        assert_eq!(again.outcome, CopyOutcome::AlreadyCurrent);
        assert_eq!(again.old_copy, None);
        assert!(!proj.path().join(".claude/.toolshelf-old").exists());
    }

    #[test]
    fn a_different_copy_is_a_conflict_and_nothing_is_touched() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "clash", "# Shelf version\n");
        let dest = proj.path().join(".claude/skills/clash");
        write(&dest.join("SKILL.md"), "# The project's own version\n");
        let err = copy_skill(&src, proj.path(), "claude-code", false).unwrap_err();
        assert!(matches!(err, CopyError::Conflict(_)), "{err:?}");
        assert_eq!(std::fs::read_to_string(dest.join("SKILL.md")).unwrap(), "# The project's own version\n");
        assert!(!dest.join("scripts").exists());
        assert!(!proj.path().join(".claude/.toolshelf-old").exists());
        assert_eq!(std::fs::read_dir(proj.path().join(".claude/skills")).unwrap().count(), 1);
    }

    #[test]
    fn replacing_moves_the_old_copy_aside_and_keeps_its_bytes() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "swap", "# Shelf version\n");
        let dest = proj.path().join(".claude/skills/swap");
        write(&dest.join("SKILL.md"), "# The project's own version\n");
        write(&dest.join("mine.txt"), "my edit");

        let report = copy_skill(&src, proj.path(), "claude-code", true).unwrap();
        assert_eq!(report.outcome, CopyOutcome::Replaced);
        assert_eq!(report.hash, tree_hash(&dest).unwrap());
        assert_eq!(report.hash, tree_hash(&src).unwrap());
        assert!(!dest.join("mine.txt").exists());

        let old = report.old_copy.expect("the old copy is reported");
        assert!(old.starts_with(".claude/.toolshelf-old/skills/swap-"), "{old}");
        // Old copies live beside the skills folder, never inside it, so no agent can load one.
        assert!(!proj.path().join(".claude/skills/.toolshelf-old").exists());
        let inside: Vec<String> = std::fs::read_dir(proj.path().join(".claude/skills"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .collect();
        assert_eq!(inside, ["swap"], "{inside:?}");
        let moved = proj.path().join(&old);
        assert_eq!(std::fs::read_to_string(moved.join("SKILL.md")).unwrap(), "# The project's own version\n");
        assert_eq!(std::fs::read_to_string(moved.join("mine.txt")).unwrap(), "my edit");
        assert!(!old.contains(':') && !old.starts_with('/'), "never an absolute path: {old}");
    }

    #[test]
    fn each_agents_old_copies_sit_beside_its_own_skills_folder() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "swap", "# Shelf version\n");
        for (agent, parent) in [("claude-code", ".claude"), ("codex", ".agents"), ("cursor", ".cursor")] {
            let dest = proj.path().join(parent).join("skills/swap");
            write(&dest.join("SKILL.md"), "mine");
            let report = copy_skill(&src, proj.path(), agent, true).unwrap();
            let old = report.old_copy.unwrap();
            assert!(old.starts_with(&format!("{parent}/.toolshelf-old/skills/swap-")), "{agent}: {old}");
            assert_eq!(std::fs::read_to_string(proj.path().join(&old).join("SKILL.md")).unwrap(), "mine");
            assert!(!proj.path().join(parent).join("skills/.toolshelf-old").exists(), "{agent}");
        }
    }

    #[test]
    fn replacing_twice_in_one_second_keeps_both_old_copies() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "twice", "# Shelf\n");
        let dest = proj.path().join(".claude/skills/twice");
        write(&dest.join("SKILL.md"), "first edit");
        let first = copy_skill(&src, proj.path(), "claude-code", true).unwrap();
        write(&dest.join("SKILL.md"), "second edit");
        let second = copy_skill(&src, proj.path(), "claude-code", true).unwrap();
        assert_ne!(first.old_copy, second.old_copy);
        let kept = |report: &CopyReport| {
            std::fs::read_to_string(proj.path().join(report.old_copy.as_ref().unwrap()).join("SKILL.md")).unwrap()
        };
        assert_eq!(kept(&first), "first edit");
        assert_eq!(kept(&second), "second edit");
    }

    #[test]
    fn a_copy_that_does_not_match_the_source_is_an_error_and_leaves_nothing() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "broken", "# Broken\n");
        let err = copy_inner(&src, proj.path(), "claude-code", false, &|copy: &Path| {
            std::fs::write(copy.join("SKILL.md"), "tampered").unwrap();
        })
        .unwrap_err();
        assert!(matches!(err, CopyError::HashMismatch(_)), "{err:?}");
        assert!(err.to_string().to_lowercase().contains("does not match"), "{err}");
        let skills = proj.path().join(".claude/skills");
        assert!(!skills.join("broken").exists());
        assert_eq!(std::fs::read_dir(&skills).unwrap().count(), 0, "no temp folder is left");
    }

    #[test]
    fn a_failed_replace_keeps_the_projects_copy_in_place() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "keepme", "# Shelf\n");
        let dest = proj.path().join(".claude/skills/keepme");
        write(&dest.join("SKILL.md"), "mine");
        let err = copy_inner(&src, proj.path(), "claude-code", true, &|copy: &Path| {
            std::fs::write(copy.join("SKILL.md"), "tampered").unwrap();
        })
        .unwrap_err();
        assert!(matches!(err, CopyError::HashMismatch(_)));
        assert_eq!(std::fs::read_to_string(dest.join("SKILL.md")).unwrap(), "mine");
        assert!(!proj.path().join(".claude/.toolshelf-old").exists());
    }

    #[test]
    fn the_record_holds_names_hashes_and_dates_and_no_paths() {
        let proj = project();
        let hash = "a".repeat(64);
        record_skill(proj.path(), "claude-code", "one", "my-skills", &hash, "2026-12-15").unwrap();
        record_skill(proj.path(), "claude-code", "two", "github:acme/skills", &hash, "2026-12-16").unwrap();
        record_skill(proj.path(), "claude-code", "one", "my-skills", &"b".repeat(64), "2026-12-17").unwrap();
        let file = proj.path().join(".claude/skills/.toolshelf.json");
        let text = std::fs::read_to_string(&file).unwrap();
        let project_text = proj.path().to_string_lossy().to_string();
        assert!(!text.contains(&project_text), "{text}");
        assert!(!text.contains("\\\\") && !text.contains(":/") && !text.contains(":\\"), "{text}");
        let record = read_record(&text);
        assert_eq!(record.len(), 2);
        assert_eq!(record["one"].hash, "b".repeat(64), "a later copy updates the entry");
        assert_eq!(record["one"].added, "2026-12-17");
        assert_eq!(record["two"].source, "github:acme/skills");
        let raw: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(raw["skills"]["two"]["added"].is_string());
        assert_eq!(record_rel_path("codex").as_deref(), Some(".agents/skills/.toolshelf.json"));

        assert!(read_record("junk").is_empty());
        assert!(read_record("").is_empty());
        assert!(record_skill(proj.path(), "nope", "x", "my-skills", &hash, "2026-12-15").is_err());
        let day = today();
        assert_eq!(day.len(), 10, "{day}");
        assert_eq!(&day[4..5], "-");
        assert!(day.starts_with("20"), "{day}");
    }

    #[test]
    fn a_skill_in_the_project_is_in_one_of_four_states() {
        let shelf = Tmp::new();
        let proj = project();
        let skills = proj.path().join(".claude/skills");
        let hash_and_record = |name: &str, source_dir: &Path| {
            let report = copy_skill(source_dir, proj.path(), "claude-code", false).unwrap();
            record_skill(proj.path(), "claude-code", name, "my-skills", &report.hash, "2026-12-15").unwrap();
        };
        let current = make_skill(shelf.path(), "current-skill", "# C\n");
        let stale = make_skill(shelf.path(), "stale-skill", "# S\n");
        let edited = make_skill(shelf.path(), "edited-skill", "# E\n");
        let both = make_skill(shelf.path(), "both-skill", "# B\n");
        for (name, dir) in [
            ("current-skill", &current),
            ("stale-skill", &stale),
            ("edited-skill", &edited),
            ("both-skill", &both),
        ] {
            hash_and_record(name, dir);
        }
        // The shelf moved on for stale and both; the project moved on for edited and both.
        write(&stale.join("SKILL.md"), "# S v2\n");
        write(&both.join("SKILL.md"), "# B v2\n");
        write(&skills.join("edited-skill").join("SKILL.md"), "# E my change\n");
        write(&skills.join("both-skill").join("SKILL.md"), "# B my change\n");
        // One the person made themselves, plus noise that is not a skill.
        write(&skills.join("homemade").join("SKILL.md"), "# Mine\n");
        write(&skills.join("notes-only").join("readme.txt"), "not a skill");
        // Old copies: one in the old place inside the skills folder, one beside it.
        write(&skills.join(".toolshelf-old").join("x-1").join("SKILL.md"), "# old\n");
        write(&proj.path().join(".claude/.toolshelf-old/skills/y-1/SKILL.md"), "# older\n");

        let tools = vec![
            shelf_tool("current-skill", &current),
            shelf_tool("stale-skill", &stale),
            shelf_tool("edited-skill", &edited),
            shelf_tool("both-skill", &both),
        ];
        let status = project_status(proj.path(), "claude-code", &tools);
        let state = |name: &str| status.iter().find(|s| s.name == name).map(|s| s.state);
        assert_eq!(state("current-skill"), Some(SkillState::Current));
        assert_eq!(state("stale-skill"), Some(SkillState::OutOfDate));
        assert_eq!(state("edited-skill"), Some(SkillState::ChangedInProject));
        assert_eq!(state("both-skill"), Some(SkillState::ChangedInProject), "the project's edits come first");
        assert_eq!(state("homemade"), Some(SkillState::NotFromShelf));
        assert_eq!(status.len(), 5, "only skill folders count: {status:?}");
        let names: Vec<&str> = status.iter().map(|s| s.name.as_str()).collect();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(names, sorted, "stable order");
        assert_eq!(status[0].folder, ".claude/skills/both-skill");
        assert_eq!(status.iter().find(|s| s.name == "homemade").unwrap().source, None);
        assert_eq!(
            status.iter().find(|s| s.name == "stale-skill").unwrap().source.as_deref(),
            Some("my-skills")
        );
        assert!(project_status(proj.path(), "nope", &tools).is_empty());
        assert!(project_status(&proj.path().join("missing"), "claude-code", &tools).is_empty());
    }

    #[test]
    fn a_recorded_skill_with_no_shelf_copy_is_current_until_the_project_changes_it() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "web-skill", "# W\n");
        let report = copy_skill(&src, proj.path(), "claude-code", false).unwrap();
        record_skill(proj.path(), "claude-code", "web-skill", "github:acme/skills", &report.hash, "2026-12-15").unwrap();
        let status = project_status(proj.path(), "claude-code", &[]);
        assert_eq!(status[0].state, SkillState::Current);
        write(&proj.path().join(".claude/skills/web-skill/extra.md"), "x");
        let status = project_status(proj.path(), "claude-code", &[]);
        assert_eq!(status[0].state, SkillState::ChangedInProject);
    }

    #[test]
    fn the_router_can_ask_whether_a_skill_is_already_in_the_project() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "ask-skill", "# A\n");
        let tool = shelf_tool("Ask Skill", &src);
        assert_eq!(in_project(proj.path(), &tool), "no");
        assert_eq!(in_project(&proj.path().join("missing"), &tool), "no");

        let report = copy_skill(&src, proj.path(), "claude-code", false).unwrap();
        // Copied by hand, no record: identical to the shelf copy counts as current.
        assert_eq!(in_project(proj.path(), &tool), "current");
        record_skill(proj.path(), "claude-code", "ask-skill", "my-skills", &report.hash, "2026-12-15").unwrap();
        assert_eq!(in_project(proj.path(), &tool), "current");

        write(&src.join("SKILL.md"), "# A v2\n");
        assert_eq!(in_project(proj.path(), &tool), "out_of_date");
        write(&proj.path().join(".claude/skills/ask-skill/SKILL.md"), "# mine\n");
        assert_eq!(in_project(proj.path(), &tool), "changed_in_project");

        // Found under another agent's folder too.
        let other = project();
        copy_skill(&src, other.path(), "codex", false).unwrap();
        assert_eq!(in_project(other.path(), &tool), "current");
    }

    #[test]
    fn the_path_guards_refuse_before_anything_is_written() {
        let shelf = Tmp::new();
        let proj = project();
        let src = make_skill(shelf.path(), "guard", "# G\n");

        let err = copy_skill(&src, &proj.path().join("missing"), "claude-code", false).unwrap_err();
        assert!(matches!(err, CopyError::NoProject(_)), "{err:?}");
        let err = copy_skill(&shelf.path().join("nope"), proj.path(), "claude-code", false).unwrap_err();
        assert!(matches!(err, CopyError::NoSource(_)), "{err:?}");
        let plain = shelf.path().join("plain");
        write(&plain.join("readme.txt"), "no skill file");
        let err = copy_skill(&plain, proj.path(), "claude-code", false).unwrap_err();
        assert!(matches!(err, CopyError::NoSource(_)), "{err:?}");
        let err = copy_skill(&src, proj.path(), "mystery-agent", false).unwrap_err();
        assert!(matches!(err, CopyError::UnknownAgent(_)), "{err:?}");
        assert!(!proj.path().join(".claude").exists(), "nothing was created");

        // The skill is already the project's own copy.
        let inside = make_skill(&proj.path().join(".claude/skills"), "guard", "# G\n");
        let err = copy_skill(&inside, proj.path(), "claude-code", true).unwrap_err();
        assert!(matches!(err, CopyError::Overlap(_)), "{err:?}");

        // The source holds the project, so the copy would land inside the source.
        let around = make_skill(shelf.path(), "around", "# A\n");
        let nested_project = around.join("sub-project");
        std::fs::create_dir_all(&nested_project).unwrap();
        let err = copy_skill(&around, &nested_project, "claude-code", false).unwrap_err();
        assert!(matches!(err, CopyError::Overlap(_)), "{err:?}");
        assert!(!nested_project.join(".claude").exists());

        // The source sits inside the folder it would be copied to.
        let dest_holder = proj.path().join(".agents/skills/hold");
        let inner = make_skill(&dest_holder, "hold", "# H\n");
        let err = copy_skill(&inner, proj.path(), "codex", true).unwrap_err();
        assert!(matches!(err, CopyError::Overlap(_)), "{err:?}");
        assert!(dest_holder.join("hold/SKILL.md").is_file(), "nothing was moved");
    }
}
