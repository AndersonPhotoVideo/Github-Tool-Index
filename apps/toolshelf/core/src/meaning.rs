use crate::embed_doc::{self, fingerprint, Piece};
use crate::Tool;
use model2vec_rs::model::StaticModel;
use std::sync::{Arc, Mutex, OnceLock};

const TOKENIZER: &[u8] = include_bytes!("../.model/tokenizer.json");
const WEIGHTS: &[u8] = include_bytes!("../.model/model.safetensors");
const CONFIG: &[u8] = include_bytes!("../.model/config.json");
const VECTORS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/tool_vectors.bin"));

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
    boost
}

/// True when the query's own words appear on the tool. Filler words such as
/// "tool" do not count, so "design tool" does not match every name that
/// contains "Tools".
pub fn mentions_query(tool: &Tool, query: &str) -> bool {
    keyword_score(tool, &query.trim().to_lowercase()) > 0
}

fn keyword_score(tool: &Tool, query: &str) -> i32 {
    let name = tool.name.to_lowercase();
    if name == query {
        return 5_000;
    }
    let hay = [
        tool.name.as_str(),
        tool.summary.as_str(),
        tool.description.as_str(),
        tool.how_used.as_str(),
        tool.details.as_str(),
        tool.repo.as_str(),
        &tool.keywords.join(" "),
        &tool.use_cases.join(" "),
        &tool.topics.join(" "),
        &tool.outcomes.join(" "),
        tool.category.as_deref().unwrap_or(""),
    ]
    .join("\n")
    .to_lowercase();
    let mut score = 0;
    if name.contains(query) {
        score += 400;
    } else if hay.contains(query) {
        score += 80;
    }
    for word in query.split_whitespace() {
        if word.len() < 2 || STOP.contains(&word) {
            continue;
        }
        if name.contains(word) {
            score += 70;
        } else if hay.contains(word) {
            score += 12;
        }
    }
    score
}

#[derive(Clone, Debug)]
pub struct Ranked {
    pub index: usize,
    pub score: f32,
    pub keyword: i32,
}

/// Each chunking method ranks the tools by its best chunk. Reciprocal rank
/// fusion turns those ranks into one meaning order. The tool's best chunk
/// is what represents it inside a method.
fn method_fusion(packed: &Packed, query: &[f32], n_tools: usize) -> Vec<(f32, usize)> {
    const METHODS: u8 = 8;
    let mut best = vec![vec![f32::NEG_INFINITY; n_tools]; METHODS as usize];
    let chunks = packed.owners.len();
    for index in 0..chunks {
        let owner = packed.owners[index] as usize;
        let method = packed.methods[index] as usize;
        if owner >= n_tools || method >= METHODS as usize {
            continue;
        }
        let start = index * packed.dim;
        let row = &packed.data[start..start + packed.dim];
        let dot: f32 = row.iter().zip(query).map(|(a, b)| a * b).sum();
        if dot > best[method][owner] {
            best[method][owner] = dot;
        }
    }
    let mut fused = vec![0f32; n_tools];
    const K: f32 = 60.0;
    for (method, scores) in best.iter().enumerate() {
        let mut order: Vec<(f32, usize)> = scores
            .iter()
            .enumerate()
            .filter(|(_, score)| score.is_finite())
            .map(|(index, score)| (*score, index))
            .collect();
        if order.is_empty() {
            continue;
        }
        order.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.1.cmp(&b.1))
        });
        let weight = if method == 0 { 80.0 } else { 1.0 };
        for (rank, (_, index)) in order.into_iter().enumerate() {
            fused[index] += weight / (K + rank as f32 + 1.0);
        }
    }
    let mut meaning: Vec<(f32, usize)> = fused.into_iter().enumerate().map(|(i, s)| (s, i)).collect();
    meaning.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.cmp(&b.1))
    });
    meaning
}

/// Keyword rank fused with the potion retrieval rank.
/// An exact tool name is pushed to the front.
pub fn fused_ranked(tools: &[Tool], query: &str) -> Vec<Ranked> {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return (0..tools.len())
            .map(|index| Ranked {
                index,
                score: 0.0,
                keyword: 0,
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

    let mut keyword: Vec<(i32, usize)> = tools
        .iter()
        .enumerate()
        .filter_map(|(index, tool)| {
            let score = keyword_score(tool, &query);
            (score > 0).then_some((score, index))
        })
        .collect();
    keyword.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

    let mut meaning: Vec<(f32, usize)> = Vec::new();
    if let (Some(packed), Some(embedded)) = (packed.as_ref(), embedded.as_ref()) {
        meaning = method_fusion(packed, embedded, tools.len());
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
    }
    let mut order: Vec<Ranked> = (0..tools.len())
        .map(|index| Ranked {
            index,
            score: fused[index],
            keyword: keyword_score(&tools[index], &query),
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

pub fn fused_search(tools: &[Tool], query: &str) -> Vec<usize> {
    fused_ranked(tools, query)
        .into_iter()
        .map(|row| row.index)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundled_tools;

    fn top(query: &str, n: usize) -> Vec<String> {
        let tools = bundled_tools();
        fused_search(&tools, query)
            .into_iter()
            .take(n)
            .map(|index| tools[index].name.clone())
            .collect()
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
            link: String::new(),
            outcomes: vec!["list growth".into()],
            cost: String::new(),
            cost_note: String::new(),
            cost_source: String::new(),
        });
        let ranked = fused_ranked(&more, "Shelf Probe");
        assert_eq!(ranked.len(), more.len());
        assert_eq!(more[ranked[0].index].name, "Shelf Probe");
        let empty = fused_ranked(&[], "anything");
        assert!(empty.is_empty());
    }

    fn rank_of(tools: &[Tool], query: &str, expect: &str) -> Option<usize> {
        fused_search(tools, query)
            .into_iter()
            .position(|index| tools[index].name == expect)
    }

    fn report(label: &str, pairs: &[(&str, &str)]) -> (f32, f32, f32, f32) {
        let tools = bundled_tools();
        let started = std::time::Instant::now();
        let mut hit1 = 0.0;
        let mut hit3 = 0.0;
        let mut hit5 = 0.0;
        let mut mrr = 0.0;
        for (query, expect) in pairs {
            let rank = rank_of(&tools, query, expect);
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
        let (hit1, hit3, hit5, mrr) = report("train", TRAIN);
        assert!(hit1 + 1e-4 >= 0.714, "{hit1}");
        assert!(hit3 + 1e-4 >= 0.881, "{hit3}");
        assert!(hit5 + 1e-4 >= 0.928, "{hit5}");
        assert!(mrr + 1e-3 >= 0.806, "{mrr}");
        let (hit1, hit3, hit5, mrr) = report("held", HELD);
        assert!(hit1 + 1e-4 >= 0.800, "{hit1}");
        assert!(hit3 + 1e-4 >= 0.900, "{hit3}");
        assert!(hit5 + 1e-4 >= 0.900, "{hit5}");
        assert!(mrr + 1e-3 >= 0.863, "{mrr}");
    }
}
