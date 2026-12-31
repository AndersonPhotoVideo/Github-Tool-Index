import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const sandbox = {};
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(new URL("../apps/toolshelf/ui/kit-view.js", import.meta.url), "utf8"), sandbox);
const kit = sandbox.kitView;

const own = { name: "photo-cleaner", kind: "skill", mine: true, local_path: "D:\\my-skills\\photo-cleaner" };
const shelfOnly = { name: "pdf-forms", kind: "skill", local_path: "" };
const app = { name: "ComfyUI", kind: "app", local_path: "" };

// Which buttons a row gets: both when there is a copy here, only Send to Claude
// when there is not, none for anything that is not a skill.
assert.equal(kit.canAdd(own), true);
assert.equal(kit.canAdd(shelfOnly), false, "no copy on this computer");
assert.equal(kit.canAdd(app), false);
assert.match(kit.actionsHtml(own), /data-kit="add"[^>]*>Add to project<\/button>/);
assert.match(kit.actionsHtml(own), /data-kit="send"[^>]*>Send to Claude<\/button>/);
assert.doesNotMatch(kit.actionsHtml(shelfOnly), /Add to project/);
assert.match(kit.actionsHtml(shelfOnly), /Send to Claude/);
assert.equal(kit.actionsHtml(app), "");
assert.equal(kit.actionsHtml(null), "");

// The destination is relative to the project and uses the source folder's name.
assert.equal(kit.folderName(own), "photo-cleaner");
assert.equal(kit.folderName({ name: "x", local_path: "" }), "x");
assert.equal(kit.destination(null, "claude-code", own), ".claude/skills/photo-cleaner");
assert.equal(kit.destination(null, "codex", own), ".agents/skills/photo-cleaner");
assert.equal(kit.destination(null, "cursor", own), ".cursor/skills/photo-cleaner");
assert.equal(kit.destination(null, "vim", own), "");
assert.ok(!/[A-Za-z]:/.test(kit.destination(null, "claude-code", own)), "never a drive path");
assert.deepEqual([...kit.AGENTS.map((agent) => agent.label)], ["Claude Code", "Codex", "Cursor"]);
assert.equal(kit.agentFolder([{ id: "a", folder: "f" }], "a"), "f", "the list from Rust wins");

// The folders line and rows.
assert.equal(kit.foldersLine({ folders: [], total: 0 }), "No skills folder yet");
assert.equal(kit.foldersLine({ folders: [{}], total: 1 }), "1 skill from 1 folder");
assert.equal(kit.foldersLine({ folders: [{}, {}], total: 12 }), "12 skills from 2 folders");
const saved = kit.folderRowHtml({ path: "D:\\my-skills", count: 3, from_env: false });
assert.match(saved, /data-kit="remove-folder" data-path="D:\\my-skills"/);
assert.match(saved, /3 skills/);
const fromEnv = kit.folderRowHtml({ path: "D:\\env", count: 1, from_env: true });
assert.doesNotMatch(fromEnv, /remove-folder/, "a folder set in the settings cannot be removed here");
assert.match(fromEnv, /Set by the TOOLSHELF_SKILLS_DIR setting\. Change it there\./, "the row says why there is no Remove");
assert.doesNotMatch(saved, /Set by the TOOLSHELF_SKILLS_DIR/);
assert.match(kit.folderRowHtml({ path: "D:\\empty", count: 0, from_env: false }), /No skills found/);
assert.equal(kit.foldersHtml({ folders: [] }), "");
assert.match(kit.emptyHtml(), /data-kit="add-folder"[^>]*>Add folder<\/button>/);
assert.match(kit.suggestionsHtml([{ path: "C:\\h\\.claude\\skills", count: 4 }]), /Nothing is added until you click/);
assert.match(kit.suggestionsHtml([{ path: "C:\\h\\.claude\\skills", count: 4 }]), /data-kit="use-folder"/);
assert.equal(kit.suggestionsHtml([]), "");

// A skill's own words are never taken as HTML.
const nasty = '<img src=x onerror=alert(1)>"&';
for (const html of [
  kit.folderRowHtml({ path: nasty, count: 1 }),
  kit.projectRowHtml({ name: nasty, folder: nasty, state: "current" }),
  kit.pickRowHtml({ name: nasty, why: nasty, on_shelf: true, can_add: true }, new Set(), "picks"),
  kit.resultLineHtml(nasty, { status: "copied", message: nasty }),
  kit.errorLineHtml(nasty, nasty),
  kit.actionsHtml({ name: nasty, kind: "skill", local_path: nasty }),
]) {
  assert.ok(!html.includes("<img"), html);
  assert.ok(html.includes("&lt;img"), html);
}

// The state of a project skill, and when Update is offered.
assert.equal(kit.stateText("out_of_date"), "Shelf copy is newer");
assert.equal(kit.stateText("changed_in_project"), "Changed in this project");
assert.equal(kit.stateText("not_from_shelf"), "Not from your shelf");
assert.equal(kit.stateText("current"), "Up to date");
assert.equal(kit.stateText("???"), "");
const old = kit.projectRowHtml({ name: "tidy", folder: ".claude/skills/tidy", state: "out_of_date" });
assert.match(old, /data-kit="update" data-name="tidy">Update<\/button>/);
// Every project row shows its state in words.
for (const [state, words] of [["current", "Up to date"], ["out_of_date", "Shelf copy is newer"], ["changed_in_project", "Changed in this project"], ["not_from_shelf", "Not from your shelf"]]) {
  assert.match(kit.projectRowHtml({ name: "n", folder: "f", state }), new RegExp(`class="tag[^"]*">${words}</span>`), state);
}
for (const state of ["current", "changed_in_project", "not_from_shelf"]) {
  assert.doesNotMatch(kit.projectRowHtml({ name: "tidy", folder: "f", state }), /Update/, `${state} offers no update`);
}
assert.match(kit.projectListHtml([], ".claude/skills"), /No skills in \.claude\/skills yet/);

// What can be ticked: only a skill that is on the shelf with a copy here.
assert.equal(kit.tickable({ on_shelf: true, can_add: true }), true);
assert.equal(kit.tickable({ on_shelf: true, can_add: false }), false);
assert.equal(kit.tickable({ on_shelf: false, can_add: true }), false);
assert.equal(kit.tickable({ can_add: true }), true, "a suggestion has no on_shelf field");
const unknown = kit.pickRowHtml({ name: "made-up", why: "x", on_shelf: false, can_add: false }, new Set(["made-up"]), "picks");
assert.match(unknown, /<span class="tag unv">Not on your shelf<\/span>/, "a visible tag, not only a greyed box");
assert.match(unknown, /disabled/);
assert.doesNotMatch(unknown, /checked/, "an unknown name is never ticked");
const noCopy = kit.pickRowHtml({ name: "pdf-forms", why: "x", on_shelf: true, can_add: false }, new Set(), "picks");
assert.match(noCopy, /No copy on this PC/);
assert.match(noCopy, /data-kit="send"/, "it can still be sent to Claude");
const ready = kit.pickRowHtml({ name: "a", why: "w", on_shelf: true, can_add: true, yours: true, in_project: "no" }, new Set(["a"]), "suggested");
assert.match(ready, /data-group="suggested"/);
assert.match(ready, /checked/);
assert.match(ready, /class="tag yours">Yours</);
assert.doesNotMatch(ready, /disabled/);
assert.match(kit.pickRowHtml({ name: "a", on_shelf: true, can_add: true, in_project: "current" }, new Set(), "g"), /Already in project/);
const renamed = kit.pickRowHtml({ name: "comfyui", shelf_name: "comfyui (your skill)", on_shelf: true, can_add: true }, new Set(), "picks");
assert.match(renamed, /data-name="comfyui \(your skill\)"/, "the shelf's own name is what gets added");

// Add N selected: only what is ticked and can still be added, each once.
const picks = [
  { name: "a", on_shelf: true, can_add: true },
  { name: "made-up", on_shelf: false, can_add: false },
  { name: "b", shelf_name: "b (your skill)", on_shelf: true, can_add: true },
];
const suggested = [{ name: "a", can_add: true }, { name: "c", can_add: false }, { name: "d", can_add: true }];
const ticked = new Set(["a", "made-up", "b (your skill)", "c"]);
assert.deepEqual([...kit.selectedNames([picks, suggested], ticked)], ["a", "b (your skill)"]);
assert.deepEqual([...kit.selectedNames([picks, suggested], new Set())], []);
assert.deepEqual([...kit.selectedNames([], ticked)], []);
assert.equal(kit.addSelectedLabel(0), "Add selected");
assert.equal(kit.addSelectedLabel(3), "Add 3 selected");

// A conflict asks before replacing and says the old copy is kept.
const conflict = kit.resultLineHtml("tidy", { status: "conflict", message: "This project already has a different 'tidy'. Replace it? The old copy is kept, not deleted." });
assert.match(conflict, /data-kit="replace" data-name="tidy"/);
assert.match(conflict, /old copy is kept/);
assert.doesNotMatch(kit.resultLineHtml("tidy", { status: "copied", message: "Added 3 files. Copy checked against your shelf." }), /replace/);
assert.equal(kit.projectLabel("D:\\work\\my site\\"), "my site");
assert.equal(kit.projectLabel(""), "");

// The by-hand copy box holds the text escaped, in a read-only box that can be selected.
const box = kit.copyBoxHtml('Add <b>x</b> & "y"');
assert.match(box, /<textarea[^>]*readonly[^>]*>Add &lt;b&gt;x&lt;\/b&gt; &amp; &quot;y&quot;<\/textarea>/);
assert.match(box, /data-copybox="close"/);
assert.match(box, /Select the text below/);

console.log("kit-view ok");
