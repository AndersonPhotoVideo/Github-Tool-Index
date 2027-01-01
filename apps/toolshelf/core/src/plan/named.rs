//! Tools the person names in their own goal: "a scene in Blender".

use super::*;
use crate::pc_scan::WELL_KNOWN;

/// What a goal says about particular tools.
#[derive(Debug, Default)]
pub(super) struct Asked {
    /// Tools to use, as places in the tool list, in the order they are named.
    pub(super) named: Vec<usize>,
    /// Tools ruled out: "without Blender".
    pub(super) refused: Vec<usize>,
    /// Well-known programs named in the goal that the shelf does not have.
    pub(super) missing: Vec<String>,
    /// The goal without those names. The "MCP" in "Blender MCP" is a name,
    /// not a job.
    pub(super) job: String,
}

/// Names that are also everyday words or phrases. Such a name counts when it
/// is written like a name ("Cursor") or used like one ("code in cursor").
const EVERYDAY: &[&str] = &[
    "agent reach", "browser use", "chatterbox", "chroma", "codex", "cursor", "find skills",
    "goad", "graft", "hermes", "houdini", "instant meshes", "last 30 days", "lovable",
    "material maker", "open notebook", "plausible", "shannon", "sherlock", "sliver", "stripe",
    "task observer", "tremor", "vibe trading", "voxel tools", "whisper", "world creator",
    "world machine",
];

/// Everyday words for things and qualities. "a sofa with fabric" is never the
/// tool, so these have to be written like a name.
const THINGS: &[&str] = &[
    "audition", "awesome", "basalt", "brag", "craft anything", "diagram design", "exegol",
    "fabric", "hallmark", "handy", "harper", "harvey", "headroom", "heretic", "humanizer",
    "i have adhd", "illustrator", "impeccable", "kronos", "no ai slop", "nuclei", "obsidian",
    "odysseus", "onyx", "orca", "paperclip", "photon", "pi", "pinecone", "ponytail", "strata",
    "superpowers", "switchyard", "system design 101", "the forge", "vane",
];

const USE: &[&str] = &["use", "using", "via", "with", "in"];
const ARTICLES: &[&str] = &["a", "an", "the", "my", "any"];

struct Word {
    text: String,
    start: usize,
    end: usize,
}

fn words_of(text: &str) -> Vec<Word> {
    let mut words: Vec<Word> = Vec::new();
    for (at, letter) in text.char_indices().filter(|(_, letter)| letter.is_alphanumeric()) {
        let end = at + letter.len_utf8();
        match words.last_mut() {
            Some(word) if word.end == at => {
                word.text.extend(letter.to_lowercase());
                word.end = end;
            }
            _ => words.push(Word { text: letter.to_lowercase().collect(), start: at, end }),
        }
    }
    words
}

#[derive(Clone)]
enum Is {
    Tool(usize),
    Missing(&'static str),
}

struct Name {
    parts: Vec<String>,
    is: Is,
    /// The shelf writes it with a capital.
    capital: bool,
    everyday: bool,
    thing: bool,
}

impl Name {
    fn new(name: &str, is: Is, own: bool) -> Self {
        let parts: Vec<String> = words_of(name).into_iter().map(|word| word.text).collect();
        let plain = parts.join(" ");
        let thing = own || THINGS.contains(&plain.as_str());
        Name {
            capital: name.starts_with(char::is_uppercase),
            everyday: thing || EVERYDAY.contains(&plain.as_str()),
            thing,
            parts,
            is,
        }
    }

    /// How many words of the goal this name covers from `at`: "Next.js" is
    /// two, "nextjs" is one.
    fn covers(&self, words: &[Word], at: usize) -> Option<usize> {
        let same = |word: &Word, part: &String| word.text == *part;
        let split = words.get(at..at + self.parts.len());
        if split.is_some_and(|split| split.iter().zip(&self.parts).all(|(word, part)| same(word, part))) {
            return Some(self.parts.len());
        }
        let joined = self.parts.concat();
        (joined.len() >= 5 && words[at].text == joined).then_some(1)
    }
}

/// Every name to look for. A name's note in brackets is not part of it, and
/// the tool that is called exactly that comes before one that is not.
fn names(tools: &[Tool]) -> Vec<Name> {
    let mut names = Vec::new();
    let mut noted = Vec::new();
    for (index, tool) in tools.iter().enumerate().filter(|(_, tool)| usable(tool)) {
        match tool.name.split_once(" (") {
            Some((short, _)) => noted.push(Name::new(short, Is::Tool(index), tool.mine)),
            None => names.push(Name::new(&tool.name, Is::Tool(index), tool.mine)),
        }
        if tool.name == "ComfyUI" {
            names.push(Name::new("Comfy UI", Is::Tool(index), false));
        }
    }
    names.append(&mut noted);
    for program in WELL_KNOWN {
        let on_shelf = tools.iter().position(|tool| tool.name.eq_ignore_ascii_case(program));
        let is = on_shelf.map_or(Is::Missing(program), Is::Tool);
        names.push(Name::new(program, is.clone(), false));
        if let Some(short) = program.strip_prefix("Adobe ") {
            names.push(Name::new(short, is, false));
        }
    }
    names.retain(|name| !name.parts.is_empty());
    names
}

/// The goal around one name.
struct Around<'a> {
    goal: &'a str,
    words: &'a [Word],
    from: usize,
    to: usize,
}

impl Around<'_> {
    /// The word `back` places before the name; 1 is the nearest.
    fn before(&self, back: usize) -> &str {
        self.from.checked_sub(back).map_or("", |at| self.words[at].text.as_str())
    }

    fn after(&self) -> &str {
        self.words.get(self.to).map_or("", |word| word.text.as_str())
    }

    /// What stands between two neighbouring words: a space, a comma.
    fn gap(&self, left: usize) -> &str {
        &self.goal[self.words[left].end..self.words[left + 1].start]
    }

    fn capital(&self, at: usize) -> bool {
        self.goal[self.words[at].start..].starts_with(char::is_uppercase)
    }

    /// Written like a name: a capital the sentence did not ask for, and not
    /// part of a longer name ("Raspberry Pi", "Sherlock Holmes") or a title.
    fn written_as_a_name(&self) -> bool {
        if self.from == 0 || !self.capital(self.from) {
            return false;
        }
        let joined = |left: usize| self.gap(left).trim().is_empty();
        let left = joined(self.from - 1) && self.capital(self.from - 1) && !USE.contains(&self.before(1));
        let right = self.to < self.words.len() && joined(self.to - 1) && self.capital(self.to);
        !left && !right
    }

    /// Used like a tool: "with stripe", but not "with stripe patterns".
    fn used_as_a_tool(&self) -> bool {
        const NEXT: &[&str] = &["", "and", "or", "to", "for", "in", "on", "so", "that", "then", "as"];
        let ends = self.to < self.words.len() && !self.gap(self.to - 1).trim().is_empty();
        USE.contains(&self.before(1)) && (ends || NEXT.contains(&self.after()))
    }

    /// "the superpowers skill".
    fn called_a_tool(&self) -> bool {
        ["skill", "skills", "plugin", "mcp", "cli"].contains(&self.after())
            && !["a", "an"].contains(&self.before(1))
    }

    fn is_a_name(&self, name: &Name) -> bool {
        !name.everyday
            || (name.capital && self.written_as_a_name())
            || (!name.thing && self.used_as_a_tool())
            || self.called_a_tool()
    }

    /// The nearest words before the name, without "the" or "my".
    fn lead(&self) -> (&str, &str) {
        let skip = usize::from(ARTICLES.contains(&self.before(1)));
        (self.before(1 + skip), self.before(2 + skip))
    }

    /// "without Blender", "instead of Blender", "don't use Blender".
    fn ruled_out(&self) -> bool {
        const NO: &[&str] = &["without", "no", "not", "never", "avoid", "except"];
        let (near, far) = self.lead();
        let dont = far == "t" || NO.contains(&far);
        NO.contains(&near)
            || matches!((far, near), ("instead", "of") | ("rather", "than") | ("other", "than"))
            || (dont && matches!(near, "use" | "using" | "want"))
    }

    /// "a Figma clone", "an app like Figma": what to copy, not what to use.
    fn compared(&self) -> bool {
        let (near, far) = self.lead();
        let hyphen_like = self.after() == "like" && self.gap(self.to - 1) == "-";
        matches!(near, "like" | "replace" | "replacing" | "versus" | "vs" | "than")
            || matches!(
                (far, near),
                ("alternative", "to") | ("similar", "to") | ("clone", "of") | ("copy", "of") | ("inspired", "by")
            )
            || ["clone", "alternative", "alternatives", "replacement", "competitor"].contains(&self.after())
            || hyphen_like
    }
}

/// Read the tools a goal names, to use or to leave out.
pub(super) fn asked_for(tools: &[Tool], goal: &str) -> Asked {
    let words = words_of(goal);
    let names = names(tools);
    let mut asked = Asked::default();
    let mut kept_from = 0;
    let mut last_refused = None;
    let mut at = 0;
    while at < words.len() {
        let mut best: Option<(usize, &Name)> = None;
        for name in &names {
            let Some(count) = name.covers(&words, at) else { continue };
            let around = Around { goal, words: &words, from: at, to: at + count };
            if best.is_none_or(|(most, _)| count > most) && around.is_a_name(name) {
                best = Some((count, name));
            }
        }
        let Some((count, name)) = best else {
            at += 1;
            continue;
        };
        let around = Around { goal, words: &words, from: at, to: at + count };
        // "without Blender or Houdini" rules out both.
        let also_refused = at >= 2 && last_refused == Some(at - 1) && matches!(around.before(1), "or" | "nor");
        at += count;
        if around.compared() {
            continue;
        }
        let refused = also_refused || around.ruled_out();
        match &name.is {
            Is::Tool(index) => {
                let list = if refused { &mut asked.refused } else { &mut asked.named };
                if !list.contains(index) {
                    list.push(*index);
                }
            }
            Is::Missing(program) if !refused && !asked.missing.iter().any(|seen| seen == program) => {
                asked.missing.push(program.to_string());
            }
            Is::Missing(_) => {}
        }
        if refused {
            last_refused = Some(at);
        }
        asked.job.push_str(&goal[kept_from..words[around.from].start]);
        kept_from = words[at - 1].end;
    }
    asked.job.push_str(&goal[kept_from..]);
    asked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundled_tools;

    fn names(goal: &str) -> Vec<String> {
        let tools = bundled_tools();
        asked_for(&tools, goal).named.iter().map(|at| tools[*at].name.clone()).collect()
    }

    fn refused(goal: &str) -> Vec<String> {
        let tools = bundled_tools();
        asked_for(&tools, goal).refused.iter().map(|at| tools[*at].name.clone()).collect()
    }

    #[test]
    fn a_tool_in_the_goal_is_found_however_it_is_typed() {
        for (goal, want) in [
            ("Model a stylized 3D scene in Blender", vec!["Blender"]),
            ("make a product render in blender", vec!["Blender"]),
            ("use Blender's sculpt mode", vec!["Blender"]),
            ("edit a podcast with FFmpeg and Whisper", vec!["FFmpeg", "Whisper"]),
            ("a site in nextjs", vec!["Next.js"]),
            ("a site in Next.js, with three.js", vec!["Next.js", "three.js"]),
            ("make pictures in comfy ui", vec!["ComfyUI"]),
            ("write code in cursor", vec!["Cursor"]),
            ("take payments with stripe", vec!["Stripe"]),
            ("plan this with the superpowers skill", vec!["superpowers"]),
            ("Use Cursor to fix my code", vec!["Cursor"]),
        ] {
            assert_eq!(names(goal), want, "{goal}");
        }
    }

    #[test]
    fn the_longest_name_wins() {
        assert_eq!(names("use Blender MCP to build a castle"), ["Blender MCP"]);
        assert_eq!(names("use Blender and Blender MCP"), ["Blender", "Blender MCP"]);
        assert_eq!(names("control unreal with Unreal MCP"), ["Unreal MCP"]);
    }

    #[test]
    fn an_ordinary_word_is_not_a_tool() {
        for goal in [
            "build a custom cursor for my website",
            "make a fabric texture for a sofa",
            "Model A Fabric Sofa",
            "make an app because i have adhd",
            "show sales from the last 30 days",
            "build a robot with a Raspberry Pi",
            "Raspberry Pi weather station",
            "a handy app for lists",
            "a shirt with stripe patterns",
            "a story about Sherlock Holmes",
            "a game where the hero has superpowers",
            "an awesome lovable app",
            "sculpt open hands",
            "build a voice studio",
            "find an illustrator for my book",
        ] {
            assert_eq!(names(goal), Vec::<String>::new(), "{goal}");
            let tools = bundled_tools();
            assert_eq!(asked_for(&tools, goal).missing, Vec::<String>::new(), "{goal}");
        }
    }

    #[test]
    fn a_tool_to_copy_or_replace_is_not_one_to_use() {
        for goal in [
            "build a Figma clone",
            "a free alternative to Figma",
            "a Figma alternative",
            "build a design app like Figma",
            "a Figma-like editor",
            "replace Zapier in my business",
        ] {
            assert_eq!(names(goal), Vec::<String>::new(), "{goal}");
            assert_eq!(refused(goal), Vec::<String>::new(), "{goal}");
        }
    }

    #[test]
    fn a_tool_the_goal_rules_out_is_refused() {
        for (goal, want) in [
            ("make a 3D scene without Blender", vec!["Blender"]),
            ("make a 3D scene, don't use Blender", vec!["Blender"]),
            ("make a 3D scene without Blender or Houdini", vec!["Blender", "Houdini"]),
        ] {
            assert_eq!(refused(goal), want, "{goal}");
            assert_eq!(names(goal), Vec::<String>::new(), "{goal}");
        }
        let goal = "make a 3D scene in Houdini instead of Blender";
        assert_eq!(names(goal), ["Houdini"]);
        assert_eq!(refused(goal), ["Blender"]);
    }

    #[test]
    fn a_well_known_program_the_shelf_lacks_is_reported() {
        let mut tools = bundled_tools();
        let missing = |tools: &[Tool], goal: &str| asked_for(tools, goal).missing;
        // The shelf may gain this one later; the test must not care.
        tools.retain(|tool| tool.name != "Adobe Photoshop");
        assert_eq!(missing(&tools, "retouch photos in photoshop"), ["Adobe Photoshop"]);
        assert_eq!(missing(&tools, "retouch photos in Adobe Photoshop"), ["Adobe Photoshop"]);
        assert_eq!(missing(&tools, "retouch photos without photoshop"), Vec::<String>::new());
        tools[0].name = "Adobe Photoshop".into();
        assert_eq!(missing(&tools, "retouch photos in photoshop"), Vec::<String>::new());
        assert_eq!(asked_for(&tools, "retouch photos in photoshop").named, [0]);
    }

    #[test]
    fn the_job_is_the_goal_without_the_names() {
        let tools = bundled_tools();
        let job = asked_for(&tools, "use Blender MCP to build a castle").job;
        assert!(!job.to_lowercase().contains("mcp"), "{job}");
        assert!(job.contains("castle"), "{job}");
        // A tool to copy stays in: it says what the job is.
        assert!(asked_for(&tools, "build a Figma clone").job.contains("Figma"));
    }

    /// A skill from the person's own folders can be called anything.
    #[test]
    fn the_persons_own_skill_needs_to_be_called_a_skill() {
        let mut tools = bundled_tools();
        tools[0].name = "watch".into();
        tools[0].mine = true;
        assert!(asked_for(&tools, "build an app to watch birds").named.is_empty());
        assert_eq!(asked_for(&tools, "use the watch skill on this clip").named, [0]);
    }
}
