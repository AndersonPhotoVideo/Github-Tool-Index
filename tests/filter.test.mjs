import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { filterEntries, groupEntries } from "../viewer/filter.js";
import { buildIndex, closeMatches } from "../viewer/vector.js";

const entries = readFileSync(new URL("../tools.jsonl", import.meta.url), "utf8")
  .trim()
  .split("\n")
  .map((line) => JSON.parse(line));

const topics = JSON.parse(readFileSync(new URL("../design/topics.json", import.meta.url), "utf8"));
const order = topics.map((topic) => topic.id);

const all = filterEntries(entries, { cats: [], q: "" });
assert.equal(all.length, entries.length, "empty filter keeps every entry");

const COSTS = new Set(["free", "freemium", "paid", "unknown"]);
for (const entry of entries) {
  assert.ok(COSTS.has(entry.cost), `${entry.name} cost`);
  assert.ok(entry.cost_note, `${entry.name} cost note`);
  assert.ok(String(entry.cost_source).startsWith("http"), `${entry.name} cost source`);
}
for (const cost of ["freemium", "paid", "unknown", "free_only"]) {
  const matched = filterEntries(entries, { cost });
  assert.ok(matched.length > 0, cost);
  const expectTag = cost === "free_only" ? "free" : cost;
  assert.ok(matched.every((entry) => entry.cost === expectTag), cost);
}
const usable = filterEntries(entries, { cost: "free" });
assert.ok(usable.length > filterEntries(entries, { cost: "free_only" }).length);
assert.ok(usable.every((entry) => entry.cost === "free" || entry.cost === "freemium"));
assert.equal(filterEntries(entries, { cost: "" }).length, entries.length);
assert.equal(filterEntries(entries, { cost: "nope" }).length, entries.length, "an unknown filter does not change the list");
const free3d = filterEntries(entries, { cats: ["3d"], cost: "free_only" });
assert.ok(free3d.every((entry) => entry.cost === "free" && entry.topics.includes("3d")));

const uiDir = new URL("../apps/toolshelf/ui/", import.meta.url);
const stateSrc = readFileSync(new URL("app-state.js", uiDir), "utf8");
const toolsSrc = readFileSync(new URL("app-tools.js", uiDir), "utf8");
const start = toolsSrc.indexOf("function entryMatchesCost");
const end = toolsSrc.indexOf("function countTopic");
assert.ok(start >= 0 && end > start, "app-tools.js still holds the cost filter");
const appFilter = new Function(
  `${stateSrc.slice(stateSrc.indexOf("const COST_FILTERS"), stateSrc.indexOf("const COST_CHIPS"))}\n${toolsSrc.slice(start, end)}\nreturn filterEntries;`
)();
const appFree = appFilter(entries, [], "", "free");
assert.ok(appFree.length > 0 && appFree.every((entry) => entry.cost === "free" || entry.cost === "freemium"));
const appStrict = appFilter(entries, [], "", "free_only");
assert.ok(appStrict.every((entry) => entry.cost === "free"));
assert.ok(appStrict.length < appFree.length);
assert.equal(appFilter(entries, [], "", "").length, entries.length);
assert.equal(appFilter(entries, [], "", "nope").length, entries.length);

const grouped = groupEntries(all, [], order);
const groupedNames = new Set(grouped.flatMap((group) => group.items.map((entry) => entry.name)));
assert.equal(groupedNames.size, entries.length, "every entry appears in the everything view");
const animationGroup = grouped.find((group) => group.id === "animation");
assert.equal(
  animationGroup.items.length,
  filterEntries(entries, { cats: ["animation"], q: "" }).length,
  "the Animation group lists every Animation tool"
);

const three = filterEntries(entries, { cats: ["3d"], q: "" });
assert.ok(three.length > 0 && three.length < entries.length);
assert.ok(three.every((entry) => entry.topics.includes("3d")), "3D filter returned a non-3D item");

const names = new Set(three.map((entry) => entry.name));
for (const required of ["Blender", "TRELLIS.2", "ComfyUI", "Pascal Editor", "Unreal MCP"]) {
  assert.ok(names.has(required), `3D filter missed ${required}`);
}
for (const banned of ["n8n", "Ollama", "Bitwarden", "God's Eye View", "GSAP", "FFmpeg"]) {
  assert.ok(!names.has(banned), `3D filter included ${banned}`);
}

const money = filterEntries(entries, { cats: ["money"], q: "" });
const both = filterEntries(entries, { cats: ["3d", "money"], q: "" });
const overlap = three.filter((entry) => entry.topics.includes("money")).length;
assert.equal(both.length, three.length + money.length - overlap);
assert.ok(both.every((entry) => entry.topics.includes("3d") || entry.topics.includes("money")));
assert.ok(both.length < entries.length);

const searched = filterEntries(entries, { cats: ["3d"], q: "blender" });
assert.ok(searched.length >= 1);
assert.ok(searched.every((entry) => entry.topics.includes("3d")));
assert.ok(searched.some((entry) => entry.name === "Blender"));

const animation = filterEntries(entries, { cats: ["animation"], q: "" });
assert.ok(animation.length > 0 && animation.length < entries.length);
assert.ok(animation.every((entry) => entry.topics.includes("animation")));
for (const required of ["GSAP", "Remotion", "Blender", "lemo-opuscar"]) {
  assert.ok(animation.some((entry) => entry.name === required), `Animation missed ${required}`);
}
for (const banned of ["FFmpeg", "ComfyUI", "n8n", "Ollama"]) {
  assert.ok(!animation.some((entry) => entry.name === banned), `Animation included ${banned}`);
}

const video = filterEntries(entries, { cats: ["video"], q: "" });
assert.ok(video.every((entry) => entry.topics.includes("video")));
assert.ok(video.some((entry) => entry.name === "FFmpeg"));
assert.ok(!video.some((entry) => entry.name === "n8n"));
assert.ok(!video.some((entry) => entry.name === "Whisper"));

const voice = filterEntries(entries, { cats: ["voice"], q: "" });
assert.ok(voice.every((entry) => entry.topics.includes("voice")));
assert.ok(voice.some((entry) => entry.name === "Whisper"));
assert.ok(!voice.some((entry) => entry.name === "Blender"));

const coding = filterEntries(entries, { cats: ["coding"], q: "" });
assert.ok(coding.every((entry) => entry.topics.includes("coding")));
assert.ok(coding.some((entry) => entry.name === "Cursor"));
assert.ok(coding.some((entry) => entry.name === "Rust Anything"));
assert.ok(!coding.some((entry) => entry.name === "Blender"));
const rustSearch = filterEntries(entries, { cats: [], q: "rust anything" });
assert.ok(rustSearch.some((entry) => entry.name === "Rust Anything" && entry.repo === "erkamyaman/rust-anything"));

const memory = filterEntries(entries, { cats: ["memory"], q: "" });
assert.ok(memory.every((entry) => entry.topics.includes("memory")));
assert.ok(memory.some((entry) => entry.name === "Claude-Mem"));

const connectors = filterEntries(entries, { cats: ["connectors"], q: "" });
assert.ok(connectors.every((entry) => entry.topics.includes("connectors")));
assert.ok(connectors.some((entry) => entry.name === "Playwright MCP"));
assert.ok(connectors.some((entry) => entry.name === "Rust Anything"));
assert.ok(!connectors.some((entry) => entry.name === "n8n"));

const index = buildIndex(entries);
const near = closeMatches(index, { q: "photo into a mesh", minScore: 0.2 });
const nearNames = near.map((hit) => hit.entry.name);
assert.ok(nearNames.includes("Instant Meshes") || nearNames.includes("TRELLIS.2"));
assert.ok(!nearNames.includes("n8n"));
const near3d = closeMatches(index, { q: "photo into a mesh", cats: ["3d"], minScore: 0.2 });
assert.ok(near3d.length > 0);
assert.ok(near3d.every((hit) => hit.entry.topics.includes("3d")));
assert.equal(closeMatches(index, { q: "photo into a mesh", cats: ["money"], minScore: 0.2 }).length, 0);

console.log(`filter ok: ${three.length} in 3D, ${animation.length} in Animation, ${video.length} in Video`);
