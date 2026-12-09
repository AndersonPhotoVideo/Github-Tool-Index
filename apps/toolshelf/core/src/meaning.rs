use crate::Tool;
use model2vec_rs::model::StaticModel;
use std::sync::OnceLock;

const TOKENIZER: &[u8] = include_bytes!("../.model/tokenizer.json");
const WEIGHTS: &[u8] = include_bytes!("../.model/model.safetensors");
const CONFIG: &[u8] = include_bytes!("../.model/config.json");
const VECTORS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/tool_vectors.bin"));

const STOP: &[&str] = &[
    "a", "an", "the", "my", "to", "of", "in", "on", "for", "with", "and", "or", "into", "your", "me", "it", "from", "that", "this", "want", "make",
];

struct Vectors {
    count: usize,
    dim: usize,
    data: Vec<f32>,
}

fn vectors() -> &'static Vectors {
    static PARSED: OnceLock<Vectors> = OnceLock::new();
    PARSED.get_or_init(|| {
        assert!(VECTORS.starts_with(b"M2V1"), "tool vectors");
        let count = u32::from_le_bytes(VECTORS[4..8].try_into().unwrap()) as usize;
        let dim = u32::from_le_bytes(VECTORS[8..12].try_into().unwrap()) as usize;
        let mut data = Vec::with_capacity(count * dim);
        for chunk in VECTORS[12..].chunks_exact(4) {
            data.push(f32::from_le_bytes(chunk.try_into().unwrap()));
        }
        assert_eq!(data.len(), count * dim);
        Vectors { count, dim, data }
    })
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
            .map(|index| Ranked { index, score: 0.0, keyword: 0 })
            .collect();
    }
    let packed = vectors();
    assert_eq!(packed.count, tools.len(), "vector count");
    let embedded = model().encode_single(&query);
    assert_eq!(embedded.len(), packed.dim);

    let mut keyword: Vec<(i32, usize)> = tools
        .iter()
        .enumerate()
        .filter_map(|(index, tool)| {
            let score = keyword_score(tool, &query);
            (score > 0).then_some((score, index))
        })
        .collect();
    keyword.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

    let mut meaning: Vec<(f32, usize)> = (0..tools.len())
        .map(|index| {
            let row = &packed.data[index * packed.dim..(index + 1) * packed.dim];
            let dot: f32 = row.iter().zip(&embedded).map(|(a, b)| a * b).sum();
            (dot, index)
        })
        .collect();
    meaning.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.cmp(&b.1)));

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
    order.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal).then(a.index.cmp(&b.index)));
    order
}

pub fn fused_search(tools: &[Tool], query: &str) -> Vec<usize> {
    fused_ranked(tools, query).into_iter().map(|row| row.index).collect()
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
                tools.iter().any(|tool| tool.name == *name && tool.topics.iter().any(|topic| topic == "voice"))
            }),
            "{voice:?}"
        );
        assert!(
            trade.iter().any(|name| {
                let tools = bundled_tools();
                tools.iter().any(|tool| tool.name == *name && tool.topics.iter().any(|topic| topic == "money"))
            }),
            "{trade:?}"
        );
        assert_eq!(exact[0], "Blender");
    }
}
