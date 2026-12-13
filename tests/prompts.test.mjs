import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

// The app's script is split across ui/*.js files that share one page.
const uiDir = new URL("../apps/toolshelf/ui/", import.meta.url);
const app = readdirSync(uiDir)
  .filter((name) => name.endsWith(".js"))
  .sort()
  .map((name) => readFileSync(new URL(name, uiDir), "utf8"))
  .join("\n");
const page = readFileSync(new URL("../apps/toolshelf/ui/index.html", import.meta.url), "utf8");
assert.match(app, /search_tools/);
assert.match(app, /list_categories/);
assert.match(app, /read_skill/);
assert.match(app, /install_guide/);
assert.doesNotMatch(app, /search, get_tool, and the category list/);
assert.match(page, /id="mcp-client"/);
assert.match(page, /value="codex"/);
assert.match(page, /value="claude-desktop"/);
assert.match(page, /value="claude-code"/);
assert.match(page, /value="cursor"/);
assert.match(app, /mcp-client/);
assert.match(app, /\[mcp_servers\.tool-shelf\]/);
assert.match(app, /COST_FILTERS/);
assert.match(app, /Freemium/);
assert.match(app, /function costTag/);
console.log("prompts ok");
