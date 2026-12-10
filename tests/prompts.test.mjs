import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const app = readFileSync(new URL("../apps/toolshelf/ui/app.js", import.meta.url), "utf8");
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
console.log("prompts ok");
