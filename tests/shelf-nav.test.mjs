import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const sandbox = {};
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(new URL("../apps/toolshelf/ui/shelf-nav.js", import.meta.url), "utf8"), sandbox);
const { planShelfJump, toggleFold, activeFromOffsets } = sandbox.shelfNav;

const shelves = ["A", "B", "C", "D", "E", "F"];

const jump = planShelfJump({
  cat: "",
  q: "",
  allShut: false,
  shut: ["F"],
  letter: "F",
  shelves,
  visibleLetters: shelves,
  visibleWithoutCategory: shelves,
});
assert.equal(jump.active, "F");
assert.equal(jump.shut.includes("F"), false);
assert.equal(jump.cat, "");

const fromFilter = planShelfJump({
  cat: "3d",
  q: "",
  allShut: false,
  shut: [],
  letter: "F",
  shelves,
  visibleLetters: ["A", "E"],
  visibleWithoutCategory: shelves,
});
assert.equal(fromFilter.cat, "");
assert.equal(fromFilter.q, "");
assert.equal(fromFilter.active, "F");

const fromSearch = planShelfJump({
  cat: "",
  q: "blender",
  allShut: true,
  shut: [],
  letter: "F",
  shelves,
  visibleLetters: ["E"],
  visibleWithoutCategory: ["E"],
});
assert.equal(fromSearch.q, "");
assert.equal(fromSearch.allShut, false);
assert.equal(fromSearch.shut.includes("F"), false);
assert.equal(fromSearch.shut.includes("A"), true);
assert.equal(fromSearch.shut.includes("E"), true);

const folded = toggleFold({ allShut: false, shut: [], letter: "F", shelves });
assert.deepEqual([...folded.shut], ["F"]);
const opened = toggleFold({ allShut: false, shut: ["F"], letter: "F", shelves });
assert.deepEqual([...opened.shut], []);
const oneOpen = toggleFold({ allShut: true, shut: [], letter: "F", shelves });
assert.equal(oneOpen.allShut, false);
assert.equal(oneOpen.shut.includes("F"), false);
assert.equal(oneOpen.shut.includes("E"), true);

const rows = [
  { letter: "A", top: 0 },
  { letter: "E", top: 400 },
  { letter: "F", top: 900 },
];
assert.equal(activeFromOffsets(rows, 0), "A");
assert.equal(activeFromOffsets(rows, 420), "E");
assert.equal(activeFromOffsets(rows, 910), "F");

console.log("shelf-nav ok");
