use std::fs;
use std::path::PathBuf;

#[path = "src/embed_doc.rs"]
mod embed_doc;

fn main() {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let model_dir = manifest.join(".model");
    fs::create_dir_all(&model_dir).expect("model dir");
    fetch(
        &model_dir,
        "config.json",
        "https://huggingface.co/minishlab/potion-retrieval-32M/resolve/main/config.json",
        100,
    );
    fetch(
        &model_dir,
        "tokenizer.json",
        "https://huggingface.co/minishlab/potion-retrieval-32M/resolve/main/tokenizer.json",
        10_000,
    );
    fetch(
        &model_dir,
        "model.safetensors",
        "https://huggingface.co/minishlab/potion-retrieval-32M/resolve/main/model.safetensors",
        1_000_000,
    );

    let tools_path = manifest.join("../../../tools.jsonl");
    println!("cargo:rerun-if-changed={}", tools_path.display());
    println!(
        "cargo:rerun-if-changed={}",
        model_dir.join("model.safetensors").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        model_dir.join("tokenizer.json").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        model_dir.join("config.json").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        manifest.join("src/embed_doc.rs").display()
    );

    let model = model2vec_rs::model::StaticModel::from_bytes(
        fs::read(model_dir.join("tokenizer.json")).expect("tokenizer"),
        fs::read(model_dir.join("model.safetensors")).expect("weights"),
        fs::read(model_dir.join("config.json")).expect("config"),
        None,
    )
    .expect("potion model");
    let text = fs::read_to_string(&tools_path).expect("tools.jsonl");
    let mut pieces = Vec::new();
    let mut owners = Vec::new();
    let mut n_tools = 0u32;
    for line in text.split('\n') {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        let value: serde_json::Value = serde_json::from_str(line).expect("tool json");
        for piece in pieces_of(&value) {
            owners.push((n_tools, piece.method));
            pieces.push(piece);
        }
        n_tools += 1;
    }
    let texts: Vec<String> = pieces.iter().map(|piece| piece.text.clone()).collect();
    let vectors = model.encode(&texts);
    let dim = vectors.first().map(|row| row.len()).unwrap_or(0);
    let stamp = embed_doc::fingerprint(&pieces);
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"M2V2");
    bytes.extend_from_slice(&n_tools.to_le_bytes());
    bytes.extend_from_slice(&(dim as u32).to_le_bytes());
    bytes.extend_from_slice(&stamp.to_le_bytes());
    bytes.extend_from_slice(&(pieces.len() as u32).to_le_bytes());
    for (row, (owner, method)) in vectors.iter().zip(owners) {
        assert_eq!(row.len(), dim);
        bytes.extend_from_slice(&owner.to_le_bytes());
        bytes.push(method);
        bytes.extend_from_slice(&[0, 0, 0]);
        for value in row {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("tool_vectors.bin");
    fs::write(out, bytes).expect("vectors");
    println!(
        "cargo:warning=embedded {n_tools} tools as {} chunks",
        pieces.len()
    );
}

fn joined(value: &serde_json::Value, key: &str) -> String {
    joined_by(value, key, " ")
}

fn joined_by(value: &serde_json::Value, key: &str, between: &str) -> String {
    value
        .get(key)
        .and_then(|item| item.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .collect::<Vec<_>>()
                .join(between)
        })
        .unwrap_or_default()
}

fn pieces_of(value: &serde_json::Value) -> Vec<embed_doc::Piece> {
    let text = |key: &str| {
        value
            .get(key)
            .and_then(|item| item.as_str())
            .unwrap_or("")
            .to_string()
    };
    let use_cases = joined(value, "use_cases");
    let build_ideas = joined(value, "build_ideas");
    let keywords = joined(value, "keywords");
    let topics = joined(value, "topics");
    let outcomes = joined(value, "outcomes");
    let use_when = joined_by(value, "use_when", "\n");
    let name = text("name");
    let category = text("category");
    let summary = text("summary");
    let description = text("description");
    let details = text("details");
    let how_used = text("how_used");
    embed_doc::pieces(&embed_doc::EntryText {
        name: &name,
        category: &category,
        summary: &summary,
        description: &description,
        details: &details,
        how_used: &how_used,
        use_cases: &use_cases,
        build_ideas: &build_ideas,
        keywords: &keywords,
        topics: &topics,
        outcomes: &outcomes,
        use_when: &use_when,
    })
}

fn fetch(dir: &std::path::Path, name: &str, url: &str, min_bytes: u64) {
    let path = dir.join(name);
    if path
        .metadata()
        .map(|meta| meta.len() >= min_bytes)
        .unwrap_or(false)
    {
        return;
    }
    let response = ureq::get(url)
        .call()
        .unwrap_or_else(|err| panic!("download {name}: {err}"));
    let mut file = fs::File::create(&path).unwrap();
    std::io::copy(&mut response.into_reader(), &mut file)
        .unwrap_or_else(|err| panic!("save {name}: {err}"));
}
