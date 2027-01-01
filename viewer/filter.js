/**
 * Shelf filter. The page and tests/filter.test.mjs both use this.
 * A category match is "any selected topic". Search is an extra AND.
 * No category selected means every entry.
 */

export const KIND_LABEL = {
  skill: "Skill",
  tool: "Tool",
  app: "App",
  model: "Model",
  mcp: "Connector",
  library: "Library",
};

const COST_FILTERS = new Set(["free", "free_only", "freemium", "paid", "unknown"]);

function entryMatchesCost(entry, cost) {
  const want = String(cost || "").trim().toLowerCase();
  if (!COST_FILTERS.has(want)) return true;
  const tag = String(entry.cost || "").toLowerCase();
  if (want === "free") return tag === "free" || tag === "freemium";
  if (want === "free_only") return tag === "free";
  return tag === want;
}

export function filterEntries(entries, { cats = [], q = "", cost = "" } = {}) {
  const selected = new Set(cats.filter(Boolean));
  const query = q.trim().toLowerCase();
  const want = String(cost || "").trim().toLowerCase();
  return entries.filter((entry) => {
    if (!entryMatchesCost(entry, want)) {
      return false;
    }
    if (selected.size > 0 && !entry.topics.some((topic) => selected.has(topic))) {
      return false;
    }
    if (!query) return true;
    const keywords = Array.isArray(entry.keywords) ? entry.keywords.join(" ") : "";
    const haystack = [
      entry.name,
      entry.summary,
      entry.description,
      entry.how_used,
      entry.repo,
      keywords,
      (entry.use_when || []).join("\n"),
      KIND_LABEL[entry.kind] || "",
      (entry.topics || []).join(" "),
    ]
      .join("\n")
      .toLowerCase();
    return haystack.includes(query);
  });
}

export function groupEntries(entries, cats, topicOrder) {
  const selected = cats.filter(Boolean);
  const homes = selected.length ? selected : topicOrder;
  const groups = homes.map((id) => ({ id, items: [] }));
  const byId = new Map(groups.map((group) => [group.id, group]));

  const sorted = [...entries].sort((a, b) =>
    a.name.localeCompare(b.name, undefined, { sensitivity: "base" })
  );

  for (const entry of sorted) {
    if (selected.length) {
      const home = selected.find((id) => entry.topics.includes(id));
      const group = byId.get(home);
      if (group) group.items.push(entry);
      continue;
    }
    // Everything view: list the tool under each box it belongs to.
    const seen = new Set();
    for (const topic of entry.topics) {
      if (seen.has(topic)) continue;
      seen.add(topic);
      const group = byId.get(topic);
      if (group) group.items.push(entry);
    }
  }

  return groups.filter((group) => group.items.length > 0);
}
