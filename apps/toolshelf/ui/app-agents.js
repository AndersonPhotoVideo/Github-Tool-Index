// "Link agent" modal (the person's own agents, launchers, AI gateways and MCP
// config files) and "Start stack" modal (picks a project folder, asks for the
// goal, opens the pop-out Stack Builder side window).

(function () {
  const esc = (s) => String(s || "").replace(/[&<>"']/g, (c) => (
    { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]
  ));

  function todayIso() {
    const d = new Date();
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  }

  const agState = { profiles: [], selectedId: "", status: "", statusKind: "" };
  const stState = { project: "", goal: "", launchAgent: false, status: "", statusKind: "", recent: [] };

  function closeAgentPanel() {
    const box = document.getElementById("agent-panel");
    if (!box || box.hidden) return false;
    box.hidden = true;
    box.replaceChildren();
    return true;
  }

  function closeStackLaunchPanel() {
    const box = document.getElementById("stack-launch-panel");
    if (!box || box.hidden) return false;
    box.hidden = true;
    box.replaceChildren();
    return true;
  }

  function activeProfile() {
    return agState.profiles.find((p) => p.id === agState.selectedId)
      || agState.profiles.find((p) => p.is_default)
      || agState.profiles[0]
      || null;
  }

  function paintAgentPanel() {
    const box = document.getElementById("agent-panel");
    if (!box) return;
    const sel = activeProfile();
    const rem = (sel && sel.reminders) || { instructions: true, cursor_rule: true, claude_hook: true, hermes_brief: true };
    const statusCls = agState.statusKind === "err" ? "kp-status err" : agState.statusKind === "ok" ? "kp-status ok" : "kp-status";
    const rows = agState.profiles.map((p) => {
      const on = sel && p.id === sel.id;
      const badge = p.kind === "hermes-qwen" ? `<span class="tag yours">Hermes</span>` : `<span class="tag">${esc(p.kind)}</span>`;
      return `<label class="ag-row${on ? " on" : ""}" data-ag-select="${esc(p.id)}">
        <input type="radio" name="ag-pick"${on ? " checked" : ""} />
        <div class="ag-body">
          <div class="ag-title">${esc(p.label)} ${badge}</div>
          <div class="ag-path" title="${esc(p.launcher_path)}">${esc(p.launcher_path || "(default CLI)")}</div>
        </div>
      </label>`;
    }).join("");

    box.innerHTML = `<div class="kp-card wide" role="dialog" aria-label="Link local agent">
      <button type="button" class="kp-x" data-ag="close" aria-label="Close">✕</button>
      <h2>Your AI agents</h2>
      <p class="knote" style="margin-left:0">Pick your default agent, or add your own. These settings stay on this computer.</p>
      <div>${rows || `<p class="knote">No agents yet. Add the one you use.</p>`}</div>
      <div class="kp-actions" style="margin-top:6px">
        <button type="button" class="kb quiet" data-ag="add">+ Add agent</button>
        <button type="button" class="kb quiet" data-ag="custom">+ From launcher file…</button>
        <button type="button" class="kb quiet" data-ag="rescan">Find installed agents</button>
      </div>
      ${agentView.formHtml(sel)}
      <label class="kp-l">Default anti-forget reminders when building a project stack</label>
      <div class="ag-checks">
        <label><input type="checkbox" id="rem-inst"${rem.instructions ? " checked" : ""} /> AGENTS.md &amp; CLAUDE.md</label>
        <label><input type="checkbox" id="rem-cursor"${rem.cursor_rule ? " checked" : ""} /> Cursor rule (alwaysApply)</label>
        <label><input type="checkbox" id="rem-hook"${rem.claude_hook ? " checked" : ""} /> Per-turn Claude hook</label>
        <label><input type="checkbox" id="rem-hermes"${rem.hermes_brief ? " checked" : ""} /> Hermes startup brief</label>
      </div>
      ${agState.status ? `<div class="${statusCls}">${esc(agState.status)}</div>` : ""}
      <div class="kp-actions">
        <button type="button" class="kb quiet" data-ag="close">Close</button>
        <button type="button" class="kb" style="margin-left:auto" data-ag="save">Save</button>
        <button type="button" class="kb" style="background:var(--amb);color:var(--on-amb)" data-ag="save-link">Save &amp; link Tool Shelf</button>
      </div>
    </div>`;

    // Copy what is typed into the selected agent, so no click loses it.
    const applyEdits = () => {
      if (!sel || !box.querySelector("#ag-label")) return;
      const text = (id) => box.querySelector(id).value.trim();
      const checked = (id) => box.querySelector(id).checked;
      const edited = {
        label: text("#ag-label"),
        launcher_path: text("#ag-launcher"),
        args: agentView.parseArgs(box.querySelector("#ag-args").value),
        ai_endpoint: text("#ag-endpoint"),
        ai_model: text("#ag-model"),
        api_key_env: text("#ag-key"),
        mcp_config_path: text("#ag-mcp"),
        reminders: {
          instructions: checked("#rem-inst"),
          cursor_rule: checked("#rem-cursor"),
          claude_hook: checked("#rem-hook"),
          hermes_brief: checked("#rem-hermes"),
        },
      };
      agState.profiles = agState.profiles.map((p) => (p.id === sel.id ? { ...p, ...edited } : p));
    };
    const invoke = (cmd, args) => window.__TAURI_INTERNALS__.invoke(cmd, args || {});
    const addAgent = (profile) => {
      agState.profiles.push(profile);
      agState.selectedId = profile.id;
    };

    box.onclick = async (event) => {
      if (event.target === box) return closeAgentPanel();
      const row = event.target.closest("[data-ag-select]");
      if (row) {
        applyEdits();
        agState.selectedId = row.dataset.agSelect;
        agState.status = "";
        return paintAgentPanel();
      }
      const btn = event.target.closest("[data-ag]");
      if (!btn) return;
      const act = btn.dataset.ag;
      if (act === "close") return closeAgentPanel();
      if (!window.__TAURI_INTERNALS__) {
        agState.status = "Open the desktop app to link agents.";
        agState.statusKind = "err";
        return paintAgentPanel();
      }
      applyEdits();
      agState.status = "";
      agState.statusKind = "ok";
      try {
        if (act === "add") {
          addAgent(agentView.blankAgent(agState.profiles));
        } else if (act === "custom") {
          const path = await invoke("pick_launcher_file");
          if (!path) return;
          addAgent(await invoke("agent_from_launcher", { path, profiles: agState.profiles }));
          agState.status = "Added. Fill in anything else it needs, then save.";
        } else if (act === "rescan") {
          const before = agState.profiles.length;
          agState.profiles = await invoke("agent_profiles_detect", { profiles: agState.profiles });
          agState.status = `Found ${agState.profiles.length - before} new agent(s). Yours are unchanged.`;
        } else if (act === "browse-launcher" || act === "browse-mcp") {
          const path = await invoke(act === "browse-mcp" ? "pick_mcp_config" : "pick_launcher_file");
          if (!path) return;
          const field = act === "browse-mcp" ? "mcp_config_path" : "launcher_path";
          agState.profiles = agState.profiles.map((p) => (p.id === sel.id ? { ...p, [field]: path } : p));
        } else if (act === "remove") {
          agState.profiles = agState.profiles.filter((p) => p.id !== sel.id);
          agState.selectedId = "";
          agState.status = `Removed ${sel.label || "agent"} from the list. Click Save to keep that.`;
        } else if (act === "save" || act === "save-link") {
          const chosen = activeProfile();
          agState.profiles = agState.profiles.map((p) => ({ ...p, is_default: !!chosen && p.id === chosen.id }));
          await invoke("agent_profiles_save", { profiles: agState.profiles });
          agState.status = "Saved.";
          if (act === "save-link" && chosen) {
            agState.status = `Saved. ${await invoke("link_agent_mcp", { profileId: chosen.id })}`;
          }
        }
      } catch (err) {
        agState.status = String(err);
        agState.statusKind = "err";
      }
      paintAgentPanel();
    };
  }

  async function openLinkAgent() {
    agState.status = "";
    agState.statusKind = "";
    if (window.__TAURI_INTERNALS__) {
      try {
        agState.profiles = await window.__TAURI_INTERNALS__.invoke("agent_profiles_get");
        const def = agState.profiles.find((p) => p.is_default) || agState.profiles[0];
        if (def) agState.selectedId = def.id;
      } catch (err) {
        agState.status = String(err);
        agState.statusKind = "err";
      }
    }
    const box = document.getElementById("agent-panel");
    if (!box) return;
    box.hidden = false;
    paintAgentPanel();
  }

  // ---- Start Stack Builder launcher modal ----------------------------------

  function paintStackLaunch() {
    const box = document.getElementById("stack-launch-panel");
    if (!box) return;
    const statusCls = stState.statusKind === "err" ? "kp-status err" : stState.statusKind === "ok" ? "kp-status ok" : "kp-status";
    const opts = [
      stState.project ? "" : `<option value="">Pick a project folder…</option>`,
      ...Array.from(new Set([stState.project, ...stState.recent].filter(Boolean))).map((p) => {
        const name = p.split(/[\\/]/).pop() || p;
        return `<option value="${esc(p)}"${p === stState.project ? " selected" : ""}>${esc(name)} — ${esc(p)}</option>`;
      }),
    ].join("");

    box.innerHTML = `<div class="kp-card" role="dialog" aria-label="Start Stack Builder">
      <button type="button" class="kp-x" data-sl="close" aria-label="Close">✕</button>
      <h2>Start a project tool stack</h2>
      <p class="knote" style="margin-left:0">Opens the pop-out <b>Stack Builder</b> side window seeded from Tool Shelf RAG, <code>brainstorming</code>, and <code>find-skills</code>.</p>
      <label class="kp-l" for="sl-project">Project folder</label>
      <div class="kp-row">
        <select id="sl-project" class="kin">${opts}</select>
        <button type="button" class="kb quiet" data-sl="browse">Browse…</button>
      </div>
      <label class="kp-l" for="sl-goal">What are you building?</label>
      <input id="sl-goal" class="kin" value="${esc(stState.goal)}" placeholder="e.g. 3D explainer video, video editor, web app, character rig..." />
      <div class="ag-checks" style="margin-top:10px">
        <label><input type="checkbox" id="sl-launch"${stState.launchAgent ? " checked" : ""} /> Also start my default local agent right away</label>
      </div>
      ${stState.status ? `<div class="${statusCls}">${esc(stState.status)}</div>` : ""}
      <div class="kp-actions">
        <button type="button" class="kb quiet" data-sl="close">Cancel</button>
        <button type="button" class="kb" style="margin-left:auto;background:var(--amb);color:var(--on-amb)" data-sl="open">Open Stack Window</button>
      </div>
    </div>`;

    box.onclick = async (event) => {
      if (event.target === box) return closeStackLaunchPanel();
      const btn = event.target.closest("[data-sl]");
      if (!btn) return;
      const act = btn.dataset.sl;
      if (act === "close") return closeStackLaunchPanel();
      stState.project = (box.querySelector("#sl-project") || {}).value || stState.project;
      stState.goal = ((box.querySelector("#sl-goal") || {}).value || "").trim();
      stState.launchAgent = !!(box.querySelector("#sl-launch") || {}).checked;
      if (!window.__TAURI_INTERNALS__) {
        stState.status = "Open the desktop app to pop out the Stack Builder window.";
        stState.statusKind = "err";
        return paintStackLaunch();
      }
      if (act === "browse") {
        const picked = await window.__TAURI_INTERNALS__.invoke("pick_project");
        if (picked) {
          stState.project = picked;
          if (!stState.recent.includes(picked)) stState.recent.unshift(picked);
          stState.status = "";
        }
        return paintStackLaunch();
      }
      if (act === "open") {
        if (!stState.project) {
          stState.status = "Pick a project folder first.";
          stState.statusKind = "err";
          return paintStackLaunch();
        }
        if (!stState.goal) {
          stState.status = "Type what you are building so Tool Shelf can seed the stack.";
          stState.statusKind = "err";
          return paintStackLaunch();
        }
        const theme = document.body.classList.contains("light") ? "light" : "dark";
        try {
          await window.__TAURI_INTERNALS__.invoke("stack_open_window", {
            project: stState.project,
            goal: stState.goal,
            today: todayIso(),
            theme,
          });
          if (stState.launchAgent) {
            await window.__TAURI_INTERNALS__.invoke("launch_agent_with_stack", {
              profileId: null,
              project: stState.project,
            });
          }
          closeStackLaunchPanel();
        } catch (err) {
          stState.status = String(err);
          stState.statusKind = "err";
          paintStackLaunch();
        }
      }
    };
    const selEl = box.querySelector("#sl-project");
    if (selEl) selEl.addEventListener("change", (e) => { stState.project = e.target.value; });
  }

  async function openStartStack() {
    stState.status = "";
    stState.statusKind = "";
    if (window.__TAURI_INTERNALS__) {
      try {
        const recent = await window.__TAURI_INTERNALS__.invoke("recent_projects");
        stState.recent = Array.isArray(recent) ? recent : [];
        if (!stState.project && stState.recent.length) stState.project = stState.recent[0];
      } catch (err) {
        stState.recent = [];
      }
    }
    const box = document.getElementById("stack-launch-panel");
    if (!box) return;
    box.hidden = false;
    paintStackLaunch();
    const goalEl = box.querySelector("#sl-goal");
    if (goalEl) goalEl.focus();
  }

  window.closeAgentPanel = closeAgentPanel;
  window.closeStackLaunchPanel = closeStackLaunchPanel;
  document.addEventListener("DOMContentLoaded", () => {
    const agBtn = document.getElementById("open-link-agent");
    if (agBtn) agBtn.addEventListener("click", openLinkAgent);
    const stBtn = document.getElementById("open-start-stack");
    if (stBtn) stBtn.addEventListener("click", openStartStack);
  });
})();
