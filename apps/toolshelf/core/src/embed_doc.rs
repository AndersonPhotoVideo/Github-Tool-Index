//! Text the retrieval model embeds for one shelf entry.
//!
//! `build.rs` and the runtime both use this, so a list loaded later can be
//! embedded with the same recipe as the vectors baked into the binary.

pub fn embed_document(
    name: &str,
    category: &str,
    description: &str,
    cases: &str,
    outcomes: &str,
) -> String {
    let mut doc = format!("{name}\n{category}\n{description}\n{cases}\n{outcomes}");
    let mut end = 1800.min(doc.len());
    while end > 0 && !doc.is_char_boundary(end) {
        end -= 1;
    }
    doc.truncate(end);
    doc
}

/// Order-sensitive fingerprint. A different list, or the same tools in a
/// different order, does not reuse vectors that were built for another list.
pub fn fingerprint(docs: &[String]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for doc in docs {
        for byte in doc.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}
