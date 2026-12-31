async function loadTools() {
  if (window.__TAURI_INTERNALS__) {
    try {
      const loaded = await window.__TAURI_INTERNALS__.invoke("load_tools");
      if (Array.isArray(loaded) && loaded.length) return loaded;
    } catch (err) {
      console.error(err);
    }
  }
  if (Array.isArray(window.SHELF_ENTRIES) && window.SHELF_ENTRIES.length) return window.SHELF_ENTRIES;
  throw new Error("no tools");
}

// Names the router's usable() check rejects. The Best pick card skips them.
async function loadUnusable() {
  if (!window.__TAURI_INTERNALS__) return;
  try {
    const names = await window.__TAURI_INTERNALS__.invoke("unusable_tools");
    state.unusable = new Set(Array.isArray(names) ? names : []);
  } catch (err) {
    console.error(err);
  }
}

// Copies text to the clipboard. The window's own clipboard fails whenever the
// window is not focused, so Rust copies it when that happens. If both fail the
// caller shows the text for copying by hand (copyWithFallback).
async function webCopy(text) {
  try { await navigator.clipboard.writeText(text); return true; } catch (err) { /* fall back below */ }
  try {
    const box = document.createElement("textarea");
    box.value = text;
    box.style.position = "fixed";
    box.style.opacity = "0";
    document.body.appendChild(box);
    box.select();
    const ok = document.execCommand("copy");
    box.remove();
    return ok;
  } catch (err) { return false; }
}

async function rustCopy(text) {
  if (!window.__TAURI_INTERNALS__) return false;
  try {
    await window.__TAURI_INTERNALS__.invoke("clipboard_write", { text });
    return true;
  } catch (err) {
    console.error(err);
    return false;
  }
}

async function copyText(text) {
  return (await webCopy(text)) || (await rustCopy(text));
}

function closeCopyBox() {
  const box = document.getElementById("copy-box");
  if (!box || box.hidden) return false;
  box.hidden = true;
  box.replaceChildren();
  return true;
}

// Shows the text in a box to select and copy by hand.
function showCopyBox(text) {
  const box = document.getElementById("copy-box");
  box.innerHTML = kitView.copyBoxHtml(text);
  box.hidden = false;
  const area = box.querySelector("textarea");
  area.focus();
  area.select();
  box.querySelector("[data-copybox='close']").addEventListener("click", closeCopyBox);
  box.onclick = (event) => { if (event.target === box) closeCopyBox(); };
}

async function copyWithFallback(text) {
  const ok = await copyText(text);
  if (!ok) showCopyBox(text);
  return ok;
}

async function boot() {
  let saved = "dark";
  try { saved = localStorage.getItem("toolshelf-mode") || "dark"; } catch (err) { saved = "dark"; }
  applyMode(saved === "light" ? "light" : "dark");
  try {
    state.tools = await loadTools();
  } catch (err) {
    console.error(err);
    state.tools = [];
  }
  await loadUnusable();
  readUrl();
  render();
  let session = null;
  try { session = window.sessionStorage; } catch (err) { session = null; }
  if (motion.examplesDue(session)) playExamples(2500);
  if (window.__TAURI_INTERNALS__) {
    try {
      const fresh = await window.__TAURI_INTERNALS__.invoke("refresh_tools");
      if (Array.isArray(fresh) && fresh.length) {
        const before = state.tools.map((tool) => tool.name).join("\n");
        const after = fresh.map((tool) => tool.name).join("\n");
        if (before !== after) {
          state.tools = fresh;
          await loadUnusable();
          render();
        }
      }
    } catch (err) {
      console.error(err);
    }
  }
  const fallbackMcp = (client) => {
    const command = "C:\\\\Path\\\\To\\\\ToolShelfRouter.exe";
    if (client === "codex") {
      return "# Replace the command with the full path to ToolShelfRouter.exe\n# Streamable HTTP, if the router is already on: http://127.0.0.1:8792/mcp\n\n[mcp_servers.tool-shelf]\ncommand = 'C:\\Path\\To\\ToolShelfRouter.exe'\n";
    }
    const type = client === "claude-code" ? '\n      "type": "stdio",' : "";
    return `{\n  "mcpServers": {\n    "tool-shelf": {${type}\n      "command": "${command}"\n    }\n  }\n}\n`;
  };
  const routerButton = document.getElementById("router");
  routerButton.addEventListener("click", async () => {
    const on = routerButton.getAttribute("aria-pressed") === "true";
    if (window.__TAURI_INTERNALS__) {
      const next = await window.__TAURI_INTERNALS__.invoke(on ? "router_stop" : "router_start");
      const live = next === "on";
      routerButton.setAttribute("aria-pressed", live ? "true" : "false");
      routerButton.classList.toggle("is-on", live);
      routerButton.textContent = live ? "Router: on" : "Router: off";
      return;
    }
    const live = !on;
    routerButton.setAttribute("aria-pressed", live ? "true" : "false");
    routerButton.classList.toggle("is-on", live);
    routerButton.textContent = live ? "Router: on" : "Router: off";
  });
  const setupPrompt = `Set up the Tool Shelf MCP connection for me.

1. Get ToolShelfRouter.exe from the latest release of AndersonPhotoVideo/Github-Tool-Index: https://github.com/AndersonPhotoVideo/Github-Tool-Index/releases/latest/download/ToolShelfRouter.exe . If I already have it on this PC, use that copy instead of downloading again.
2. Add it to your MCP config as a stdio server named "tool-shelf" with the command set to the full path of ToolShelfRouter.exe. In Claude Code, use "claude mcp add-json --scope user tool-shelf" with a stdio entry, so every project sees it. Other apps use this shape:
{"mcpServers":{"tool-shelf":{"command":"ToolShelfRouter.exe"}}}
3. Before you change anything, make a backup copy of the config file, then show me the exact change and wait for my yes before saving it.
4. Do not touch any other MCP server in the config.
5. After it is saved and reloaded, list the tool-shelf tools you can see (plan_stack, route_tool, search_tools, get_tool, list_categories, read_skill, and install_guide) so I know it works.
`;
  const usePrompt = `Use my Tool Shelf (the tool-shelf MCP server) as your toolbox.

- For any new build or job, call plan_stack first. It returns a stack from the tools on my shelf, the build order, and the gaps.
- To pick one tool for one need, call route_tool with a short description of the need. Use search_tools, get_tool, and list_categories for more detail.
- When the pick is a skill, call read_skill and follow that SKILL.md.
- When you need to install or run a pick, call install_guide. It returns the docs link and the install steps. It does not install anything.
- Only recommend tools that Tool Shelf returns. Never invent a tool, and if the shelf has a gap, say so.
- Never install anything unless I say yes first. Recommend, then wait for my go.
`;
  const wireCopy = (id, text) => {
    const button = document.getElementById(id);
    const label = button.textContent;
    button.addEventListener("click", async () => {
      const ok = await copyWithFallback(text);
      button.textContent = ok ? "Copied" : "Copy failed";
      button.dataset.copied = ok ? "yes" : "no";
      setTimeout(() => { button.textContent = label; }, 1500);
    });
  };
  wireCopy("copy-setup", setupPrompt);
  wireCopy("copy-use", usePrompt);
  const clientPick = document.getElementById("mcp-client");
  const addClaude = document.getElementById("add-claude");
  const syncAddClaude = () => {
    const client = clientPick ? clientPick.value : "claude-code";
    addClaude.hidden = !(client === "claude-code" || client === "claude-desktop") || !window.__TAURI_INTERNALS__;
    addClaude.textContent = client === "claude-desktop" ? "Add to Claude Desktop" : "Add to Claude Code";
  };
  if (clientPick) clientPick.addEventListener("change", syncAddClaude);
  syncAddClaude();
  addClaude.addEventListener("click", async () => {
    const target = clientPick ? clientPick.value : "claude-code";
    const label = addClaude.textContent;
    const note = document.getElementById("showing");
    addClaude.disabled = true;
    addClaude.textContent = "Adding…";
    try {
      const message = await window.__TAURI_INTERNALS__.invoke("add_to_claude", { target });
      addClaude.textContent = "Added";
      addClaude.dataset.copied = "yes";
      if (note) note.textContent = message;
    } catch (err) {
      addClaude.textContent = "Did not work";
      addClaude.dataset.copied = "no";
      if (note) note.textContent = String(err);
    }
    addClaude.disabled = false;
    setTimeout(() => { addClaude.textContent = label; }, 2500);
  });
  document.getElementById("copy-mcp").addEventListener("click", async () => {
    const button = document.getElementById("copy-mcp");
    const client = (document.getElementById("mcp-client") || {}).value || "claude-code";
    let text = fallbackMcp(client);
    if (window.__TAURI_INTERNALS__) {
      try {
        const live = await window.__TAURI_INTERNALS__.invoke("mcp_config", { client });
        if (live) text = live;
      } catch (err) { console.error(err); }
    }
    const ok = await copyWithFallback(text);
    button.textContent = ok ? "Copied" : "Copy failed";
    button.dataset.copied = ok ? "yes" : "no";
    setTimeout(() => { button.textContent = "Copy MCP config"; }, 1500);
  });
  document.getElementById("mode").addEventListener("click", () => {
    applyMode(document.body.classList.contains("dark") ? "light" : "dark");
  });
  let searchTimer = null;
  let searchGen = 0;
  document.getElementById("scope").addEventListener("click", (event) => {
    const button = event.target.closest("[data-scope]");
    if (!button) return;
    state.trend.scope = button.dataset.scope;
    render();
  });
  document.getElementById("list").addEventListener("click", (event) => {
    const button = event.target.closest(".trow [data-act]");
    if (!button) return;
    event.stopPropagation();
    button.disabled = true;
    trendAct(button.dataset.act, button.closest(".trow").dataset.repo);
  });
  const searchBox = document.querySelector(".search");
  document.getElementById("q").addEventListener("focus", () => {
    // E5: the ring fades in on a click; on Ctrl K or Tab it shows at once.
    searchBox.classList.toggle("kbd", !pointerStarted());
    stopExamples();
  });
  document.getElementById("q").addEventListener("blur", () => setTimeout(() => searchBox.classList.remove("kbd"), 0));
  document.getElementById("q").addEventListener("input", (event) => {
    stopExamples();
    if (state.view !== "shelf") state.view = "shelf";
    state.q = event.target.value;
    writeUrl();
    clearTimeout(searchTimer);
    const q = state.q;
    searchTimer = setTimeout(async () => {
      const gen = ++searchGen;
      if (!q.trim()) {
        state.meaning = null;
        render();
        return;
      }
      if (window.__TAURI_INTERNALS__) {
        try {
          const names = await window.__TAURI_INTERNALS__.invoke("search_tools", { q });
          if (gen !== searchGen) return;
          state.meaning = Array.isArray(names) ? names : null;
        } catch (err) {
          if (gen !== searchGen) return;
          state.meaning = null;
        }
      } else {
        state.meaning = null;
      }
      if (gen === searchGen) render();
    }, 120);
  });
  document.getElementById("fold-all").addEventListener("click", () => setAll(true));
  document.getElementById("open-all").addEventListener("click", () => setAll(false));
  document.getElementById("min").addEventListener("click", () => invoke("window_minimize"));
  document.getElementById("max").addEventListener("click", () => invoke("window_maximize"));
  document.getElementById("close").addEventListener("click", () => invoke("window_close"));
  window.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      if (
        (typeof closeAddToolPanel === "function" && closeAddToolPanel())
        || (typeof closeAgentPanel === "function" && closeAgentPanel())
        || (typeof closeStackLaunchPanel === "function" && closeStackLaunchPanel())
        || closeCopyBox()
        || closeKitPanel()
      ) return;
      if (!document.getElementById("detail").hidden) {
        closeDetail();
        return;
      }
      closePopover();
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k") {
      event.preventDefault();
      document.getElementById("q").focus();
    }
  });
  document.getElementById("detail").addEventListener("click", (event) => {
    if (event.target.closest(".detail-back")) {
      event.preventDefault();
      closeDetail();
      return;
    }
    const pair = event.target.closest(".pair");
    if (!pair) return;
    const next = state.tools.find((item) => item.name === pair.dataset.tool);
    if (next) openDetail(next);
  });
  const mouseBack = (event) => {
    if (event.button !== 3) return;
    if (document.getElementById("detail").hidden) return;
    event.preventDefault();
    closeDetail();
  };
  window.addEventListener("mouseup", mouseBack, true);
  window.addEventListener("auxclick", mouseBack, true);
  window.addEventListener("pointerup", mouseBack, true);
  window.addEventListener("popstate", () => {
    if (suppressPop > 0) {
      suppressPop -= 1;
      return;
    }
    const view = document.getElementById("detail");
    if (!view || view.hidden) return;
    detailHistory = false;
    view.hidden = true;
    restoreList();
  });
  document.getElementById("list").addEventListener("scroll", () => {
    closePopover();
    syncActiveFromScroll();
    updateBlur();
  }, { capture: true });
  window.addEventListener("resize", updateBlur);
  document.addEventListener("click", (event) => {
    const pop = document.getElementById("popover");
    if (pop.hidden) return;
    if (event.target.closest("#popover") || event.target.closest(".row")) return;
    closePopover();
  });
  window.addEventListener("hashchange", () => {
    const current = new URLSearchParams((location.hash || "").replace(/^#/, "")).toString();
    if (current === ownHash) {
      ownHash = "";
      render();
      return;
    }
    ownHash = "";
    readUrl();
    render();
  });
}

function invoke(cmd, args) {
  if (!window.__TAURI_INTERNALS__) return;
  window.__TAURI_INTERNALS__.invoke(cmd, args || {});
}

boot().catch((err) => {
  console.error(err);
  document.getElementById("sub").textContent = "The tool list did not load.";
});
