// What the Link agent form shows for one agent. No state and no app calls, so
// it can be tested on its own.
(function (root) {
  const esc = (s) => String(s || "").replace(/[&<>"']/g, (c) => (
    { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]
  ));

  // One argument per line, so a path with spaces stays one argument.
  function parseArgs(text) {
    return String(text || "").split(/\r?\n/).map((line) => line.trim()).filter(Boolean);
  }

  function blankAgent(profiles) {
    let n = 1;
    while (profiles.some((p) => p.id === `custom-${n}`)) n += 1;
    return {
      id: `custom-${n}`, label: "My agent", kind: "custom", launcher_path: "", args: [], is_default: false,
      ai_endpoint: "", ai_model: "", api_key_env: "", mcp_config_path: "",
      reminders: { instructions: true, cursor_rule: true, claude_hook: true, hermes_brief: true },
    };
  }

  function field(id, label, value, hint, browse) {
    const input = `<input id="${id}" class="kin" value="${esc(value)}" placeholder="${esc(hint)}" spellcheck="false" />`;
    return `<label class="kp-l" for="${id}">${label}</label>
      ${browse ? `<div class="kp-row">${input}<button type="button" class="kb quiet" data-ag="${browse}">Browse…</button></div>` : input}`;
  }

  function formHtml(agent) {
    if (!agent) return "";
    return `<div class="ag-form">
      ${field("ag-label", "Name", agent.label, "My agent")}
      ${field("ag-launcher", "Program or launcher file", agent.launcher_path, "A command such as claude, or a .exe, .cmd or .ps1 file", "browse-launcher")}
      ${field("ag-endpoint", "AI gateway URL (used by Auto-fill)", agent.ai_endpoint, "An OpenAI-compatible address ending in /v1")}
      <details class="ag-more"${(agent.args || []).length || agent.ai_model || agent.api_key_env || agent.mcp_config_path ? " open" : ""}>
        <summary>More settings</summary>
        ${field("ag-model", "Model", agent.ai_model, "Leave empty to use the first one the gateway lists")}
        ${field("ag-key", "Environment variable that holds the API key", agent.api_key_env, "Its name, such as MY_GATEWAY_KEY. Never the key itself")}
        ${field("ag-mcp", "MCP config file", agent.mcp_config_path, "Your agent's .json or .yaml file", "browse-mcp")}
        <label class="kp-l" for="ag-args">Start arguments, one per line. {project} becomes the project folder</label>
        <textarea id="ag-args" class="kin" rows="2" spellcheck="false">${esc((agent.args || []).join("\n"))}</textarea>
      </details>
      <button type="button" class="kb quiet" data-ag="remove">Remove this agent</button>
    </div>`;
  }

  root.agentView = { parseArgs, blankAgent, formHtml };
}(typeof window === "undefined" ? globalThis : window));
