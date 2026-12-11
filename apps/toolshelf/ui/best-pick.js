// Which tool the Best pick card shows, and the tools it pairs with. Kept
// apart from app.js so it can be tested without a window
// (tests/best-pick.test.mjs).
//
// unusable holds the names the router's usable() check rejects (a deleted
// repo). The app gets it from the unusable_tools command. Such a tool stays
// in the plain list with its note, but the card never offers it.
(function (root) {
  function choose(rows, tools, unusable) {
    const skip = unusable || new Set();
    const offered = rows.filter((tool) => !skip.has(tool.name));
    if (!offered.length) return null;
    const best = offered[0];
    const known = new Map(tools.filter((tool) => !skip.has(tool.name)).map((tool) => [tool.name, tool]));
    const picks = [];
    for (const name of best.pairs_with || []) {
      const tool = known.get(name);
      if (tool && tool.name !== best.name && !picks.some((item) => item.name === tool.name)) picks.push(tool);
      if (picks.length === 3) break;
    }
    for (const tool of offered.slice(1)) {
      if (picks.length >= 3) break;
      const other = (tool.category || "") !== (best.category || "");
      if (other && !picks.some((item) => item.name === tool.name)) picks.push(tool);
    }
    return { best: best, picks: picks.slice(0, 3) };
  }

  root.bestPick = { choose: choose };
})(typeof globalThis !== "undefined" ? globalThis : this);
