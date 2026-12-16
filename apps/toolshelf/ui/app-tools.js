// Labels, cost tags and filtering for one tool or a list of tools.

function kindLabel(kind) { return KIND_LABEL[kind] || ""; }
function face(kind) { return KIND_FACE[kind] || "Tool"; }
function statusTag(tool) {
  if (tool.unchecked) return `<span class="tag unv">Not checked</span>`;
  if (tool.mine) return `<span class="tag yours" title="In a skills folder you added. It stays on this computer.">Yours</span>`;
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
function countTopic(id) {
  if (!id) return state.tools.length;
  return state.tools.filter((tool) => (tool.topics || []).includes(id)).length;
}
function shelfOf(tool) { return tool.shelf || ""; }

// The filter rules (topic, search words, cost, search ranking) live in Rust:
// shelf_core::list_view. The page asks again only when one of its inputs or
// the tool list itself changed.
function listKey() { return JSON.stringify([state.cat, state.q, state.cost, state.meaning]); }
function listFresh() { return !!state.list && state.list.key === listKey() && state.list.tools === state.tools; }
async function loadList() {
  const key = listKey();
  const tools = state.tools;
  let view = null;
  try {
    view = await window.__TAURI_INTERNALS__.invoke("list_view", {
      cat: state.cat,
      q: state.q,
      cost: state.cost,
      meaning: Array.isArray(state.meaning) ? state.meaning : null,
    });
  } catch (err) {
    console.error(err);
  }
  if (!view) view = { names: tools.map((tool) => tool.name), cost_counts: [], shelves: [], shelves_any_topic: [] };
  return { ...view, key, tools };
}
function costCount(id) {
  const pair = ((state.list && state.list.cost_counts) || []).find(([key]) => key === id);
  return pair ? pair[1] : 0;
}
function visible() {
  const byName = new Map(state.tools.map((tool) => [tool.name, tool]));
  return ((state.list && state.list.names) || []).map((name) => byName.get(name)).filter(Boolean);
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
