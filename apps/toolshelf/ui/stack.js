// Pop-out Stack Builder side window. Reads & watches .toolshelf/stack.json in
// real time, lets you tweak routes/tools/stages manually, exports anti-forget
// project files, and launches your linked local agent straight into the folder.

(function () {
  const esc = (s) => String(s || "").replace(/[&<>"']/g, (c) => (
    { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]
  ));

  const state = {
    project: "",
    stack: null,
    tools: [],
    msg: "",
    msgKind: "",
  };

  function todayIso() {
    const d = new Date();
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  }

  function tauri(cmd, args) {
    return window.__TAURI_INTERNALS__.invoke(cmd, args || {});
  }

  function applyTheme(mode) {
    const light = mode === "light";
    document.body.classList.toggle("light", light);
    document.body.classList.toggle("dark", !light);
    document.getElementById("st-mode").textContent = light ? "Dark" : "Light";
  }

  function pulseSync(label) {
    const dot = document.getElementById("st-dot");
    const txt = document.getElementById("st-sync");
    if (txt) txt.textContent = label || "Synced";
    if (dot) {
      dot.classList.add("pulse");
      setTimeout(() => dot.classList.remove("pulse"), 700);
    }
  }

  function showMsg(text, kind) {
    state.msg = text;
    state.msgKind = kind || "";
    const el = document.getElementById("st-msg");
    if (!el) return;
    el.textContent = text;
    el.className = kind === "err" ? "kp-status err" : kind === "ok" ? "kp-status ok" : "kp-status";
  }

  async function saveStack() {
    if (!state.project || !state.stack) return;
    state.stack.updated_at = todayIso();
    try {
      await tauri("stack_write", { project: state.project, stack: state.stack });
      pulseSync("Saved");
    } catch (err) {
      showMsg(String(err), "err");
    }
  }

  function paint() {
    const s = state.stack;
    const projName = state.project ? state.project.split(/[\\/]/).pop() : "No project";
    document.getElementById("st-proj").textContent = projName || "Project";
    if (!s) {
      document.getElementById("st-goal").textContent = "Waiting for .toolshelf/stack.json…";
      document.getElementById("st-routes").innerHTML = "";
      document.getElementById("st-stages").innerHTML = "";
      document.getElementById("st-skills").innerHTML = "";
      return;
    }

    document.getElementById("st-goal").textContent = s.goal || "Untitled stack";
    document.getElementById("st-status").value = s.status || "brainstorming";

    // Routes
    const rBox = document.getElementById("st-routes");
    if (!s.routes || !s.routes.length) {
      rBox.innerHTML = `<div class="st-empty">No routes decided yet. Your agent will ask via brainstorming.</div>`;
    } else {
      rBox.innerHTML = s.routes.map((r, i) => `<div class="st-card">
        <div class="st-row" style="border-top:0;padding:0">
          <div class="st-row-body">
            <div class="st-row-name">${esc(r.area)}</div>
            <div class="st-row-why" style="color:var(--ink)">${esc(r.choice)}</div>
            ${r.why ? `<div class="st-row-why">${esc(r.why)}</div>` : ""}
          </div>
          <button type="button" class="st-rm" data-rm-route="${i}" title="Remove route">✕</button>
        </div>
      </div>`).join("");
    }

    // Stages
    const stBox = document.getElementById("st-stages");
    if (!s.stages || !s.stages.length) {
      stBox.innerHTML = `<div class="st-empty">No tools picked yet. Use quick-add above or ask your agent.</div>`;
    } else {
      stBox.innerHTML = s.stages.map((st, si) => {
        const toolsHtml = (st.tools || []).map((t, ti) => {
          const badges = [
            t.on_pc ? `<span class="st-badge pc">On PC</span>` : "",
            t.mine ? `<span class="st-badge pc">Mine</span>` : "",
            t.cost ? `<span class="st-badge">${esc(t.cost)}</span>` : "",
            t.kind ? `<span class="st-badge">${esc(t.kind)}</span>` : "",
          ].filter(Boolean).join("");
          return `<div class="st-row">
            <div class="st-row-body">
              <div class="st-row-name">${esc(t.name)} ${badges}</div>
              ${t.why ? `<div class="st-row-why">${esc(t.why)}</div>` : ""}
            </div>
            <button type="button" class="st-rm" data-rm-tool="${si}:${ti}" title="Remove tool">✕</button>
          </div>`;
        }).join("");
        const gapsHtml = (st.gaps || []).map((g, gi) => `<div class="st-row">
          <div class="st-row-body">
            <div class="st-row-name"><span class="st-badge gap">Gap</span> ${esc(g)}</div>
          </div>
          <button type="button" class="st-rm" data-rm-gap="${si}:${gi}" title="Dismiss gap">✕</button>
        </div>`).join("");
        return `<div class="st-card">
          <div class="st-card-h">
            <span>${si + 1}. ${esc(st.name)}</span>
            <button type="button" class="st-rm" data-rm-stage="${si}" title="Remove stage">✕</button>
          </div>
          ${toolsHtml}${gapsHtml || (!toolsHtml ? `<div class="st-empty">Empty stage</div>` : "")}
        </div>`;
      }).join("");
    }

    // Skills
    const skBox = document.getElementById("st-skills");
    if (!s.skills || !s.skills.length) {
      skBox.innerHTML = `<div class="st-empty">No skills linked yet.</div>`;
    } else {
      skBox.innerHTML = `<div class="st-card">` + s.skills.map((sk, i) => `<div class="st-row">
        <div class="st-row-body">
          <div class="st-row-name">${esc(sk.name)} ${sk.yours ? `<span class="st-badge pc">Yours</span>` : `<span class="st-badge">Skill</span>`}</div>
          ${sk.why ? `<div class="st-row-why">${esc(sk.why)}</div>` : ""}
        </div>
        <button type="button" class="st-rm" data-rm-skill="${i}" title="Remove skill">✕</button>
      </div>`).join("") + `</div>`;
    }
  }

  async function loadProject(project) {
    state.project = project;
    if (!project) return paint();
    try {
      state.stack = await tauri("stack_read", { project });
      pulseSync("Synced");
    } catch (err) {
      state.stack = null;
      showMsg(String(err), "err");
    }
    paint();
  }

  function renderQuickResults(query) {
    const res = document.getElementById("st-find-results");
    const q = query.trim().toLowerCase();
    if (!q || !state.tools.length) {
      res.hidden = true;
      res.replaceChildren();
      return;
    }
    const matches = state.tools
      .filter((t) => (
        t.name.toLowerCase().includes(q)
        || (t.summary || "").toLowerCase().includes(q)
        || (t.keywords || []).some((k) => k.toLowerCase().includes(q))
      ))
      .slice(0, 8);
    if (!matches.length) {
      res.hidden = true;
      return;
    }
    res.hidden = false;
    res.innerHTML = matches.map((t) => `<button type="button" class="st-res-item" data-add-name="${esc(t.name)}">
      <span><b>${esc(t.name)}</b> <span style="color:var(--dim)">${esc(t.kind || "tool")}</span></span>
      ${t.on_pc ? `<span class="st-badge pc">On PC</span>` : `<span class="st-badge">${esc(t.cost || "unknown")}</span>`}
    </button>`).join("");
  }

  async function boot() {
    document.getElementById("st-mode").addEventListener("click", () => {
      applyTheme(document.body.classList.contains("light") ? "dark" : "light");
    });
    document.getElementById("st-min").addEventListener("click", () => tauri("window_minimize"));
    document.getElementById("st-close").addEventListener("click", () => tauri("window_close"));

    if (!window.__TAURI_INTERNALS__) return;

    try {
      const [active, tools] = await Promise.all([
        tauri("stack_active_state"),
        tauri("load_tools"),
      ]);
      state.tools = Array.isArray(tools) ? tools : [];
      if (active && active.theme) applyTheme(active.theme);
      if (active && active.project) await loadProject(active.project);
    } catch (err) {
      showMsg(String(err), "err");
    }

    // Live file-watch updates emitted from Rust
    if (window.__TAURI__ && window.__TAURI__.event) {
      window.__TAURI__.event.listen("stack-updated", (ev) => {
        if (ev && ev.payload) {
          state.stack = ev.payload;
          paint();
          pulseSync("Live updated");
        }
      });
      window.__TAURI__.event.listen("stack-context-changed", (ev) => {
        if (ev && ev.payload && ev.payload.project) {
          loadProject(ev.payload.project);
        }
      });
    }

    document.getElementById("st-status").addEventListener("change", async (e) => {
      if (!state.stack) return;
      state.stack.status = e.target.value;
      await saveStack();
    });

    document.getElementById("st-reseed").addEventListener("click", async () => {
      if (!state.project || !state.stack) return;
      try {
        state.stack = await tauri("stack_init", {
          project: state.project,
          goal: state.stack.goal,
          today: todayIso(),
        });
        paint();
        showMsg("Re-seeded stack from Tool Shelf RAG.", "ok");
      } catch (err) {
        showMsg(String(err), "err");
      }
    });

    document.getElementById("st-open-dir").addEventListener("click", () => {
      if (state.project) tauri("stack_open_folder", { project: state.project });
    });

    document.getElementById("st-add-route").addEventListener("click", async () => {
      if (!state.stack) return;
      const area = window.prompt("Route area (e.g. Storyboard, 3D modeling, Video editor):");
      if (!area || !area.trim()) return;
      const choice = window.prompt("Chosen route (e.g. Local ComfyUI, Blender 5.3 + TRELLIS.2):");
      if (!choice || !choice.trim()) return;
      state.stack.routes = state.stack.routes || [];
      state.stack.routes.push({ area: area.trim(), choice: choice.trim(), why: "" });
      paint();
      await saveStack();
    });

    document.getElementById("st-add-stage").addEventListener("click", async () => {
      if (!state.stack) return;
      const name = window.prompt("New stage name (e.g. Rigging, Animation, Audio):");
      if (!name || !name.trim()) return;
      state.stack.stages = state.stack.stages || [];
      state.stack.stages.push({ name: name.trim(), tools: [], gaps: [] });
      paint();
      await saveStack();
    });

    const findEl = document.getElementById("st-find");
    findEl.addEventListener("input", (e) => renderQuickResults(e.target.value));
    document.getElementById("st-find-results").addEventListener("click", async (e) => {
      const btn = e.target.closest("[data-add-name]");
      if (!btn || !state.stack) return;
      const tool = state.tools.find((t) => t.name === btn.dataset.addName);
      if (!tool) return;
      if (!state.stack.stages || !state.stack.stages.length) {
        state.stack.stages = [{ name: "Selected Tools", tools: [], gaps: [] }];
      }
      state.stack.stages[0].tools.push({
        name: tool.name,
        kind: tool.kind || "tool",
        cost: tool.cost || "unknown",
        on_pc: !!tool.on_pc,
        mine: !!tool.mine,
        unchecked: !!tool.unchecked,
        why: tool.summary || "",
        repo: tool.repo || "",
        link: tool.link || (tool.repo && tool.repo.includes("/") ? `https://github.com/${tool.repo}` : ""),
        local_path: "",
      });
      findEl.value = "";
      document.getElementById("st-find-results").hidden = true;
      paint();
      await saveStack();
      showMsg(`Added ${tool.name}.`, "ok");
    });

    document.querySelector(".st-body").addEventListener("click", async (e) => {
      if (!state.stack) return;
      const rmRoute = e.target.closest("[data-rm-route]");
      if (rmRoute) {
        state.stack.routes.splice(Number(rmRoute.dataset.rmRoute), 1);
        paint();
        return saveStack();
      }
      const rmStage = e.target.closest("[data-rm-stage]");
      if (rmStage) {
        state.stack.stages.splice(Number(rmStage.dataset.rmStage), 1);
        paint();
        return saveStack();
      }
      const rmTool = e.target.closest("[data-rm-tool]");
      if (rmTool) {
        const [si, ti] = rmTool.dataset.rmTool.split(":").map(Number);
        state.stack.stages[si].tools.splice(ti, 1);
        paint();
        return saveStack();
      }
      const rmGap = e.target.closest("[data-rm-gap]");
      if (rmGap) {
        const [si, gi] = rmGap.dataset.rmGap.split(":").map(Number);
        state.stack.stages[si].gaps.splice(gi, 1);
        paint();
        return saveStack();
      }
      const rmSkill = e.target.closest("[data-rm-skill]");
      if (rmSkill) {
        state.stack.skills.splice(Number(rmSkill.dataset.rmSkill), 1);
        paint();
        return saveStack();
      }
    });

    document.getElementById("st-copy-brief").addEventListener("click", async () => {
      if (!state.stack) return;
      const toolNames = (state.stack.stages || []).flatMap((st) => (st.tools || []).map((t) => t.name));
      const brief = [
        `Build a tool stack for: ${state.stack.goal}`,
        `1. Call tool-shelf MCP plan_stack and recommend_skills (and route_tool per stage).`,
        `2. Use brainstorming to ask me one question at a time about which route to take (local vs cloud vs CLI).`,
        `3. Use find-skills for anything beyond GitHub.`,
        `4. Keep .toolshelf/stack.json updated live after each decision so my Stack Builder side window updates.`,
        toolNames.length ? `Starter picks: ${toolNames.join(", ")}` : "",
      ].filter(Boolean).join("\n");
      try {
        await tauri("clipboard_write", { text: brief });
        showMsg("Copied agent brief to clipboard.", "ok");
      } catch (err) {
        showMsg(String(err), "err");
      }
    });

    document.getElementById("st-export").addEventListener("click", async () => {
      if (!state.project || !state.stack) return;
      try {
        const res = await tauri("stack_export", {
          project: state.project,
          stack: state.stack,
          opts: state.stack.reminders || { instructions: true, cursor_rule: true, claude_hook: true, hermes_brief: true },
          today: todayIso(),
        });
        showMsg(`Built ${res.written.length} file(s), copied ${res.skills_copied.length} skill(s)${res.backed_up.length ? ` (backed up ${res.backed_up.length})` : ""}.`, "ok");
      } catch (err) {
        showMsg(String(err), "err");
      }
    });

    document.getElementById("st-launch").addEventListener("click", async () => {
      if (!state.project) return;
      try {
        const msg = await tauri("launch_agent_with_stack", { profileId: null, project: state.project });
        showMsg(msg, "ok");
      } catch (err) {
        showMsg(String(err), "err");
      }
    });
  }

  boot().catch((err) => showMsg(String(err), "err"));
})();
