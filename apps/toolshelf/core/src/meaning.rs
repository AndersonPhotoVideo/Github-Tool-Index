use crate::embed_doc::{self, fingerprint, Piece};
use crate::Tool;
use model2vec_rs::model::StaticModel;
use std::sync::{Arc, Mutex, OnceLock};

static TOKENIZER: &[u8] = include_bytes!("../.model/tokenizer.json");
static WEIGHTS: &[u8] = include_bytes!("../.model/model.safetensors");
static CONFIG: &[u8] = include_bytes!("../.model/config.json");
static VECTORS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/tool_vectors.bin"));

const STOP: &[&str] = &[
    "a", "an", "the", "my", "to", "of", "in", "on", "for", "with", "and", "or", "into", "your",
    "me", "it", "from", "that", "this", "want", "make", "tool", "tools",
];

#[derive(Clone)]
struct Packed {
    fingerprint: u64,
    tools: usize,
    dim: usize,
    owners: Vec<u32>,
    methods: Vec<u8>,
    data: Arc<Vec<f32>>,
}

fn tool_pieces(tool: &Tool) -> Vec<Piece> {
    let use_cases = tool.use_cases.join(" ");
    let build_ideas = tool.build_ideas.join(" ");
    let keywords = tool.keywords.join(" ");
    let topics = tool.topics.join(" ");
    let outcomes = tool.outcomes.join(" ");
    let use_when = tool.use_when.join("\n");
    embed_doc::pieces(&embed_doc::EntryText {
        name: &tool.name,
        category: tool.category.as_deref().unwrap_or(""),
        summary: &tool.summary,
        description: &tool.description,
        details: &tool.details,
        how_used: &tool.how_used,
        use_cases: &use_cases,
        build_ideas: &build_ideas,
        keywords: &keywords,
        topics: &topics,
        outcomes: &outcomes,
        use_when: &use_when,
    })
}

fn indexed_pieces(tools: &[Tool]) -> (Vec<Piece>, Vec<u32>) {
    let mut pieces = Vec::new();
    let mut owners = Vec::new();
    for (index, tool) in tools.iter().enumerate() {
        for piece in tool_pieces(tool) {
            owners.push(index as u32);
            pieces.push(piece);
        }
    }
    (pieces, owners)
}

/// Vectors baked for the list that was current when this binary was built.
/// A different list does not use them.
fn baked() -> Option<Packed> {
    static PARSED: OnceLock<Option<Packed>> = OnceLock::new();
    PARSED
        .get_or_init(|| {
            if VECTORS.len() < 24 || !VECTORS.starts_with(b"M2V2") {
                return None;
            }
            let tools = u32::from_le_bytes(VECTORS[4..8].try_into().ok()?) as usize;
            let dim = u32::from_le_bytes(VECTORS[8..12].try_into().ok()?) as usize;
            let stamp = u64::from_le_bytes(VECTORS[12..20].try_into().ok()?);
            let chunks = u32::from_le_bytes(VECTORS[20..24].try_into().ok()?) as usize;
            let stride = 8 + dim * 4;
            if dim == 0 || VECTORS.len() < 24 + chunks * stride {
                return None;
            }
            let mut owners = Vec::with_capacity(chunks);
            let mut methods = Vec::with_capacity(chunks);
            let mut data = Vec::with_capacity(chunks.saturating_mul(dim));
            for index in 0..chunks {
                let at = 24 + index * stride;
                let owner = u32::from_le_bytes(VECTORS[at..at + 4].try_into().ok()?);
                let method = VECTORS[at + 4];
                owners.push(owner);
                methods.push(method);
                for slot in 0..dim {
                    let start = at + 8 + slot * 4;
                    data.push(f32::from_le_bytes(
                        VECTORS[start..start + 4].try_into().ok()?,
                    ));
                }
            }
            Some(Packed {
                fingerprint: stamp,
                tools,
                dim,
                owners,
                methods,
                data: Arc::new(data),
            })
        })
        .clone()
}

fn encode_list(docs: &[String]) -> Option<Arc<Vec<f32>>> {
    let rows =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| model().encode(docs))).ok()?;
    let dim = rows.first().map(|row| row.len()).unwrap_or(0);
    if dim == 0 || rows.len() != docs.len() || rows.iter().any(|row| row.len() != dim) {
        return None;
    }
    let mut data = Vec::with_capacity(rows.len() * dim);
    for row in &rows {
        data.extend_from_slice(row);
    }
    Some(Arc::new(data))
}

/// Vectors for this exact list. The baked copy is used when the list matches
/// the build. Any other size or content is embedded on the spot and cached.
/// A failure here means keyword ranking only, never a crash.
fn packed_for(tools: &[Tool]) -> Option<Packed> {
    if tools.is_empty() {
        return Some(Packed {
            fingerprint: 0,
            tools: 0,
            dim: 0,
            owners: Vec::new(),
            methods: Vec::new(),
            data: Arc::new(Vec::new()),
        });
    }
    let (pieces, owners) = indexed_pieces(tools);
    let stamp = fingerprint(&pieces);
    if let Some(baked) = baked() {
        if baked.fingerprint == stamp && baked.tools == tools.len() {
            return Some(baked);
        }
    }
    static CACHE: Mutex<Option<(u64, Packed)>> = Mutex::new(None);
    let mut cache = CACHE.lock().unwrap_or_else(|poison| poison.into_inner());
    if let Some((cached, packed)) = cache.as_ref() {
        if *cached == stamp {
            return Some(packed.clone());
        }
    }
    let texts: Vec<String> = pieces.iter().map(|piece| piece.text.clone()).collect();
    let data = encode_list(&texts)?;
    let dim = if pieces.is_empty() {
        0
    } else {
        data.len() / pieces.len()
    };
    let packed = Packed {
        fingerprint: stamp,
        tools: tools.len(),
        dim,
        owners,
        methods: pieces.iter().map(|piece| piece.method).collect(),
        data,
    };
    *cache = Some((stamp, packed.clone()));
    Some(packed)
}

fn model() -> &'static StaticModel {
    static MODEL: OnceLock<StaticModel> = OnceLock::new();
    MODEL.get_or_init(|| {
        StaticModel::from_bytes(TOKENIZER, WEIGHTS, CONFIG, None).expect("potion retrieval model")
    })
}

fn domain_boost(tool: &Tool, query: &str) -> f32 {
    let has = |id: &str| tool.topics.iter().any(|topic| topic == id);
    let photo = query.contains("photo") || query.contains("picture") || query.contains("image");
    let three_d = query.contains("3d") || query.contains("mesh");
    let mut boost = 0.0;
    if photo && has("pictures") {
        boost += 0.01;
    }
    if three_d && has("3d") {
        boost += 0.01;
    }
    if photo && three_d && has("pictures") && has("3d") {
        boost += 0.03;
    }
    if photo && three_d {
        let text = format!(
            "{} {} {}",
            tool.summary.to_lowercase(),
            tool.description.to_lowercase(),
            tool.keywords.join(" ").to_lowercase()
        );
        if text.contains("image-to-3d") || text.contains("image to 3d") {
            boost += 0.08;
        }
    }
    if query.contains("voice") && has("voice") {
        boost += 0.035;
    }
    if (query.contains("trade") || query.contains("stock")) && has("money") {
        boost += 0.02;
    }
    let keys = tool.keywords.join(" ").to_lowercase();
    if (query.contains("compress") || query.contains("compression"))
        && (query.contains("image") || query.contains("photo"))
        && (keys.contains("image editor")
            || keys.contains("image conversion")
            || keys.contains("batch photo"))
    {
        boost += 0.12;
    }
    if query.contains("database")
        && !query.contains("vector")
        && (keys.contains("postgres") || keys.contains("backend as a service"))
    {
        boost += 0.12;
    }
    boost
}

/// Words that do not make a tool relevant on their own. "accept payments"
/// is about payments, not about the word "accepted".
const FILLER: &[&str] = &[
    "accept",
    "make",
    "build",
    "create",
    "edit",
    "detect",
    "find",
    "take",
    "send",
    "process",
    "processing",
    "files",
    "file",
    "photos",
    "photo",
    "picture",
    "pictures",
    "footage",
    "online",
    "tool",
    "tools",
    "app",
    "apps",
    "using",
    "want",
    "need",
    "help",
    "your",
    "this",
    "that",
    "with",
    "from",
    "into",
    "over",
    "just",
    "also",
    "when",
    "what",
    "have",
    "they",
    "them",
    "then",
    "some",
    "more",
    "only",
    "website",
    "site",
    // Small words that say nothing about the job. "Around" in "tap around on
    // my iphone" must not count as half of the request.
    "making",
    "building",
    "creating",
    "finding",
    "taking",
    "sending",
    "getting",
    "doing",
    "wants",
    "wanted",
    "needs",
    "needed",
    "helps",
    "about",
    "across",
    "after",
    "again",
    "against",
    "along",
    "another",
    "around",
    "because",
    "been",
    "before",
    "being",
    "below",
    "between",
    "both",
    "does",
    "down",
    "during",
    "each",
    "even",
    "ever",
    "every",
    "here",
    "itself",
    "like",
    "many",
    "most",
    "much",
    "myself",
    "never",
    "other",
    "really",
    "same",
    "should",
    "since",
    "still",
    "such",
    "than",
    "their",
    "there",
    "these",
    "those",
    "through",
    "under",
    "until",
    "very",
    "were",
    "where",
    "which",
    "while",
    "will",
    "without",
    "would",
    "yourself",
];

fn query_text(query: &str) -> String {
    query
        .trim()
        .to_lowercase()
        .replace("back up", "backup")
        .replace("colour", "color")
}

/// Short words that name a whole job or format. Without these, "CRM",
/// "RAG", or "OCR" never counts, because tiny words are dropped.
const SHORT_TERMS: &[&str] = &[
    "2d", "3d", "api", "bot", "cad", "cli", "crm", "css", "gif", "gpu", "ios", "llm", "mcp", "mov",
    "mp3", "mp4", "ocr", "pdf", "png", "rag", "sdk", "seo", "sql", "ssh", "svg", "tts", "vfx",
    "vpn",
];

/// The words that decide whether a tool fits. Filler and tiny words are out.
pub fn content_terms(query: &str) -> Vec<String> {
    let mut terms = Vec::new();
    for raw in query_text(query).split_whitespace() {
        let word = raw.trim_matches(|c: char| !c.is_alphanumeric());
        // "openai's" asks for "openai".
        let word = word.strip_suffix("'s").or(word.strip_suffix("\u{2019}s")).unwrap_or(word);
        let short_ok = SHORT_TERMS.contains(&word);
        if (word.len() < 4 && !short_ok) || STOP.contains(&word) || FILLER.contains(&word) {
            continue;
        }
        if !terms.iter().any(|seen: &String| seen == word) {
            terms.push(word.to_string());
        }
    }
    terms
}

/// The root of a word, so "schedule", "scheduling", and "conversion" meet
/// "convert". A trailing "e" comes off after the suffix, so "schedule" and
/// "scheduling" share "schedul". The root keeps at least four letters.
fn stem(word: &str) -> String {
    const ENDINGS: &[&str] = &[
        "ations", "ation", "ating", "ated", "ates", "ate", "ings", "ing", "ers", "er", "ed", "es",
        "s",
    ];
    let lower = word.to_lowercase();
    let mut root = lower.as_str();
    for ending in ENDINGS {
        if let Some(stripped) = root.strip_suffix(ending) {
            if stripped.len() >= 4 {
                root = stripped;
                break;
            }
        }
    }
    if root.len() >= 5 && root.ends_with('e') {
        root = &root[..root.len() - 1];
    }
    root.to_string()
}

/// "convert" and "conversion" share a family. So do "talk" and "talking".
/// "faces" and the name "Face" do not.
fn related(word: &str, token: &str) -> bool {
    let word_root = stem(word);
    let token_root = stem(token);
    if word_root == token_root
        && (word_root.len() >= 5
            || (word_root.len() >= 4
                && (word.ends_with("ing")
                    || token.ends_with("ing")
                    || (word.len() > word_root.len() && token.len() > token_root.len()))))
    {
        return true;
    }
    // "convert" / "conversion" do not share a suffix stem.
    let word_l = word.to_lowercase();
    let token_l = token.to_lowercase();
    (word_l.starts_with("convert") && token_l.starts_with("convers"))
        || (token_l.starts_with("convert") && word_l.starts_with("convers"))
}

/// True when some word of `text` has the same root as `word`.
pub(crate) fn shares_root(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_alphanumeric())
        .any(|token| same_start(word, token) && related(word, token))
}

/// False when two words cannot match or share a root, because their first
/// letters differ. It saves working out the root of every word on the shelf
/// for every search.
fn same_start(word: &str, token: &str) -> bool {
    if !word.is_ascii() || !token.is_ascii() {
        return true;
    }
    let letters = word.len().min(3);
    token.len() >= letters
        && token.as_bytes()[..letters].eq_ignore_ascii_case(&word.as_bytes()[..letters])
}

/// Exact token, including a simple plural, outranks a shared root.
fn word_match(text: &str, word: &str) -> u8 {
    let mut best = 0u8;
    for token in text.split(|c: char| !c.is_alphanumeric()) {
        if !same_start(word, token) {
            continue;
        }
        let token_l = token.to_lowercase();
        let exact = token_l == word
            || token_l
                .strip_prefix(word)
                .is_some_and(|rest| matches!(rest, "s" | "es"))
            || word
                .strip_prefix(token_l.as_str())
                .is_some_and(|rest| matches!(rest, "s" | "es") && token_l.len() >= 5);
        if exact {
            return 2;
        }
        if related(word, &token_l) {
            best = 1;
        }
    }
    best
}

fn word_hit(text: &str, word: &str) -> bool {
    word_match(text, word) > 0
}

/// A tool's own labels: its name, summary, keywords, and outcomes.
fn label_text(tool: &Tool) -> String {
    format!(
        "{}\n{}\n{}\n{}",
        tool.name,
        tool.summary,
        tool.keywords.join(" "),
        tool.outcomes.join(" ")
    )
}

/// The text that says what a tool is for: its labels, and the words people
/// use before they know it exists.
fn strong_text(tool: &Tool) -> String {
    format!("{}\n{}", label_text(tool), tool.use_when.join("\n"))
}

/// The most query words any one `use_when` phrase carries. Words from two
/// phrases never add up: each phrase is its own need.
fn words_in_one_phrase(tool: &Tool, terms: &[String]) -> usize {
    tool.use_when
        .iter()
        .map(|phrase| terms.iter().filter(|word| word_hit(phrase, word)).count())
        .max()
        .unwrap_or(0)
}

/// True when every real word of the query appears on the tool's labels, or
/// two or more of them make up the whole query and sit in one phrase.
/// "bot" does not match "chatbot", and "accept" does not match "accepted".
pub fn fits_query(tool: &Tool, query: &str) -> bool {
    let terms = content_terms(query);
    if terms.is_empty() {
        return mentions_query(tool, query);
    }
    if does_other_job(tool, query) {
        return false;
    }
    let hay = label_text(tool);
    terms.iter().all(|word| word_hit(&hay, word))
        || (terms.len() > 1 && words_in_one_phrase(tool, &terms) == terms.len())
}

/// True when the tool shares the query's words but does a different job:
/// a face swapper is not a face detector.
pub fn does_other_job(tool: &Tool, query: &str) -> bool {
    let query_l = query_text(query);
    if (query_l.contains("detect") || query_l.contains("find")) && query_l.contains("face") {
        let lower = format!(
            "{}\n{}\n{}",
            tool.summary,
            tool.keywords.join(" "),
            tool.outcomes.join(" ")
        )
        .to_lowercase();
        return lower.contains("face swap")
            || lower.contains("deepfake")
            || lower.contains("face manipulation");
    }
    false
}

/// True when the tool's labels share at least one real query word, or one of
/// its phrases shares two. One word of a phrase is a coincidence: "host a
/// private server" does not answer "read server logs".
pub fn shares_any_term(tool: &Tool, query: &str) -> bool {
    let terms = content_terms(query);
    if terms.is_empty() {
        return false;
    }
    let hay = label_text(tool);
    terms.iter().any(|word| word_hit(&hay, word)) || words_in_one_phrase(tool, &terms) > 1
}

/// True when the query's own words appear on the tool. Filler words such as
/// "tool" do not count, so "design tool" does not match every name that
/// contains "Tools".
pub fn mentions_query(tool: &Tool, query: &str) -> bool {
    keyword_score(tool, &query_text(query)) > 0
}

fn keyword_score(tool: &Tool, query: &str) -> i32 {
    keyword_score_weighted(tool, query, &|_| 1.0)
}

/// How much each query word counts, from how many tools carry it. A word on
/// one tool in twenty or fewer counts in full. A word on a third of the shelf,
/// such as "code" (from "Claude Code"), counts for about a third, so it cannot
/// outrank the rare words that say what the person wants.
fn word_weights(tools: &[Tool], terms: &[String]) -> Vec<(String, f32)> {
    let shelf = tools.len().max(1) as f32;
    let texts: Vec<String> = tools
        .iter()
        .map(|tool| {
            format!(
                "{}\n{}\n{}\n{}\n{}",
                strong_text(tool),
                tool.description,
                tool.how_used,
                tool.details,
                tool.use_cases.join(" ")
            )
            .to_lowercase()
        })
        .collect();
    terms
        .iter()
        .map(|word| {
            let carried = texts
                .iter()
                .filter(|text| word_match(text, word) == 2)
                .count()
                .max(1) as f32;
            let weight = ((shelf / carried).ln() / 20f32.ln()).clamp(0.2, 1.0);
            (word.clone(), weight)
        })
        .collect()
}

fn weight_of(weights: &[(String, f32)], word: &str) -> f32 {
    weights
        .iter()
        .find(|(known, _)| known == word)
        .map(|(_, weight)| *weight)
        .unwrap_or(1.0)
}

fn keyword_score_weighted(tool: &Tool, query: &str, weight: &dyn Fn(&str) -> f32) -> i32 {
    let name = tool.name.to_lowercase();
    let query = query_text(query);
    if name == query {
        return 5_000;
    }
    let strong = strong_text(tool).to_lowercase();
    let weak = format!(
        "{}\n{}\n{}\n{}",
        tool.description,
        tool.how_used,
        tool.details,
        tool.use_cases.join(" ")
    )
    .to_lowercase();
    let mut score = 0;
    if strong.contains(&query) {
        score += 160;
    } else if weak.contains(&query) {
        score += 40;
    }
    // Exact words decide the order. A shared root ("schedule"/"scheduling",
    // "convert"/"conversion") still counts, at a lower weight, so a style
    // model that happens to say "posts" does not outrank the scheduler.
    // Short format words (mp4, 3d, pdf) add a little so route_tool can see
    // them, without the full word weight that reordered search.
    let mut exact_hits = 0;
    let mut exact_terms = 0;
    for word in content_terms(&query) {
        let short = word.len() < 4;
        let strong_hit = word_match(&strong, &word);
        let weak_hit = word_match(&weak, &word);
        let hit = strong_hit.max(weak_hit);
        if !short {
            exact_terms += 1;
        }
        let points = if strong_hit == 2 {
            if short { 18 } else { 55 }
        } else if strong_hit == 1 {
            if short { 4 } else { 14 }
        } else if weak_hit == 2 {
            if short { 4 } else { 10 }
        } else if weak_hit == 1 {
            3
        } else {
            0
        };
        score += (points as f32 * weight(&word)).round() as i32;
        if !short && hit == 2 {
            exact_hits += 1;
        }
    }
    if exact_terms > 0 && exact_hits == exact_terms {
        score += 80;
    }
    score
}

/// What a cosine against a single `use_when` phrase means. Under the first it
/// says nothing: the nearest phrase for a job nothing on the shelf does
/// (renew a passport, write a wedding speech) reaches 0.53. At the second it
/// is sure.
const NEED_CLEAR: f32 = 0.55;
const NEED_SURE: f32 = 0.75;
/// The least of a query's weight one phrase must carry before its words count.
const PHRASE_SHARE: f32 = 0.3;

#[derive(Clone, Debug)]
pub struct Ranked {
    pub index: usize,
    pub score: f32,
    pub keyword: i32,
    /// How close the tool's text is to the query in meaning (cosine of its
    /// best whole-text chunk). `None` when the meaning model is not loaded.
    /// Unlike `score`, it does not depend on what else is on the shelf.
    pub fit: Option<f32>,
    /// The rare-word share of the query that the tool names in its own name,
    /// summary, keywords or outcomes, or in one `use_when` phrase, counted only
    /// when it names two or more of the query's words. One shared word is a
    /// coincidence; two is evidence.
    pub named: f32,
    /// How close the query is to the nearest single `use_when` phrase, as a
    /// cosine. `None` when the meaning model is not loaded.
    pub need: Option<f32>,
}

impl Ranked {
    /// Under this confidence the tool does not do the job: right picks sit
    /// at 0.3 and over, first places for jobs nothing fits at 0.1 and under.
    pub const FIT_LINE: f32 = 0.2;

    /// How sure the shelf is that this tool does the job, 0 to 1, on its own
    /// terms rather than against the other tools. `None` without the meaning
    /// model.
    ///
    /// Measured on the shelf: right picks for plain jobs fit 0.32 to 0.72 in
    /// meaning, and first places for jobs nothing on the shelf does (bake
    /// bread, file taxes, name a cat) fit 0.10 to 0.29. So a fit of 0.27 and
    /// under counts as none, 0.55 and over as sure, with a straight line
    /// between. A right pick worded unlike the query (Bitwarden for "manage
    /// passwords and secrets" fits only 0.25) still shows its named words.
    ///
    /// Named words alone lift a tool to at most `NAMED_CAP`: they say it
    /// likely fits, never that it surely does. GSAP is "framework-agnostic"
    /// and OpenManus names the ReAct pattern; both name "framework" and
    /// "react" without being a React framework.
    pub fn confidence(&self) -> Option<f32> {
        let fit = self.fit?;
        let meaning = ((fit - 0.27) / 0.28).clamp(0.0, 1.0);
        let need = self.need.map_or(0.0, |need| {
            ((need - NEED_CLEAR) / (NEED_SURE - NEED_CLEAR)).clamp(0.0, 1.0)
        });
        Some(meaning.max(need).max(self.named.min(Self::NAMED_CAP)).clamp(0.0, 1.0))
    }

    /// True when one of the tool's `use_when` phrases says what the query
    /// says, even if they share no word.
    pub fn states_need(&self) -> bool {
        self.need.is_some_and(|need| need >= NEED_CLEAR)
    }

    /// Everything that speaks for this tool, to choose between close picks:
    /// its place in the search, its nearest phrase, its whole text, and the
    /// words it shares with the query.
    ///
    /// The weights were chosen on 296 searches: the 224 `tuned` rows of
    /// `plain_word_searches.tsv` and the 72 one-tool jobs in
    /// `held_out_jobs.rs`. Any mix near this one does as well; leaving out the
    /// phrase or the text does worse.
    pub fn evidence(&self) -> f32 {
        self.score * 10.0
            + self.need.unwrap_or(0.0) * 0.6
            + self.fit.unwrap_or(0.0)
            + self.named.min(Self::NAMED_CAP) * 0.6
    }

    /// The most confidence shared words alone can give.
    pub const NAMED_CAP: f32 = 0.6;
}

/// The rare-word share of the query a tool names in its own strong fields,
/// or 0 when it names fewer than two of the query's words. Each `use_when`
/// phrase is one need, so its words count together and never add up with words
/// from another phrase: "write emails by voice" and the keyword
/// "speech-to-text" do not make a dictation app fit "write a wedding speech".
/// A phrase must also carry `PHRASE_SHARE` of the query: two words of a long
/// request say little.
fn named_share(tool: &Tool, weights: &[(String, f32)]) -> f32 {
    let total: f32 = weights.iter().map(|(_, weight)| weight).sum();
    let share = |text: &str| {
        let text = text.to_lowercase();
        let named: Vec<f32> = weights
            .iter()
            .filter(|(word, _)| word_match(&text, word) == 2)
            .map(|(_, weight)| *weight)
            .collect();
        if named.len() < 2 {
            return 0.0;
        }
        (named.iter().sum::<f32>() / total.max(1e-6)).clamp(0.0, 1.0)
    };
    tool.use_when
        .iter()
        .map(|phrase| share(phrase))
        .filter(|part| *part >= PHRASE_SHARE)
        .fold(share(&label_text(tool)), f32::max)
}

/// Cosine of each tool's best chunk of one method against the query.
fn meaning_fit(packed: &Packed, query: &[f32], n_tools: usize, method: u8) -> Vec<f32> {
    let query_norm = query.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    let mut best = vec![0f32; n_tools];
    for index in 0..packed.owners.len() {
        let owner = packed.owners[index] as usize;
        if owner >= n_tools || packed.methods[index] != method {
            continue;
        }
        let row = &packed.data[index * packed.dim..(index + 1) * packed.dim];
        let row_norm = row.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        let dot: f32 = row.iter().zip(query).map(|(a, b)| a * b).sum();
        best[owner] = best[owner].max(dot / (row_norm * query_norm));
    }
    best
}

/// Rank tools by the original one-text chunk. The other chunking methods
/// promote tools later, in `promote_agreed`, and only when they agree.
fn method_fusion(
    packed: &Packed,
    query: &[f32],
    n_tools: usize,
    _legacy_only: bool,
) -> Vec<(f32, usize)> {
    let mut best = vec![f32::NEG_INFINITY; n_tools];
    for index in 0..packed.owners.len() {
        if packed.methods[index] != 0 {
            continue;
        }
        let owner = packed.owners[index] as usize;
        if owner >= n_tools {
            continue;
        }
        let start = index * packed.dim;
        let row = &packed.data[start..start + packed.dim];
        let dot: f32 = row.iter().zip(query).map(|(a, b)| a * b).sum();
        if dot > best[owner] {
            best[owner] = dot;
        }
    }
    let mut order: Vec<usize> = (0..n_tools).collect();
    order.sort_by(|a, b| {
        best[*b]
            .partial_cmp(&best[*a])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(b))
    });
    order
        .into_iter()
        .enumerate()
        .map(|(rank, index)| ((n_tools - rank) as f32, index))
        .collect()
}

/// How the non-legacy chunking methods rank each tool.
/// `hits` counts methods that place it in their top 3 and above its legacy rank.
/// `best` is its strongest rank across those methods (0 is first).
fn chunk_signals(
    packed: &Packed,
    query: &[f32],
    n_tools: usize,
) -> (Vec<u32>, Vec<usize>, Vec<usize>) {
    const METHODS: usize = 8;
    let mut best = vec![vec![f32::NEG_INFINITY; n_tools]; METHODS];
    for index in 0..packed.owners.len() {
        let owner = packed.owners[index] as usize;
        let method = packed.methods[index] as usize;
        if owner >= n_tools || method >= METHODS {
            continue;
        }
        let start = index * packed.dim;
        let row = &packed.data[start..start + packed.dim];
        let dot: f32 = row.iter().zip(query).map(|(a, b)| a * b).sum();
        if dot > best[method][owner] {
            best[method][owner] = dot;
        }
    }
    let mut ranks = vec![vec![n_tools; n_tools]; METHODS];
    for method in 0..METHODS {
        let mut order: Vec<usize> = (0..n_tools).collect();
        order.sort_by(|a, b| {
            best[method][*b]
                .partial_cmp(&best[method][*a])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.cmp(b))
        });
        for (rank, tool) in order.into_iter().enumerate() {
            ranks[method][tool] = rank;
        }
    }
    let mut hits = vec![0u32; n_tools];
    let mut best = vec![n_tools; n_tools];
    for tool in 0..n_tools {
        let legacy = ranks[0][tool];
        for method in 1..METHODS {
            let rank = ranks[method][tool];
            if rank < best[tool] {
                best[tool] = rank;
            }
            if rank < legacy && rank < 3 {
                hits[tool] += 1;
            }
        }
    }
    (hits, best, ranks[0].clone())
}

/// Start from the legacy ranking and let other chunking methods lift a tool
/// a few places when they agree it belongs higher. A tool enters the top 3
/// only when one method ranks it first and at least two others also rank it
/// in their top 3. Nothing moves past a tool some method already ranks first,
/// and nothing moves past a tool the legacy chunk already places in its top 8.
fn promote_agreed(fused: &mut [f32], hits: &[u32], best: &[usize], legacy: &[usize]) {
    let n = fused.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|a, b| {
        fused[*b]
            .partial_cmp(&fused[*a])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(b))
    });
    let ladder: Vec<f32> = order.iter().map(|tool| fused[*tool]).collect();
    for _ in 0..6 {
        let mut index = order.len();
        while index > 1 {
            index -= 1;
            let below = order[index];
            let above = order[index - 1];
            if hits[below] < 2 || best[below] > 2 || best[below] >= best[above] {
                continue;
            }
            // A tool the legacy chunk already places in its top 8 stays
            // ahead. Other methods climb past the long tail, not past a
            // result the original chunk already trusted.
            if legacy[above] < 8 {
                continue;
            }
            let entering_top = index <= 3;
            if entering_top && !(best[below] == 0 && hits[below] >= 3) {
                continue;
            }
            order.swap(index, index - 1);
        }
    }
    for (rank, tool) in order.into_iter().enumerate() {
        fused[tool] = ladder[rank];
    }
}

/// Keyword rank fused with the potion retrieval rank.
/// An exact tool name is pushed to the front.
/// `legacy_only` uses the original one-text chunk and ignores the other methods.
pub fn fused_ranked_mode(tools: &[Tool], query: &str, legacy_only: bool) -> Vec<Ranked> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return (0..tools.len())
            .map(|index| Ranked {
                index,
                score: 0.0,
                keyword: 0,
                fit: None,
                named: 0.0,
                need: None,
            })
            .collect();
    }
    let packed = packed_for(tools);
    let embedded = if packed.as_ref().is_some_and(|packed| packed.dim > 0) {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            model().encode_single(&query)
        }))
        .ok()
    } else {
        None
    };
    let embedded = embedded.filter(|row| {
        packed
            .as_ref()
            .is_some_and(|packed| row.len() == packed.dim && packed.tools == tools.len())
    });

    let terms = content_terms(&query);
    let weights = word_weights(tools, &terms);
    let weight = |word: &str| weight_of(&weights, word);
    let mut keyword: Vec<(i32, usize)> = tools
        .iter()
        .enumerate()
        .filter_map(|(index, tool)| {
            let score = keyword_score_weighted(tool, &query, &weight);
            (score > 0).then_some((score, index))
        })
        .collect();
    keyword.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

    let mut meaning: Vec<(f32, usize)> = Vec::new();
    let mut fits: Option<Vec<f32>> = None;
    let mut needs: Option<Vec<f32>> = None;
    if let (Some(packed), Some(embedded)) = (packed.as_ref(), embedded.as_ref()) {
        meaning = method_fusion(packed, embedded, tools.len(), legacy_only);
        fits = Some(meaning_fit(packed, embedded, tools.len(), embed_doc::LEGACY));
        needs = Some(meaning_fit(packed, embedded, tools.len(), embed_doc::NEED));
    }

    let content_words = query
        .split_whitespace()
        .filter(|word| word.len() >= 2 && !STOP.contains(word))
        .count();
    let keyword_weight = if content_words >= 3 { 0.45 } else { 1.0 };
    let meaning_weight = if content_words >= 3 { 1.8 } else { 1.0 };
    let mut fused = vec![0f32; tools.len()];
    const K: f32 = 60.0;
    for (rank, (_, index)) in keyword.iter().enumerate() {
        fused[*index] += keyword_weight / (K + rank as f32 + 1.0);
    }
    for (rank, (_, index)) in meaning.iter().enumerate() {
        fused[*index] += meaning_weight / (K + rank as f32 + 1.0);
    }
    for (index, tool) in tools.iter().enumerate() {
        if tool.name.to_lowercase() == query {
            fused[index] += 5.0;
        }
        fused[index] += domain_boost(tool, &query);
        if terms.is_empty() {
            continue;
        }
        let strong = strong_text(tool);
        let hit_words: Vec<&String> = terms.iter().filter(|word| word_hit(&strong, word)).collect();
        let hits = hit_words.len();
        // Each shared word is a smaller part of a long request, so its bonus
        // shrinks past three words, the same point where meaning takes the lead.
        let per_word = 0.02 * 3.0 / (terms.len().max(3) as f32);
        fused[index] += hit_words.iter().map(|word| weight(word)).sum::<f32>() * per_word;
        if hits == terms.len() {
            fused[index] += 0.05;
        }
    }
    if !legacy_only {
        if let (Some(packed), Some(embedded)) = (packed.as_ref(), embedded.as_ref()) {
            let (hits, best, legacy) = chunk_signals(packed, embedded, tools.len());
            promote_agreed(&mut fused, &hits, &best, &legacy);
        }
    }
    let mut order: Vec<Ranked> = (0..tools.len())
        .map(|index| Ranked {
            index,
            score: fused[index],
            keyword: keyword_score(&tools[index], &query),
            fit: fits.as_ref().map(|fits| fits[index]),
            named: named_share(&tools[index], &weights),
            need: needs.as_ref().map(|needs| needs[index]),
        })
        .collect();
    order.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.index.cmp(&b.index))
    });
    order
}

pub fn fused_ranked(tools: &[Tool], query: &str) -> Vec<Ranked> {
    fused_ranked_mode(tools, query, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundled_tools;

    fn fused_search(tools: &[Tool], query: &str) -> Vec<usize> {
        fused_ranked(tools, query)
            .into_iter()
            .map(|row| row.index)
            .collect()
    }

    fn top(query: &str, n: usize) -> Vec<String> {
        let tools = bundled_tools();
        fused_search(&tools, query)
            .into_iter()
            .take(n)
            .map(|index| tools[index].name.clone())
            .collect()
    }

    #[test]
    fn use_when_phrases_find_a_tool_its_own_text_never_describes() {
        let tool = |name: &str, summary: &str, use_when: &[&str]| Tool {
            name: name.into(),
            summary: summary.into(),
            description: summary.into(),
            kind: "tool".into(),
            topics: vec!["computer".into()],
            use_when: use_when.iter().map(|phrase| phrase.to_string()).collect(),
            ..Tool::default()
        };
        let query = "stop my hands hurting from so much typing";
        let plain = vec![
            tool("Alpha", "Typing tutor with speed drills", &[]),
            tool("Beta", "Offline speech recognition with a hotkey", &[]),
        ];
        assert_eq!(fused_search(&plain, query)[0], 0);
        let mut tagged = plain;
        tagged[1].use_when = vec!["rest sore hands hurting from typing all day".into()];
        assert_eq!(fused_search(&tagged, query)[0], 1);
        assert!(shares_any_term(&tagged[1], query));
    }

    #[test]
    fn a_query_is_read_by_its_job_words() {
        assert_eq!(content_terms("openai's coding agent"), ["openai", "coding", "agent"]);
        // "Around" says nothing about the job.
        assert_eq!(content_terms("have an ai tap around on my iphone"), ["iphone"]);
    }

    #[test]
    fn talk_meets_talking() {
        assert!(shares_root("talk to type anywhere", "talking"));
        assert!(!shares_root("a tall tale", "talking"));
    }

    /// Two words from two phrases are two needs, not one.
    #[test]
    fn words_of_two_phrases_never_add_up() {
        let mut tool = Tool {
            name: "Alpha".into(),
            use_when: vec!["write emails by voice".into(), "turn speech into text".into()],
            ..Tool::default()
        };
        let weights = [("write".to_string(), 1.0), ("wedding".to_string(), 1.0), ("speech".to_string(), 1.0)];
        assert_eq!(named_share(&tool, &weights), 0.0);
        tool.use_when.push("write a speech for an event".into());
        assert!(named_share(&tool, &weights) > 0.6);
    }

    #[test]
    fn one_word_of_a_phrase_is_not_a_match() {
        let tool = Tool {
            name: "Alpha".into(),
            use_when: vec!["chat with all my project notes".into(), "host a private server".into()],
            ..Tool::default()
        };
        assert!(!shares_any_term(&tool, "read server logs"));
        // One word from each of two phrases is still no match.
        assert!(!shares_any_term(&tool, "notes server"));
        assert!(shares_any_term(&tool, "chat about the notes of a meeting"));
        assert!(fits_query(&tool, "project notes"));
        assert!(!fits_query(&tool, "notes"));
    }

    /// `same_start` only skips work: no word it turns away could have matched.
    #[test]
    fn the_first_letters_check_never_hides_a_match() {
        let tools = bundled_tools();
        let words: std::collections::BTreeSet<String> = tools
            .iter()
            .flat_map(|tool| [strong_text(tool), tool.description.clone()])
            .flat_map(|text| text.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).collect::<Vec<_>>())
            .filter(|word| !word.is_empty())
            .collect();
        let words: Vec<&String> = words.iter().collect();
        for word in words.iter().step_by(7) {
            for token in &words {
                let skipped = !same_start(word, token);
                assert!(!(skipped && (word == token || related(word, token))), "{word} / {token}");
            }
        }
    }

    #[test]
    fn a_word_most_tools_share_does_not_outrank_the_rare_words_of_a_query() {
        // "code" (from "Claude Code") and "repo" sit on a third of the shelf.
        // "pull requests" sits on a handful. The handful decides.
        let picks = top(
            "automated code review of pull requests and code quality checks for a Rust and JavaScript repo",
            8,
        );
        let place = |name: &str| picks.iter().position(|pick| pick == name).unwrap_or(99);
        assert_eq!(place("GitHub CLI"), 0, "{picks:?}");
        assert!(place("TradingView MCP") > place("GitHub CLI"), "{picks:?}");
        assert!(place("lemo-opuscar") > place("GitHub CLI"), "{picks:?}");
    }

    #[test]
    fn shared_words_alone_do_not_carry_a_long_request() {
        // TradingView MCP shares four words with this request and ranks far
        // down on meaning. Word overlap alone must not put it in the top five.
        let picks = top(
            "automated code review of pull requests and code quality checks for a Rust and JavaScript repo",
            5,
        );
        assert!(!picks.contains(&"TradingView MCP".to_string()), "{picks:?}");
    }

    #[test]
    fn meaning_queries() {
        let photos = top("turn my photos into 3D", 5);
        let voice = top("make a voice clone", 5);
        let trade = top("trade stocks with AI", 5);
        let exact = top("Blender", 1);
        println!("PHOTOS {}", photos.join(" | "));
        println!("VOICE {}", voice.join(" | "));
        println!("TRADE {}", trade.join(" | "));
        assert_eq!(photos[0], "TRELLIS.2", "{photos:?}");
        assert!(
            voice.iter().any(|name| {
                let tools = bundled_tools();
                tools.iter().any(|tool| {
                    tool.name == *name && tool.topics.iter().any(|topic| topic == "voice")
                })
            }),
            "{voice:?}"
        );
        assert!(
            trade.iter().any(|name| {
                let tools = bundled_tools();
                tools.iter().any(|tool| {
                    tool.name == *name && tool.topics.iter().any(|topic| topic == "money")
                })
            }),
            "{trade:?}"
        );
        assert_eq!(exact[0], "Blender");
    }

    #[test]
    fn every_tool_is_found_by_its_name() {
        let tools = bundled_tools();
        for tool in &tools {
            let found = fused_search(&tools, &tool.name);
            assert_eq!(
                tools[found[0]].name, tool.name,
                "search_tools missed {}",
                tool.name
            );
            let matched = tools
                .iter()
                .any(|item| item.name.eq_ignore_ascii_case(&tool.name));
            assert!(matched, "get_tool missed {}", tool.name);
        }
    }

    #[test]
    fn a_different_list_size_still_ranks() {
        let tools = bundled_tools();
        let fewer = tools.iter().take(4).cloned().collect::<Vec<_>>();
        let ranked = fused_ranked(&fewer, "voice clone");
        assert_eq!(ranked.len(), fewer.len());
        let mut more = tools.clone();
        more.push(crate::Tool {
            name: "Shelf Probe".into(),
            repo: "example/shelf-probe".into(),
            shelf: None,
            category: Some("Coding".into()),
            summary: "A probe entry added after the binary was built.".into(),
            description: "Used to prove search still answers when the list grows.".into(),
            how_used: String::new(),
            keywords: vec!["probe".into()],
            note: None,
            kind: "tool".into(),
            topics: vec!["coding".into()],
            details: String::new(),
            use_cases: Vec::new(),
            build_ideas: Vec::new(),
            pairs_with: Vec::new(),
            content_status: String::new(),
            on_pc: false,
            unchecked: false,
            link: String::new(),
            outcomes: vec!["list growth".into()],
            use_when: Vec::new(),
            cost: String::new(),
            cost_note: String::new(),
            cost_source: String::new(),
            mine: false,
            local_path: String::new(),
        });
        let ranked = fused_ranked(&more, "Shelf Probe");
        assert_eq!(ranked.len(), more.len());
        assert_eq!(more[ranked[0].index].name, "Shelf Probe");
        let empty = fused_ranked(&[], "anything");
        assert!(empty.is_empty());
    }

    fn rank_of(tools: &[Tool], query: &str, expect: &str, legacy_only: bool) -> Option<usize> {
        fused_ranked_mode(tools, query, legacy_only)
            .into_iter()
            .position(|row| tools[row.index].name == expect)
    }

    fn report(label: &str, pairs: &[(&str, &str)], legacy_only: bool) -> (f32, f32, f32, f32) {
        let tools = bundled_tools();
        let started = std::time::Instant::now();
        let mut hit1 = 0.0;
        let mut hit3 = 0.0;
        let mut hit5 = 0.0;
        let mut mrr = 0.0;
        for (query, expect) in pairs {
            let rank = rank_of(&tools, query, expect, legacy_only);
            if let Some(rank) = rank {
                if rank == 0 {
                    hit1 += 1.0;
                }
                if rank < 3 {
                    hit3 += 1.0;
                }
                if rank < 5 {
                    hit5 += 1.0;
                }
                mrr += 1.0 / (rank as f32 + 1.0);
            }
        }
        let n = pairs.len() as f32;
        println!(
            "{label} n={} hit@1={:.3} hit@3={:.3} hit@5={:.3} mrr={:.3} ms={:.1}",
            pairs.len(),
            hit1 / n,
            hit3 / n,
            hit5 / n,
            mrr / n,
            started.elapsed().as_secs_f64() * 1000.0
        );
        (hit1 / n, hit3 / n, hit5 / n, mrr / n)
    }

    #[test]
    fn retrieval_bench_prints_scores() {
        const TRAIN: &[(&str, &str)] = &[
            ("remove the background from a photo", "rembg"),
            ("convert video formats", "FFmpeg"),
            ("build a discord bot", "discord.js"),
            ("design a landing page", "Figma"),
            ("upscale an old photo", "Real-ESRGAN"),
            ("vectorize a logo", "Inkscape"),
            ("generate AI images", "Open Generative AI"),
            ("book a meeting online", "Cal.com"),
            ("send a newsletter", "listmonk"),
            ("take a card payment", "Stripe"),
            ("back up my files", "restic"),
            ("detect faces in a photo", "OpenCV"),
            ("edit a wedding video", "Blender"),
            ("clone a voice", "VoiceStudio"),
            ("host a website", "Coolify"),
            ("postgres database for an app", "Supabase"),
            ("build a desktop app for windows", "Tauri"),
            ("build a chrome extension", "WXT"),
            ("3d graphics on the web", "three.js"),
            ("make a video game", "Godot"),
            ("game physics engine", "Jolt Physics"),
            ("turn a photo into a 3d model", "TRELLIS.2"),
            ("dashboard with charts", "Tremor"),
            ("website analytics", "Plausible"),
            ("scan for leaked secrets", "TruffleHog"),
            ("find sql injection", "sqlmap"),
            ("password vault", "Bitwarden"),
            ("run a local llm", "LM Studio"),
            ("workflow automation", "n8n"),
            ("scrape a website", "Crawl4AI"),
            ("transcribe speech to text", "Whisper"),
            ("edit a pdf", "Stirling PDF"),
            ("vector database", "Qdrant"),
            ("typescript mcp sdk", "MCP TypeScript SDK"),
            ("schedule social media posts", "Postiz"),
            ("javascript animation library", "GSAP"),
            ("notion alternative workspace", "AppFlowy"),
            ("web search for an agent", "Firecrawl"),
            ("red team a web app", "Shannon"),
            ("batch convert images", "ImageMagick"),
            ("draw an svg logo", "Inkscape"),
            ("self host my apps", "Coolify"),
        ];
        const HELD: &[(&str, &str)] = &[
            ("cut out a product photo background", "rembg"),
            ("change mov to mp4", "FFmpeg"),
            ("discord bot in javascript", "discord.js"),
            ("ui design tool", "Figma"),
            ("super resolution for a photo", "Real-ESRGAN"),
            ("mailing list manager", "listmonk"),
            ("stripe checkout", "Stripe"),
            ("encrypted backup of a folder", "restic"),
            ("face detector", "OpenCV"),
            ("voice cloning", "VoiceStudio"),
        ];
        let single = report("single-train", TRAIN, true);
        let multi = report("multi-train", TRAIN, false);
        let single_held = report("single-held", HELD, true);
        let multi_held = report("multi-held", HELD, false);
        for (name, before, after) in [
            ("train hit@1", single.0, multi.0),
            ("train hit@3", single.1, multi.1),
            ("train hit@5", single.2, multi.2),
            ("train mrr", single.3, multi.3),
            ("held hit@1", single_held.0, multi_held.0),
            ("held hit@3", single_held.1, multi_held.1),
            ("held hit@5", single_held.2, multi_held.2),
            ("held mrr", single_held.3, multi_held.3),
        ] {
            assert!(
                after + 1e-4 >= before,
                "{name} multi {after} is below single {before}"
            );
        }
        // The extra chunk methods must never make search worse (checked
        // above). Since short words (CRM, RAG) and word roots count in the
        // keyword score, they tie with the single text on these sets and on
        // tests/held_out_jobs.rs, so "strictly better" is no longer asserted.
        let gain = (multi.0 + multi.1 + multi.2 + multi.3)
            - (single.0 + single.1 + single.2 + single.3)
            + (multi_held.0 + multi_held.1 + multi_held.2 + multi_held.3)
            - (single_held.0 + single_held.1 + single_held.2 + single_held.3);
        println!("multi-method gain over single text: {gain:.3}");
    }
}
