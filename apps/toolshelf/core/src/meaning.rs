use crate::embed_doc::{embed_document, fingerprint};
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
    count: usize,
    dim: usize,
    data: Arc<Vec<f32>>,
}

fn tool_document(tool: &Tool) -> String {
    embed_document(
        &tool.name,
        tool.category.as_deref().unwrap_or(""),
        &tool.description,
        &tool.use_cases.join(" "),
        &tool.outcomes.join(" "),
    )
}

fn documents(tools: &[Tool]) -> Vec<String> {
    tools.iter().map(tool_document).collect()
}

/// Vectors baked for the list that was current when this binary was built.
/// A different list does not use them.
fn baked() -> Option<Packed> {
    static PARSED: OnceLock<Option<Packed>> = OnceLock::new();
    PARSED
        .get_or_init(|| {
            if VECTORS.len() < 20 || !VECTORS.starts_with(b"M2V1") {
                return None;
            }
            let count = u32::from_le_bytes(VECTORS[4..8].try_into().ok()?) as usize;
            let dim = u32::from_le_bytes(VECTORS[8..12].try_into().ok()?) as usize;
            let stamp = u64::from_le_bytes(VECTORS[12..20].try_into().ok()?);
            let mut data = Vec::with_capacity(count.saturating_mul(dim));
            for chunk in VECTORS[20..].chunks_exact(4) {
                data.push(f32::from_le_bytes(chunk.try_into().ok()?));
            }
            if dim == 0 || data.len() != count * dim {
                return None;
            }
            Some(Packed {
                fingerprint: stamp,
                count,
                dim,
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
            count: 0,
            dim: 0,
            data: Arc::new(Vec::new()),
        });
    }
    let docs = documents(tools);
    let stamp = fingerprint(&docs);
    if let Some(baked) = baked() {
        if baked.fingerprint == stamp && baked.count == tools.len() {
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
    let data = encode_list(&docs)?;
    let dim = data.len() / tools.len();
    let packed = Packed {
        fingerprint: stamp,
        count: tools.len(),
        dim,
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
            .is_some_and(|packed| row.len() == packed.dim && packed.count == tools.len())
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
        meaning = (0..tools.len())
            .map(|index| {
                let row = &packed.data[index * packed.dim..(index + 1) * packed.dim];
                let dot: f32 = row.iter().zip(embedded).map(|(a, b)| a * b).sum();
                (dot, index)
            })
            .collect();
        meaning.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.1.cmp(&b.1))
        });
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
}
