import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const read = (p) => fs.readFileSync(new URL(p, import.meta.url), "utf8");
const sandbox = {};
vm.createContext(sandbox);
for (const file of ["kit-view.js", "picks-view.js"]) vm.runInContext(read(`../apps/toolshelf/ui/${file}`), sandbox);
const picks = sandbox.picksView;

const blender = { name: "Blender", kind: "app", repo: "blender/blender", link: "", local_path: "" };
const own = { name: "tidy", kind: "skill", repo: "", link: "", local_path: "D:\\s\\tidy" };

// The face is the last action used, and says so when the tool is already picked.
assert.equal(picks.face("add", false), "add");
assert.equal(picks.face("add", true), "picked");
assert.equal(picks.face("copy", true), "copy");
assert.equal(picks.face("nonsense", false), "add");

const add = picks.splitHtml(blender, "add", "site");
assert.match(add, /data-pick="add"[^>]*data-name="Blender"/);
assert.match(add, /Add to project/);
assert.match(add, /title="Add to site \(A\)"/, "the tooltip names the project and the key");
assert.match(add, /data-pick="menu"[^>]*aria-label="More for Blender"/);
assert.match(picks.splitHtml(blender, "picked", "site"), /data-pick="remove"[\s\S]*In project/);
assert.match(picks.splitHtml(blender, "copy", ""), /data-pick="copy"[\s\S]*Copy for agent/);

// The menu holds every other action, and only the ones that can work.
const acts = (tool, face, link) => [...picks.menuHtml(tool, face, link).matchAll(/data-pick="([a-z-]+)"/g)].map((m) => m[1]);
assert.deepEqual(acts(blender, "add", "https://x"), ["copy", "add-other", "guide", "open", "copy-link"]);
assert.deepEqual(acts(blender, "copy", "https://x"), ["add", "add-other", "guide", "open", "copy-link"]);
assert.deepEqual(acts(own, "picked", ""), ["copy", "add-other", "guide", "copy-skill", "send"]);
assert.ok(!picks.menuHtml(blender, "add", "https://x").match(/Install</), "never an Install button");

// Words for one and for many.
assert.equal(picks.addLabel(0), "Add tools to project");
assert.equal(picks.addLabel(1), "Add 1 tool to project");
assert.equal(picks.addLabel(3), "Add 3 tools to project");
assert.equal(picks.addedLine(["Blender"], 1, "site"), "Added Blender to site");
assert.equal(picks.addedLine(["a", "b"], 2, "site"), "Added 2 tools to site");
assert.equal(picks.addedLine([], 2, "site"), "Already in site");

// Names from anywhere are never taken as HTML.
const nasty = { ...own, name: '<img src=x>"' };
for (const html of [picks.splitHtml(nasty, "add", nasty.name), picks.menuHtml(nasty, "add", "")]) assert.ok(!html.includes("<img"), html);
console.log("picks view ok");
