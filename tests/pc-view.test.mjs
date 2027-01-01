import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const sandbox = { URLSearchParams };
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(new URL("../apps/toolshelf/ui/pc-view.js", import.meta.url), "utf8"), sandbox);
const pc = sandbox.pcView;
const plain = (value) => JSON.parse(JSON.stringify(value));

const sure = (name, answer = null, via = "Windows app") => ({ name, sure: true, via, why: "", answer });
const ask = (name, answer = null) => ({ name, sure: false, via: "", why: `Is it ${name}?`, answer });
const scan = { found: [sure("Blender"), ask("ComfyUI"), ask("httpx"), sure("Ollama")], not_on_shelf: ["Descript"] };
const ctx = { summary: (name) => `About ${name}`, icon: () => "<svg></svg>" };
const none = new Map();

// A sure tool starts ticked. One that is not sure waits for an answer.
assert.equal(pc.value(scan.found[0], none), true);
assert.equal(pc.value(scan.found[1], none), null);
assert.equal(pc.value(sure("Blender", false), none), false, "a saved no wins");
assert.equal(pc.value(ask("ComfyUI", false), none), false);
assert.equal(pc.value(scan.found[0], new Map([["Blender", false]])), false, "a click wins");
assert.deepEqual(plain(pc.counts(scan, none)), { yes: 2, ask: 2 });

// Only what was answered is saved. An open question is saved as neither.
const edits = new Map([["Blender", false], ["ComfyUI", true]]);
assert.deepEqual(plain(pc.answers(scan, edits)), { yes: ["ComfyUI", "Ollama"], no: ["Blender"] });

// Save is on only when it would change the saved file.
assert.equal(pc.changed(scan, none), true, "a first scan has something to save");
const saved = { found: [sure("Blender", true), ask("httpx")], not_on_shelf: [] };
assert.equal(pc.changed(saved, none), false);
assert.equal(pc.changed(saved, new Map([["Blender", false]])), true);
assert.equal(pc.changed(saved, new Map([["Blender", true]])), false, "ticked back");

// One at a time: the next open question, and how far along it is.
assert.deepEqual(plain(pc.question(scan, none, new Set())), { name: "ComfyUI", number: 1, total: 2 });
assert.deepEqual(plain(pc.question(scan, new Map([["ComfyUI", false]]), new Set())), { name: "httpx", number: 2, total: 2 });
assert.deepEqual(plain(pc.question(scan, none, new Set(["ComfyUI"]))), { name: "httpx", number: 2, total: 2 }, "I don't know moves on");
assert.equal(pc.question(scan, none, new Set(["ComfyUI", "httpx"])), null);
assert.equal(pc.question({ found: [ask("httpx", false)], not_on_shelf: [] }, none, new Set()), null, "never asked twice");

// One list: questions first, then ticks, then apps the shelf lacks.
const list = pc.listHtml(scan, none, ctx);
assert.ok(list.indexOf("Not sure about these") < list.indexOf("Found on this PC"));
assert.ok(list.indexOf("Found on this PC") < list.indexOf("not on the shelf yet"));
assert.match(list, /2 to answer/);
assert.match(list, /2 of 2 ticked/);
assert.match(list, /data-pc="yes" data-name="ComfyUI" aria-pressed="false"/);
assert.match(list, /type="checkbox"[^>]*data-pc="tick" data-name="Blender" checked/);
assert.match(list, /About Blender/);
assert.match(list, /data-pc="suggest" data-name="Descript"/);
assert.doesNotMatch(pc.listHtml({ found: [sure("A")], not_on_shelf: [] }, none, ctx), /Not sure|not on the shelf yet/, "empty parts are left out");
assert.match(pc.listHtml({ found: [], not_on_shelf: [] }, none, ctx), /No shelf tools were found/);
assert.doesNotMatch(pc.listHtml(scan, new Map([["Blender", false]]), ctx), /data-name="Blender" checked/);
assert.match(pc.listHtml(scan, new Map([["ComfyUI", false]]), ctx), /data-pc="no" data-name="ComfyUI" aria-pressed="true"/);

// One at a time: one big question, the sure ones under it.
const single = pc.oneHtml(scan, none, new Set(), ctx);
assert.match(single, /Question 1 of 2/);
assert.match(single, /Do you have ComfyUI\?/);
assert.doesNotMatch(single, /Do you have httpx/);
assert.match(single, /data-pc="skip" data-name="ComfyUI"/);
assert.match(single, /data-pc="tick" data-name="Ollama" checked/);
assert.match(pc.oneHtml(saved, none, new Set(["httpx"]), ctx), /No more questions\.[\s\S]*1 you weren’t sure about will be asked again next time/);
assert.match(pc.oneHtml({ found: [sure("A", true)], not_on_shelf: [] }, none, new Set(), ctx), /That’s everything\.<\/h2><p>Check the names/);

// The bar says what Save will do, in the right number.
assert.match(pc.barHtml(scan, none, false), /<b>2 tools<\/b> will be marked as yours, <b>2<\/b> still to answer/);
assert.match(pc.barHtml(saved, none, false), /<b>1 tool<\/b> marked as yours, <b>1<\/b> still to answer/);
assert.match(pc.barHtml(saved, none, false), /data-pc="save" disabled>Saved/);
assert.match(pc.barHtml(scan, none, true), /data-pc="save" disabled>Saving/);

// Only the two layouts, and the list when nothing was chosen.
assert.equal(pc.layout("one"), "one");
assert.equal(pc.layout("anything"), "list");

// Suggesting opens the shelf's own Suggest a tool form. Nothing but the app's name goes in it.
assert.equal(pc.suggestUrl("DaVinci Resolve"), "https://github.com/AndersonPhotoVideo/Github-Tool-Index/issues/new?template=suggest-a-tool.yml&title=Add%3A+DaVinci+Resolve");

// Names from the computer are never taken as HTML.
const nasty = '<img src=x onerror=alert(1)>"&';
const bad = { found: [sure(nasty), { ...ask(nasty), why: nasty }], not_on_shelf: [nasty] };
const raw = { summary: () => nasty, icon: () => "" };
for (const html of [pc.listHtml(bad, none, raw), pc.oneHtml(bad, none, new Set(), raw)]) assert.doesNotMatch(html, /<img/);
console.log("pc-view ok");
