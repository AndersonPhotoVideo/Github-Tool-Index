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

    let model = model2vec_rs::model::StaticModel::from_bytes(
        fs::read(model_dir.join("tokenizer.json")).expect("tokenizer"),
        fs::read(model_dir.join("model.safetensors")).expect("weights"),
        fs::read(model_dir.join("config.json")).expect("config"),
        None,
    )
    .expect("potion model");
    let text = fs::read_to_string(&tools_path).expect("tools.jsonl");
    let mut docs = Vec::new();
    for line in text.split('\n') {
        let line = line.trim().trim_start_matches('\u{feff}');
        if line.is_empty() {
            continue;
        }
        let value: serde_json::Value = serde_json::from_str(line).expect("tool json");
        docs.push(document(&value));
    }
    let vectors = model.encode(&docs);
    let dim = vectors.first().map(|row| row.len()).unwrap_or(0);
    let stamp = embed_doc::fingerprint(&docs);
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"M2V1");
    bytes.extend_from_slice(&(docs.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(dim as u32).to_le_bytes());
    bytes.extend_from_slice(&stamp.to_le_bytes());
    for row in &vectors {
        assert_eq!(row.len(), dim);
        for value in row {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("tool_vectors.bin");
    fs::write(out, bytes).expect("vectors");
}

fn joined(value: &serde_json::Value, key: &str) -> String {
    value
        .get(key)
        .and_then(|item| item.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default()
}

fn document(value: &serde_json::Value) -> String {
    let text = |key| value.get(key).and_then(|item| item.as_str()).unwrap_or("");
    embed_doc::embed_document(
        text("name"),
        text("category"),
        text("description"),
        &joined(value, "use_cases"),
        &joined(value, "outcomes"),
    )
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
