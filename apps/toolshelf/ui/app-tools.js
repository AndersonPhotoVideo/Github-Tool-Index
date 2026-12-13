// Labels, cost tags and filtering for one tool or a list of tools.

function kindLabel(kind) { return KIND_LABEL[kind] || ""; }
function face(kind) { return KIND_FACE[kind] || "Tool"; }
function statusTag(tool) {
  if (tool.unchecked) return `<span class="tag unv">Not checked</span>`;
  return tool.on_pc ? `<span class="tag pc">On your PC</span>` : "";
}
function costLabel(cost) {
  const key = String(cost || "").toLowerCase();
  if (key === "free") return "Free";
  if (key === "free_only") return "Free only";
  if (key === "freemium") return "Freemium";
  if (key === "paid") return "Paid";
  if (key === "unknown") return "Unknown";
  return "";
}
function costTag(tool) {
  const label = costLabel(tool.cost);
  if (!label) return "";
  const note = tool.cost_note ? ` title="${escapeHtml(tool.cost_note)}"` : "";
  return `<span class="tag"${note}>${label}</span>`;
}
function toolLink(tool) {
  if (tool.link) return { href: tool.link, label: String(tool.link).replace(/^https?:\/\//, "") };
  if (tool.repo && String(tool.repo).includes("/")) return { href: `https://github.com/${tool.repo}`, label: tool.repo };
  return null;
}
function effect(kind) {
  if (kind === "skill") return "Works right away";
  if (kind === "mcp") return "Adds a power";
  return "Idle until used";
}
function entryMatchesCost(entry, cost) {
  const want = String(cost || "").trim().toLowerCase();
  if (!COST_FILTERS.has(want)) return true;
  const tag = String(entry.cost || "").toLowerCase();
  if (want === "free") return tag === "free" || tag === "freemium";
  if (want === "free_only") return tag === "free";
  return tag === want;
}
function filterEntries(entries, cats, q, cost) {
  const selected = cats.filter(Boolean);
  const query = (q || "").trim().toLowerCase();
  return entries.filter((entry) => {
    if (!entryMatchesCost(entry, cost)) return false;
    if (selected.length && !(entry.topics || []).some((topic) => selected.includes(topic))) return false;
    if (!query) return true;
    const keywords = Array.isArray(entry.keywords) ? entry.keywords.join(" ") : "";
    const hay = [entry.name, entry.summary, entry.description, entry.how_used, entry.repo || "", keywords, kindLabel(entry.kind), (entry.topics || []).join(" ")].join("\n").toLowerCase();
    return hay.includes(query);
  });
}
function countTopic(id) {
  if (!id) return state.tools.length;
  return state.tools.filter((tool) => (tool.topics || []).includes(id)).length;
}
function shelfOf(tool) { return tool.shelf || ""; }
function visible() {
  const query = state.q.trim();
  if (query && Array.isArray(state.meaning)) {
    const byName = new Map(state.tools.map((tool) => [tool.name, tool]));
    let rows = state.meaning.map((name) => byName.get(name)).filter(Boolean);
    if (state.cat) rows = rows.filter((tool) => (tool.topics || []).includes(state.cat));
    if (state.cost) rows = rows.filter((tool) => entryMatchesCost(tool, state.cost));
    return rows.slice(0, 12);
  }
  return filterEntries(state.tools, state.cat ? [state.cat] : [], state.q, state.cost);
}

function isDescription(query) {
  const text = query.trim().toLowerCase();
  if (!text) return false;
  return !state.tools.some((tool) => tool.name.toLowerCase() === text);
}

function whyLine(tool) {
  const source = (tool.description || "").trim() || (tool.use_cases && tool.use_cases[0]) || tool.summary || "";
  const sentence = source.split(/(?<=\.)\s/)[0] || source;
  return sentence.length > 180 ? `${sentence.slice(0, 177)}…` : sentence;
}

function recommendation(rows) {
  if (!isDescription(state.q)) return null;
  const choice = bestPick.choose(rows, state.tools, state.unusable);
  if (!choice) return null;
  return { best: choice.best, why: whyLine(choice.best), picks: choice.picks };
}
