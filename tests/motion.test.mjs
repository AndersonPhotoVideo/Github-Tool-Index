import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const sandbox = {};
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(new URL("../apps/toolshelf/ui/motion.js", import.meta.url), "utf8"), sandbox);
const m = sandbox.motion;
const plain = (value) => JSON.parse(JSON.stringify(value));

// The two easings the approved preview uses.
assert.equal(m.EASE_OUT, "cubic-bezier(0.23, 1, 0.32, 1)");
assert.equal(m.EASE_IN_OUT, "cubic-bezier(0.77, 0, 0.175, 1)");

// Only a pointer starts an animation. Keyboard actions (Ctrl K, typing, Enter) never animate.
assert.equal(m.animates("pointer"), true);
assert.equal(m.animates("key"), false);
assert.equal(m.animates(""), false);

// Reduced motion: nothing moves or resizes, only opacity is left.
const moves = (frames) => frames.some((frame) => "transform" in frame || "filter" in frame);
for (const name of ["viewIn", "cardIn", "labelOut", "labelIn", "exampleOut", "exampleIn"]) {
  const full = plain(m[name](false));
  const calm = plain(m[name](true));
  assert.ok(moves(full), `${name} moves when motion is allowed`);
  assert.ok(!moves(calm), `${name} only fades under reduced motion`);
  assert.ok(calm.every((frame) => "opacity" in frame), `${name} still fades under reduced motion`);
}

// The exact values from the preview.
assert.deepEqual(plain(m.viewIn(false)), [{ opacity: 0, transform: "translateY(6px)" }, { opacity: 1, transform: "none" }]);
assert.equal(m.viewMs(false), 200);
assert.equal(m.viewMs(true), 150);
assert.deepEqual(plain(m.cardIn(false)), [{ opacity: 0, transform: "scale(0.97)" }, { opacity: 1, transform: "none" }]);
assert.deepEqual(plain(m.labelOut(false)), [{ opacity: 1, filter: "blur(0)" }, { opacity: 0, filter: "blur(2px)" }]);
assert.deepEqual(plain(m.labelIn(false)), [{ opacity: 0, filter: "blur(2px)" }, { opacity: 1, filter: "blur(0)" }]);
assert.deepEqual(plain(m.listFade()), [{ opacity: 0.35 }, { opacity: 1 }]);
assert.deepEqual(plain(m.exampleIn(false)), [{ opacity: 0, transform: "translateY(8px)" }, { opacity: 1, transform: "none" }]);
assert.deepEqual(plain(m.exampleOut(false)), [{ opacity: 1, transform: "none" }, { opacity: 0, transform: "translateY(-8px)" }]);

// Fold state of one shelf: Fold all wins, otherwise the shelf's own switch.
assert.equal(m.folded("B", true, new Set()), true);
assert.equal(m.folded("B", false, new Set(["B"])), true);
assert.equal(m.folded("B", false, new Set(["C"])), false);

// The sidebar marker sits on the active shelf's row, and hides when no shelf is active.
const rows = [{ letter: "A", top: 0, height: 36 }, { letter: "B", top: 38, height: 36 }, { letter: "E", top: 152, height: 37 }];
assert.deepEqual(plain(m.markerAt(rows, "E")), { show: true, y: 152, h: 37 });
assert.deepEqual(plain(m.markerAt(rows, "")), { show: false });
assert.deepEqual(plain(m.markerAt(rows, "Z")), { show: false });

// The Add to shelf button's words, in order: before, the moment it is added, then settled.
assert.deepEqual(plain(m.ADD_STEPS), ["Add to shelf", "✓ Added", "Remove"]);

// R6: three real example jobs from the product's docs, shown once per app launch.
assert.deepEqual(plain(m.EXAMPLES), ["a web scraper that saves to a database", "remove the background from a photo", "red team my web app"]);
const store = new Map();
const session = { getItem: (key) => (store.has(key) ? store.get(key) : null), setItem: (key, value) => store.set(key, String(value)) };
assert.equal(m.examplesDue(session), true, "the first look at the empty box shows the examples");
assert.equal(m.examplesDue(session), false, "then they rest for the rest of this launch");
const broken = { getItem: () => { throw new Error("no storage"); }, setItem: () => { throw new Error("no storage"); } };
assert.equal(m.examplesDue(broken), true, "no storage: this page load still shows them (boot asks once)");

console.log("motion ok");
