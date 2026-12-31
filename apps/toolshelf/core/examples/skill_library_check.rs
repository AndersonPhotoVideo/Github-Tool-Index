//! A read-only check of a skills folder against the shelf, and one copy test.
//!
//! `cargo run -p shelf-core --example skill_library_check -- <skills folder> [skill name]`
//!
//! 1. Scans the folder (read only) and says how many skills merge onto a shelf
//!    skill, how many share a name with an app, tool or other non-skill entry,
//!    and how many are new.
//! 2. When a skill name is given, copies that skill into a temporary project for
//!    each agent, prints where it went and how many files, and checks that the
//!    record file holds no drive letter and no user folder. The temporary
//!    project is removed at the end.

use shelf_core::project::{copy_skill, record_skill, today, AGENTS};
use shelf_core::{bundled_tools, my_skills, Tool};
use std::path::Path;

fn counts(folder: &Path) {
    let skills = my_skills::scan(folder);
    let shelf: Vec<Tool> = bundled_tools();
    let mut onto_skill = 0;
    let mut beside_other = 0;
    let mut new = 0;
    let mut clashes: Vec<String> = Vec::new();
    for skill in &skills {
        let key = my_skills::slug(&skill.name);
        let same: Vec<&Tool> = shelf.iter().filter(|tool| my_skills::slug(&tool.name) == key).collect();
        if same.iter().any(|tool| tool.kind == "skill") {
            onto_skill += 1;
        } else if let Some(other) = same.first() {
            beside_other += 1;
            clashes.push(format!("{} (shelf kind: {})", skill.name, other.kind));
        } else {
            new += 1;
        }
    }
    println!("skills found: {}", skills.len());
    println!("  merge onto a checked shelf skill: {onto_skill}");
    println!("  share a name with a non-skill shelf entry (added as '<name> (your skill)'): {beside_other}");
    for line in &clashes {
        println!("    - {line}");
    }
    println!("  new to the shelf: {new}");
}

fn copy_check(folder: &Path, wanted: &str) {
    let skills = my_skills::scan(folder);
    let skill = skills
        .iter()
        .find(|skill| skill.name.eq_ignore_ascii_case(wanted) || skill.folder_name().eq_ignore_ascii_case(wanted))
        .unwrap_or_else(|| panic!("no skill called {wanted} in {}", folder.display()));
    let project = std::env::temp_dir().join(format!("toolshelf-copy-check-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&project);
    std::fs::create_dir_all(&project).unwrap();
    println!("source folder (read only): {}", skill.folder.display());
    for agent in AGENTS {
        let report = copy_skill(&skill.folder, &project, agent, false).expect("copy");
        record_skill(&project, agent, &report.name, "my-skills", &report.hash, &today()).expect("record");
        let record_rel = shelf_core::project::record_rel_path(agent).unwrap();
        let record = std::fs::read_to_string(project.join(&record_rel)).unwrap();
        let user = std::env::var("USERNAME").unwrap_or_default();
        let has_drive = record.as_bytes().windows(2).any(|pair| pair[0].is_ascii_alphabetic() && pair[1] == b':');
        let has_user = !user.is_empty() && record.to_lowercase().contains(&user.to_lowercase());
        let again = copy_skill(&skill.folder, &project, agent, false).expect("second copy");
        println!(
            "{agent}: outcome={:?} destination={} files={} hash={}...",
            report.outcome,
            report.destination,
            report.files,
            &report.hash[..12]
        );
        println!(
            "  record file {record_rel}: drive letter inside: {has_drive}, user folder inside: {has_user}; second copy outcome={:?}",
            again.outcome
        );
        assert!(!has_drive && !has_user, "the record holds a path: {record}");
        assert!(!record.contains('\\') || !record.contains(':'), "{record}");
    }
    println!("record text (claude-code):\n{}", std::fs::read_to_string(project.join(".claude/skills/.toolshelf.json")).unwrap());
    let _ = std::fs::remove_dir_all(&project);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(folder) = args.first() else {
        eprintln!("usage: skill_library_check <skills folder> [skill name]");
        std::process::exit(2);
    };
    counts(Path::new(folder));
    if let Some(name) = args.get(1) {
        copy_check(Path::new(folder), name);
    }
}
