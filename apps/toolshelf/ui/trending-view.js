// How one row of the Trending on GitHub view is drawn. Kept apart from app.js
// so it can be tested without a window (tests/trending-view.test.mjs).
(function (root) {
  const SPAN = { week: "this week", month: "this month" };

  function esc(value) {
    return String(value == null ? "" : value).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }

  // "shelf": on the checked list. "own": this person added it. "none": neither.
  function status(row, tools) {
    const repo = String(row.repo || "").toLowerCase();
    if (!repo) return "none";
    const hit = (tools || []).find((tool) => String(tool.repo || "").toLowerCase() === repo);
    if (!hit) return "none";
    return hit.unchecked ? "own" : "shelf";
  }

  function fmtStars(count) {
    if (count < 1000) return String(count);
    const k = count / 1000;
    return (k >= 100 ? String(Math.round(k)) : k.toFixed(1).replace(/\.0$/, "")) + "k";
  }

  function rowHtml(row, index, max, period, where) {
    const parts = String(row.repo || "").split("/");
    const owner = parts.length > 1 ? parts[0] + "/" : "";
    const name = parts.length > 1 ? parts.slice(1).join("/") : parts[0];
    const measure = row.gained != null ? row.gained : row.stars;
    const width = Math.max(2, Math.round((100 * measure) / Math.max(max, 1)));
    const gain = row.gained != null && SPAN[period] ? `<span class="tag gain">+${Number(row.gained).toLocaleString("en-US")} ${SPAN[period]}</span>` : "";
    const lang = row.lang ? `<span class="tag">${esc(row.lang)}</span>` : "";
    const tag = where === "shelf" ? `<span class="tag pc">On the shelf</span>` : where === "own" ? `<span class="tag unv">Added by you</span>` : `<span class="tag unv">Not on the shelf</span>`;
    const act = where === "shelf" ? `<button type="button" class="quiet" data-act="open">Open on shelf</button>` : where === "own" ? `<button type="button" class="quiet" data-act="remove">Remove</button>` : `<button type="button" data-act="add">Add to shelf</button>`;
    return `<article class="row trow${index === 0 ? " top" : ""}" data-repo="${esc(row.repo)}"><span class="kt rank">${index + 1}</span><div class="rb"><h2><span class="own">${esc(owner)}</span>${esc(name)}</h2><p>${esc(row.about || "No description on GitHub.")}</p></div><div class="rt">${gain}<span class="tag stars">★ ${fmtStars(row.stars || 0)}</span>${lang}${tag}</div><div class="act">${act}</div><i class="bar" style="width:${width}%"></i></article>`;
  }

  function subLine(data, rows, tools) {
    const on = rows.filter((row) => status(row, tools) === "shelf").length;
    const count = `${rows.length} ${rows.length === 1 ? "repo" : "repos"}`;
    const base = `Updated ${data.updated || "today"} · ${count} · ${on} already on the shelf`;
    return data.note ? `${base} · ${data.note}` : base;
  }

  root.trendingView = { status: status, rowHtml: rowHtml, fmtStars: fmtStars, subLine: subLine, esc: esc };
})(typeof window !== "undefined" ? window : globalThis);
