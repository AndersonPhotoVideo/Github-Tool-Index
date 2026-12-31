import assert from "node:assert/strict";
import fs from "node:fs";
import vm from "node:vm";

const read = (p) => fs.readFileSync(new URL(p, import.meta.url), "utf8");
const sandbox = {};
vm.createContext(sandbox);
vm.runInContext(read("../apps/toolshelf/ui/agent-view.js"), sandbox);
const view = sandbox.agentView;

// Arguments are one per line, so a path with spaces stays one argument.
assert.deepEqual([...view.parseArgs(" --dir={project} \r\n\n--name=My Agent\n")], ["--dir={project}", "--name=My Agent"]);

// Every setting a person can own has a field, filled with their value, escaped.
const mine = {
  id: "a", label: "Night <Owl>", kind: "custom", launcher_path: "E:\\ai\\owl.cmd", args: ["--x", "--y"],
  ai_endpoint: "https://gw.example.com/v1", ai_model: "m1", api_key_env: "OWL_KEY", mcp_config_path: "E:\\ai\\mcp.json",
};
const form = view.formHtml(mine);
for (const id of ["ag-label", "ag-launcher", "ag-args", "ag-endpoint", "ag-model", "ag-key", "ag-mcp"]) {
  assert.ok(form.includes(`id="${id}"`), id);
}
for (const value of ["Night &lt;Owl&gt;", "E:\\ai\\owl.cmd", "--x\n--y", "https://gw.example.com/v1", "m1", "OWL_KEY", "E:\\ai\\mcp.json"]) {
  assert.ok(form.includes(value), value);
}
assert.ok(!form.includes("<Owl>"));
assert.equal(view.formHtml(null), "");

// A new agent starts with nothing filled in, and its id is not taken.
const blank = view.blankAgent([{ id: "custom-1" }]);
assert.equal(blank.id, "custom-2");
assert.equal(blank.ai_endpoint, "");
assert.equal(blank.launcher_path, "");

// Nothing on the shipped screens names one person's setup.
for (const file of ["agent-view.js", "app-agents.js", "app-add.js", "stack.js", "stack.html", "index.html", "app-mcp.js", "app-picks.js"]) {
  assert.doesNotMatch(read(`../apps/toolshelf/ui/${file}`), /Qwen4|Heretic|Basalt|127\.0\.0\.1:8080|Tyler/i, file);
}
console.log("agent view ok");
