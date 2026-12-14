import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const sandbox = {};
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(new URL("../apps/toolshelf/ui/trending-view.js", import.meta.url), "utf8"), sandbox);
const { status, rowHtml, fmtStars, subLine } = sandbox.trendingView;

const tools = [
  { name: "rembg", repo: "danielgatis/rembg" },
  { name: "photo-cut", repo: "acme/photo-cut", unchecked: true },
  { name: "Figma", repo: "" },
];
const hot = { repo: "magnitudedev/magnitude", about: "Open source inference engine", stars: 16600, gained: 6347, lang: "Rust", topics: [] };

// Where a trending repo stands: on the checked shelf, added by this person, or neither.
assert.equal(status({ repo: "DanielGatis/REMBG" }, tools), "shelf");
assert.equal(status({ repo: "acme/photo-cut" }, tools), "own");
assert.equal(status(hot, tools), "none");
assert.equal(status({ repo: "" }, tools), "none", "a tool with no repo never matches an empty repo");

// The button offers the one thing that fits where the repo stands.
// The words sit in their own span (.lbl on the button, .tx on the tag) so the
// Added moment can blur the words while the button and tag stay put.
assert.match(rowHtml(hot, 0, 6347, "week", "none"), /data-act="add"[^>]*><span class="lbl">Add to shelf<\/span><\/button>/);
assert.match(rowHtml(hot, 0, 6347, "week", "own"), /data-act="remove"[^>]*><span class="lbl">Remove<\/span><\/button>/);
assert.match(rowHtml(hot, 0, 6347, "week", "shelf"), /data-act="open"[^>]*><span class="lbl">Open on shelf<\/span><\/button>/);
assert.match(rowHtml(hot, 0, 6347, "week", "none"), /<span class="tag unv"><span class="tx">Not on the shelf<\/span><\/span>/);
assert.match(rowHtml(hot, 0, 6347, "week", "own"), /<span class="tag unv"><span class="tx">Added by you<\/span><\/span>/);
assert.match(rowHtml(hot, 0, 6347, "week", "shelf"), /<span class="tag pc"><span class="tx">On the shelf<\/span><\/span>/);

// Stars gained show only on the lists that measure a gain.
assert.match(rowHtml(hot, 0, 6347, "week", "none"), /\+6,347 this week/);
assert.match(rowHtml(hot, 0, 6347, "month", "none"), /\+6,347 this month/);
assert.doesNotMatch(rowHtml({ ...hot, gained: null }, 0, 16600, "ever", "none"), /this week|this month|\+/);

// The line under a row is as long as the repo's share of the top repo.
assert.match(rowHtml(hot, 0, 6347, "week", "none"), /class="bar" style="width:100%"/);
assert.match(rowHtml({ ...hot, gained: 3173.5 }, 1, 6347, "week", "none"), /class="bar" style="width:50%"/);
assert.match(rowHtml(hot, 0, 6347, "week", "none"), /class="row trow top"/);
assert.doesNotMatch(rowHtml(hot, 1, 6347, "week", "none"), /trow top/);

// GitHub text is not trusted: it is shown as text, never as markup.
const nasty = rowHtml({ ...hot, repo: 'evil/"><script>x</script>', about: "<img src=x onerror=alert(1)>" }, 0, 1, "week", "none");
assert.doesNotMatch(nasty, /<img|<script/);
assert.match(nasty, /&lt;img src=x/);

assert.equal(fmtStars(568548), "569k");
assert.equal(fmtStars(22500), "22.5k");
assert.equal(fmtStars(16000), "16k");
assert.equal(fmtStars(950), "950");

assert.equal(
  subLine({ updated: "Dec 10, 2026" }, [{ repo: "danielgatis/rembg" }, hot], tools),
  "Updated Dec 10, 2026 · 2 repos · 1 already on the shelf",
);
assert.equal(
  subLine({ updated: "Dec 10, 2026", note: "This week is from Dec 9, 2026." }, [hot], tools),
  "Updated Dec 10, 2026 · 1 repo · 0 already on the shelf · This week is from Dec 9, 2026.",
);

console.log("trending-view ok");
