/**
 * Vector-assisted search over the shelf.
 *
 * Each tool is a bag of word weights (name and keywords count more than
 * the long description). A search is the same kind of bag. Close matches
 * are the tools whose bags point the same way (cosine similarity).
 * No network and no model download. The page still shows exact word hits
 * first. This only adds neighbors.
 */

const STOP = new Set(
  "a an the of to and or for in on with your you from into it its that this is are be as by at via not no do how what when who which can will just than then too very also per using used use".split(
    " "
  )
);

/** Fold a few everyday words onto the words the index actually uses. */
const ALIAS = {
  photo: "image",
  photos: "image",
  picture: "image",
  pictures: "image",
  photograph: "image",
  photographs: "image",
  movie: "video",
  movies: "video",
  film: "video",
  films: "video",
  footage: "video",
  sculpture: "mesh",
  sculptures: "mesh",
  sculpt: "mesh",
  sculpting: "mesh",
  retopo: "retopology",
};

export function tokenize(text) {
  if (!text) return [];
  const raw = String(text)
    .toLowerCase()
    .replace(/3d/g, " 3d ")
    .split(/[^a-z0-9+#.]+/);
  const out = [];
  for (const piece of raw) {
    const token = stem(piece);
    if (!token || token.length < 2 || STOP.has(token)) continue;
    out.push(ALIAS[token] || token);
  }
  return out;
}

function stem(token) {
  if (token.length > 5 && token.endsWith("ing")) return token.slice(0, -3);
  if (token.length > 4 && token.endsWith("ed")) return token.slice(0, -2);
  if (token.length > 3 && token.endsWith("es")) return token.slice(0, -2);
  if (token.length > 3 && token.endsWith("s") && !token.endsWith("ss")) return token.slice(0, -1);
  return token;
}

function addWeights(tf, text, weight) {
  const seen = new Set();
  for (const token of tokenize(text)) {
    if (seen.has(token)) continue;
    seen.add(token);
    tf.set(token, (tf.get(token) || 0) + weight);
  }
}

export function buildIndex(entries) {
  const docs = entries.map((entry) => {
    const tf = new Map();
    addWeights(tf, entry.name, 5);
    addWeights(tf, Array.isArray(entry.keywords) ? entry.keywords.join(" ") : "", 4);
    addWeights(tf, entry.summary, 3);
    addWeights(tf, entry.how_used, 2);
    addWeights(tf, entry.description, 1);
    return tf;
  });

  const df = new Map();
  for (const tf of docs) {
    for (const term of tf.keys()) df.set(term, (df.get(term) || 0) + 1);
  }

  const n = entries.length || 1;
  const vectors = docs.map((tf) => {
    const vec = new Map();
    let norm = 0;
    for (const [term, count] of tf) {
      const idf = Math.log((n + 1) / ((df.get(term) || 0) + 0.5)) + 1;
      const weight = count * idf;
      vec.set(term, weight);
      norm += weight * weight;
    }
    return { vec, norm: Math.sqrt(norm) || 1 };
  });

  return { entries, df, n, vectors };
}

function queryVector(index, query) {
  const tf = new Map();
  addWeights(tf, query, 1);
  const vec = new Map();
  let norm = 0;
  for (const [term, count] of tf) {
    const idf = Math.log((index.n + 1) / ((index.df.get(term) || 0) + 0.5)) + 1;
    const weight = count * idf;
    vec.set(term, weight);
    norm += weight * weight;
  }
  return { vec, norm: Math.sqrt(norm) || 1, terms: tf.size };
}

function cosine(left, right) {
  let dot = 0;
  const [small, large] = left.vec.size < right.vec.size ? [left, right] : [right, left];
  for (const [term, weight] of small.vec) {
    const other = large.vec.get(term);
    if (other) dot += weight * other;
  }
  return dot / (left.norm * right.norm);
}

/**
 * Neighbors for a query, best first.
 * `cats` limits the pool the same way the boxes do.
 * `exclude` is a set of names already shown as exact hits.
 */
export function closeMatches(index, { cats = [], q = "", exclude = new Set(), limit = 6, minScore = 0.2 } = {}) {
  const query = q.trim();
  if (!query || !index) return [];
  const selected = new Set(cats.filter(Boolean));
  const qv = queryVector(index, query);
  if (qv.terms === 0) return [];

  const ranked = [];
  for (let i = 0; i < index.entries.length; i += 1) {
    const entry = index.entries[i];
    if (exclude.has(entry.name)) continue;
    if (selected.size > 0 && !entry.topics.some((topic) => selected.has(topic))) continue;
    const score = cosine(qv, index.vectors[i]);
    if (score >= minScore) ranked.push({ entry, score });
  }
  ranked.sort((a, b) => b.score - a.score || a.entry.name.localeCompare(b.entry.name));
  return ranked.slice(0, limit);
}
