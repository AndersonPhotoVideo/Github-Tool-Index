// The MCP page: the router's switch, connecting an app to it, and the two
// prompts that set up an agent.

const router = { on: false, note: "", bad: false };
let mcpClient = "claude-code";

const MCP_CLIENTS = [
  ["claude-code", "Claude Code"],
  ["claude-desktop", "Claude Desktop"],
  ["codex", "Codex"],
  ["cursor", "Cursor"],
];

const SETUP_PROMPT = `Set up the Tool Shelf MCP connection for me.

1. Get ToolShelfRouter.exe from the latest release of AndersonPhotoVideo/Github-Tool-Index: https://github.com/AndersonPhotoVideo/Github-Tool-Index/releases/latest/download/ToolShelfRouter.exe . If I already have it on this PC, use that copy instead of downloading again.
2. Add it to your MCP config as a stdio server named "tool-shelf" with the command set to the full path of ToolShelfRouter.exe. In Claude Code, use "claude mcp add-json --scope user tool-shelf" with a stdio entry, so every project sees it. Other apps use this shape:
{"mcpServers":{"tool-shelf":{"command":"ToolShelfRouter.exe"}}}
3. Before you change anything, make a backup copy of the config file, then show me the exact change and wait for my yes before saving it.
4. Do not touch any other MCP server in the config.
5. After it is saved and reloaded, list the tool-shelf tools you can see (plan_stack, route_tool, search_tools, get_tool, list_categories, read_skill, and install_guide) so I know it works.
`;
const USE_PROMPT = `Use my Tool Shelf (the tool-shelf MCP server) as your toolbox.

- For any new build or job, call plan_stack first. It returns a stack from the tools on my shelf, the build order, and the gaps.
- To pick one tool for one need, call route_tool with a short description of the need. Use search_tools, get_tool, and list_categories for more detail.
- When the pick is a skill, call read_skill and follow that SKILL.md.
- When you need to install or run a pick, call install_guide. It returns the docs link and the install steps. It does not install anything.
- Only recommend tools that Tool Shelf returns. Never invent a tool, and if the shelf has a gap, say so.
- Never install anything unless I say yes first. Recommend, then wait for my go.
`;

// Shown only outside the app, where the router's real path is not known.
function sampleConfig(client) {
  if (client === "codex") {
    return "# Replace the command with the full path to ToolShelfRouter.exe\n# Streamable HTTP, if the router is already on: http://127.0.0.1:8792/mcp\n\n[mcp_servers.tool-shelf]\ncommand = 'C:\\Path\\To\\ToolShelfRouter.exe'\n";
  }
  const type = client === "claude-code" ? '\n      "type": "stdio",' : "";
  return `{\n  "mcpServers": {\n    "tool-shelf": {${type}\n      "command": "C:\\\\Path\\\\To\\\\ToolShelfRouter.exe"\n    }\n  }\n}\n`;
}

function renderMcp() {
  const list = plainView("MCP", "Connect your AI apps to Tool Shelf, so they can search it and plan with it.");
  const claude = mcpClient.startsWith("claude");
  const name = MCP_CLIENTS.find(([id]) => id === mcpClient)[1];
  const options = MCP_CLIENTS.map(([id, label]) => `<option value="${id}"${id === mcpClient ? " selected" : ""}>${label}</option>`).join("");
  const box = el(`<div class="kit pages">
    <section class="kitcard"><h2>1. Connect an app</h2>
      <p>${claude ? "One click does it. Your other servers are kept, and the old config is backed up." : `Copy the config, then paste it into ${name}'s MCP settings.`}</p>
      <div class="kbar"><select id="mcp-client" class="kin" aria-label="Which app to connect">${options}</select>
        <button type="button" class="kb solid" id="add-claude"${claude ? "" : " hidden"}>${icon("plug")}<span class="lbl">Add to ${name}</span></button>
        <button type="button" class="kb${claude ? " quiet" : ""}" id="copy-mcp">${icon("copy")}<span class="lbl">Copy MCP config</span></button></div>
      <p class="kresult" id="mcp-note"${router.note ? "" : " hidden"} data-status="${router.bad ? "error" : "ok"}">${kitView.esc(router.note)}</p>
    </section>
    <section class="kitcard"><h2>2. Tell your agent about it</h2>
      <p>Paste one of these into a chat with your agent.</p>
      <div class="kbar"><button type="button" class="kb" id="copy-setup">${icon("copy")}<span class="lbl">Copy setup prompt</span></button>
        <button type="button" class="kb" id="copy-use">${icon("copy")}<span class="lbl">Copy use-toolbox prompt</span></button></div>
    </section>
    <section class="kitcard"><h2>Router for other apps</h2>
      <p>Only needed by an app that connects by web address. It answers at <span class="mono">http://127.0.0.1:8792/mcp</span> and stops when Tool Shelf closes.</p>
      <div class="kbar"><button type="button" class="kb${router.on ? " solid" : ""}" id="router" aria-pressed="${router.on}">${icon("power")}<span class="lbl">Router: ${router.on ? "on" : "off"}</span></button></div>
    </section>
  </div>`);
  list.append(box);
  box.querySelector("#mcp-client").addEventListener("change", (event) => {
    mcpClient = event.target.value;
    router.note = "";
    render();
  });
  box.querySelector("#router").addEventListener("click", toggleRouter);
  box.querySelector("#add-claude").addEventListener("click", addToClaude);
  wireCopy("copy-setup", () => SETUP_PROMPT);
  wireCopy("copy-use", () => USE_PROMPT);
  wireCopy("copy-mcp", async () => (window.__TAURI_INTERNALS__ ? tauri("mcp_config", { client: mcpClient }) : sampleConfig(mcpClient)));
}

function mcpNote(text, bad) {
  router.note = text;
  router.bad = bad;
  if (state.view === "mcp") render();
}

async function toggleRouter() {
  if (!window.__TAURI_INTERNALS__) return mcpNote("The router works in the Tool Shelf app.", true);
  try {
    router.on = (await tauri(router.on ? "router_stop" : "router_start")) === "on";
    mcpNote("", false);
  } catch (err) {
    mcpNote(String(err), true);
  }
  document.getElementById("open-mcp").classList.toggle("live", router.on);
  return undefined;
}

async function addToClaude(event) {
  if (!window.__TAURI_INTERNALS__) return mcpNote("Connecting works in the Tool Shelf app.", true);
  event.currentTarget.disabled = true;
  try {
    return mcpNote(await tauri("add_to_claude", { target: mcpClient }), false);
  } catch (err) {
    return mcpNote(String(err), true);
  }
}

function wireCopy(id, make) {
  const button = document.getElementById(id);
  const label = button.querySelector(".lbl");
  const words = label.textContent;
  button.addEventListener("click", async () => {
    let ok = false;
    try { ok = await copyWithFallback(await make()); } catch (err) { mcpNote(String(err), true); }
    label.textContent = ok ? "Copied" : "Copy failed";
    button.dataset.copied = ok ? "yes" : "no";
    setTimeout(() => { label.textContent = words; delete button.dataset.copied; }, 1500);
  });
}
