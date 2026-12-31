import assert from "node:assert/strict";
import fs from "node:fs";

const read = (p) => fs.readFileSync(new URL(p, import.meta.url), "utf8");
const page = read("../apps/toolshelf/ui/index.html");
const bar = page.slice(page.indexOf('class="title"'), page.indexOf('class="winctl"'));

// Four named buttons and the light/dark switch. Everything about MCP and
// agents is on its own page.
const ids = [...bar.matchAll(/<button[^>]*id="([\w-]+)"/g)].map((m) => m[1]);
assert.deepEqual(ids, ["open-add-tool", "open-start-stack", "open-mcp", "open-agents", "mode"]);
assert.doesNotMatch(bar, /<select/);

// Each has a symbol, and a name that stays when the words are hidden.
for (const button of bar.match(/<button[^>]*>[\s\S]*?<\/button>/g)) {
  // The light/dark switch draws its own: a sun or a moon (applyMode).
  if (!button.includes('id="mode"')) assert.match(button, /data-icon="\w+"/, button);
  assert.match(button, /aria-label="[^"]+"/, button);
}
const icons = read("../apps/toolshelf/ui/app-page.js");
for (const [, name] of page.matchAll(/data-icon="(\w+)"/g)) assert.match(icons, new RegExp(`\\n    ${name}: '`), name);

// Every script on the page is there, and every script file is used.
const used = [...page.matchAll(/<script src="([\w-]+\.js)"/g)].map((m) => m[1]).concat("stack.js");
const files = fs.readdirSync(new URL("../apps/toolshelf/ui/", import.meta.url)).filter((name) => name.endsWith(".js"));
assert.deepEqual([...used].sort(), files.sort());
console.log("topbar ok");
