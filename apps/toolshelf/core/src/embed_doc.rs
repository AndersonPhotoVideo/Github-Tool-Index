//! Chunks the retrieval model embeds for one shelf entry.
//!
//! Several chunking methods sit side by side. Search ranks each method on
//! its own and fuses those ranks. `build.rs` and the runtime share this
//! recipe, so a list loaded later is embedded the same way as the vectors
//! baked into the binary.

pub const RECIPE: &str = "chunks-v4";

pub const LEGACY: u8 = 0;
pub const WHOLE: u8 = 1;
pub const STRUCTURE: u8 = 2;
pub const RECURSIVE: u8 = 3;
pub const SLIDING: u8 = 4;
pub const SENTENCE: u8 = 5;
pub const SEMANTIC: u8 = 6;
pub const HIERARCHY: u8 = 7;
/// One `use_when` phrase on its own. Search compares a request with each
/// phrase, which the longer chunks blur together.
pub const NEED: u8 = 8;

#[derive(Clone, Debug)]
pub struct Piece {
    pub method: u8,
    pub text: String,
}

pub struct EntryText<'a> {
    pub name: &'a str,
    pub category: &'a str,
    pub summary: &'a str,
    pub description: &'a str,
    pub details: &'a str,
    pub how_used: &'a str,
    pub use_cases: &'a str,
    pub build_ideas: &'a str,
    pub keywords: &'a str,
    pub topics: &'a str,
    pub outcomes: &'a str,
    /// One phrase per line.
    pub use_when: &'a str,
}

/// The original one-text recipe. It stays as its own method so the older
/// signal is still one of the ranks that get fused.
pub fn embed_document(
    name: &str,
    category: &str,
    description: &str,
    cases: &str,
    outcomes: &str,
    use_when: &str,
) -> String {
    clip(
        &format!("{name}\n{category}\n{description}\n{cases}\n{outcomes}\n{use_when}"),
        1800,
    )
}

pub fn pieces(entry: &EntryText<'_>) -> Vec<Piece> {
    let mut out = Vec::new();
    let legacy = embed_document(
        entry.name,
        entry.category,
        entry.description,
        entry.use_cases,
        entry.outcomes,
        entry.use_when,
    );
    if !legacy.trim().is_empty() {
        out.push(Piece {
            method: LEGACY,
            text: legacy,
        });
    }
    let whole = whole_text(entry);
    if !whole.trim().is_empty() {
        out.push(Piece {
            method: WHOLE,
            text: clip(&whole, 1800),
        });
    }
    for (label, text) in fields(entry) {
        let text = text.trim();
        if text.is_empty() {
            continue;
        }
        out.push(Piece {
            method: STRUCTURE,
            text: clip(&format!("{label}: {text}"), 700),
        });
        out.push(Piece {
            method: HIERARCHY,
            text: clip(&format!("{} / {label}: {text}", entry.name), 700),
        });
        if let Some(sentence) = sentences(text).into_iter().next() {
            out.push(Piece {
                method: HIERARCHY,
                text: clip(
                    &format!("{} / {label} / {sentence}", entry.name),
                    400,
                ),
            });
        }
    }
    out.push(Piece {
        method: HIERARCHY,
        text: format!("tool: {}", entry.name),
    });
    for text in recursive(&whole, 0) {
        out.push(Piece {
            method: RECURSIVE,
            text,
        });
    }
    for text in sliding(&whole, 320, 160, 4) {
        out.push(Piece {
            method: SLIDING,
            text,
        });
    }
    let sentences = sentences(&whole);
    for window in sentence_windows(&sentences, 3) {
        out.push(Piece {
            method: SENTENCE,
            text: clip(&window, 500),
        });
    }
    for group in semantic_groups(&sentences) {
        out.push(Piece {
            method: SEMANTIC,
            text: clip(&group, 700),
        });
    }
    // An entry with no phrases, such as a person's own skill, is compared by
    // its summary.
    let needs = if entry.use_when.trim().is_empty() {
        entry.summary
    } else {
        entry.use_when
    };
    for need in needs.lines() {
        out.push(Piece {
            method: NEED,
            text: clip(&need.to_lowercase(), 400),
        });
    }
    out.retain(|piece| !piece.text.trim().is_empty());
    cap(&mut out, LEGACY, 1);
    cap(&mut out, WHOLE, 1);
    cap(&mut out, STRUCTURE, 6);
    cap(&mut out, RECURSIVE, 3);
    cap(&mut out, SLIDING, 2);
    cap(&mut out, SENTENCE, 2);
    cap(&mut out, SEMANTIC, 2);
    cap(&mut out, HIERARCHY, 6);
    cap(&mut out, NEED, 8);
    out
}

fn cap(pieces: &mut Vec<Piece>, method: u8, keep: usize) {
    let mut seen = 0;
    pieces.retain(|piece| {
        if piece.method != method {
            return true;
        }
        seen += 1;
        seen <= keep
    });
}

fn whole_text(entry: &EntryText<'_>) -> String {
    let mut parts = Vec::new();
    for (label, text) in fields(entry) {
        let text = text.trim();
        if !text.is_empty() {
            parts.push(format!("{label}: {text}"));
        }
    }
    parts.join("\n")
}

fn fields<'a>(entry: &'a EntryText<'a>) -> [(&'a str, &'a str); 11] {
    [
        ("name", entry.name),
        ("summary", entry.summary),
        ("description", entry.description),
        ("details", entry.details),
        ("how used", entry.how_used),
        ("use cases", entry.use_cases),
        ("build ideas", entry.build_ideas),
        ("keywords", entry.keywords),
        ("topics", entry.topics),
        ("outcomes", entry.outcomes),
        ("use when", entry.use_when),
    ]
}

fn recursive(text: &str, depth: usize) -> Vec<String> {
    let text = text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    if text.len() <= 420 || depth >= 3 {
        return vec![clip(text, 420)];
    }
    let mut mid = text.len() / 2;
    while mid > 0 && !text.is_char_boundary(mid) {
        mid -= 1;
    }
    let mut split = mid;
    if let Some(rel) = text[mid..].find(['\n', '.', ' ']) {
        split = mid + rel;
    }
    while split > 0 && !text.is_char_boundary(split) {
        split -= 1;
    }
    if split == 0 || split >= text.len() {
        return vec![clip(text, 420)];
    }
    let overlap = 60.min(split);
    let mut left_end = split + overlap;
    while left_end < text.len() && !text.is_char_boundary(left_end) {
        left_end += 1;
    }
    let mut right_start = split.saturating_sub(overlap);
    while right_start > 0 && !text.is_char_boundary(right_start) {
        right_start -= 1;
    }
    let mut out = recursive(&text[..left_end.min(text.len())], depth + 1);
    out.extend(recursive(&text[right_start..], depth + 1));
    if out.len() > 6 {
        out.truncate(6);
    }
    out
}

fn sliding(text: &str, window: usize, step: usize, cap: usize) -> Vec<String> {
    let text = text.trim();
    if text.is_empty() {
        return Vec::new();
    }
    if text.len() <= window {
        return vec![text.to_string()];
    }
    let mut out = Vec::new();
    let mut start = 0;
    while start < text.len() && out.len() < cap {
        while start > 0 && start < text.len() && !text.is_char_boundary(start) {
            start += 1;
        }
        let mut end = (start + window).min(text.len());
        while end > start && !text.is_char_boundary(end) {
            end -= 1;
        }
        if end <= start {
            break;
        }
        out.push(text[start..end].trim().to_string());
        if end == text.len() {
            break;
        }
        start += step;
    }
    out.retain(|part| !part.is_empty());
    out
}

fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        current.push(ch);
        if matches!(ch, '.' | '!' | '?' | '\n') && current.trim().len() > 20 {
            out.push(current.trim().to_string());
            current.clear();
        }
    }
    if current.trim().len() > 20 {
        out.push(current.trim().to_string());
    }
    if out.is_empty() && !text.trim().is_empty() {
        out.push(clip(text.trim(), 400));
    }
    if out.len() > 8 {
        out.truncate(8);
    }
    out
}

fn sentence_windows(sentences: &[String], cap: usize) -> Vec<String> {
    if sentences.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for index in 0..sentences.len() {
        if out.len() >= cap {
            break;
        }
        let start = index.saturating_sub(1);
        let end = (index + 2).min(sentences.len());
        out.push(sentences[start..end].join(" "));
    }
    out
}

/// Group adjacent sentences that share content words. That is the semantic
/// cut for a short catalog entry: a new chunk starts when the next sentence
/// stops talking about the same words.
fn semantic_groups(sentences: &[String]) -> Vec<String> {
    if sentences.is_empty() {
        return Vec::new();
    }
    let mut groups: Vec<Vec<&str>> = Vec::new();
    let mut current: Vec<&str> = vec![&sentences[0]];
    for sentence in sentences.iter().skip(1) {
        let previous = *current.last().unwrap_or(&"");
        if jaccard(previous, sentence) >= 0.12 {
            current.push(sentence);
        } else {
            groups.push(std::mem::take(&mut current));
            current.push(sentence);
        }
    }
    if !current.is_empty() {
        groups.push(current);
    }
    groups
        .into_iter()
        .take(4)
        .map(|group| group.join(" "))
        .collect()
}

fn jaccard(left: &str, right: &str) -> f32 {
    let mut a = Vec::new();
    let mut b = Vec::new();
    for word in words(left) {
        if !a.contains(&word) {
            a.push(word);
        }
    }
    for word in words(right) {
        if !b.contains(&word) {
            b.push(word);
        }
    }
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let shared = a.iter().filter(|word| b.contains(word)).count();
    shared as f32 / (a.len() + b.len() - shared) as f32
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.len() >= 4)
        .map(|word| word.to_lowercase())
        .collect()
}

fn clip(text: &str, max: usize) -> String {
    let mut end = max.min(text.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].trim().to_string()
}

/// Order-sensitive fingerprint of the chunk recipe and every chunk.
pub fn fingerprint(pieces: &[Piece]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in RECIPE.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash ^= 0xff;
    hash = hash.wrapping_mul(0x100000001b3);
    for piece in pieces {
        hash ^= u64::from(piece.method);
        hash = hash.wrapping_mul(0x100000001b3);
        for byte in piece.text.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
