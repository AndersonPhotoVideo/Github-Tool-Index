import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const sandbox = {};
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(new URL("../apps/toolshelf/ui/best-pick.js", import.meta.url), "utf8"), sandbox);
const { choose } = sandbox.bestPick;

const tools = fs
  .readFileSync(new URL("../tools.jsonl", import.meta.url), "utf8")
  .split("\n")
  .filter((line) => line.trim())
  .map((line) => JSON.parse(line));
const byName = new Map(tools.map((tool) => [tool.name, tool]));
const rowsOf = (names) => names.map((name) => byName.get(name));
// The app gets this set from the unusable_tools command, which uses the
// router's own usable() check. A deleted repo is the only kind today.
const unusable = new Set(["instagram-scraper"]);

// The order route_order gives "collect suggestions from the public with a form".
const form = rowsOf(["instagram-scraper", "instagrapi", "Plausible", "API Anything", "Antigravity"]);
const card = choose(form, tools, unusable);
assert.ok(card, "a card is still shown");
assert.notEqual(card.best.name, "instagram-scraper", "a deleted repo is never the Best pick");
assert.equal(card.best.name, "instagrapi", "the next row in the same order leads");
assert.ok(!card.picks.some((tool) => tool.name === "instagram-scraper"));

// A deleted repo is not offered as a pairing chip either.
const shelf = [
  { name: "Lead", category: "One", pairs_with: ["Gone", "Other"] },
  { name: "Gone", category: "Two", note: "repo deleted from GitHub" },
  { name: "Other", category: "Three" },
];
const chips = choose(shelf, shelf, new Set(["Gone"]));
assert.equal(chips.best.name, "Lead");
assert.equal(chips.picks.map((tool) => tool.name).join(","), "Other");

// The next search results are not partners. A tool with no pairs shows none.
const alone = [{ name: "Alone", category: "One", pairs_with: [] }, ...shelf];
assert.equal(choose(alone, alone, new Set()).picks.length, 0);

// Only deleted repos: no card at all.
assert.equal(choose(rowsOf(["instagram-scraper"]), tools, unusable), null);

// Nothing to skip: the card is what it was.
const plain = choose(rowsOf(["rembg", "ImageMagick", "Inkscape"]), tools, new Set());
assert.equal(plain.best.name, "rembg");
assert.equal(choose([], tools, unusable), null);

console.log("best-pick ok");
