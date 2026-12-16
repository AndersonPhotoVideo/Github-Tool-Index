// Add to project, Send to Claude, and the Project kit view. Nothing is copied
// until a button that says so is clicked.

state.kit = {
  project: "",
  agent: "claude-code",
  agents: [],
  recent: [],
  status: null,
  picks: null,
  goal: "",
  suggestions: null,
  ticked: new Set(),
  results: [],
  loaded: false,
  stale: false,
  error: "",
};

// The small panel opened by "Add to project".
const panel = { name: "", project: "", agent: "claude-code", result: "" };

function kitAgents() {
  return kitView.agentList(state.kit.agents);
}

// One read of the agents and recent projects, shared by every caller.
let kitBasics = null;
function loadKitBasics() {
  if (!kitBasics) kitBasics = readKitBasics();
  return kitBasics;
}

async function readKitBasics() {
  const kit = state.kit;
  try {
    const [agents, recent] = await Promise.all([tauri("agent_choices"), tauri("recent_projects")]);
    if (Array.isArray(agents) && agents.length) kit.agents = agents;
    kit.recent = Array.isArray(recent) ? recent : [];
    if (!kit.project && kit.recent.length) kit.project = kit.recent[0];
    kit.loaded = true;
  } catch (err) {
    kit.error = String(err);
  }
}

async function copyPrompt(button, make) {
  const label = button.textContent;
  let ok = false;
  try {
    ok = await copyWithFallback(await make());
  } catch (err) {
    const note = document.getElementById("showing");
    if (note) note.textContent = String(err);
  }
  button.textContent = ok ? "Copied" : "Copy failed";
  button.dataset.copied = ok ? "yes" : "no";
  setTimeout(() => { button.textContent = label; delete button.dataset.copied; }, 1500);
}

function sendToClaude(button) {
  const project = state.kit.project || null;
  return copyPrompt(button, () => tauri("skill_prompt", { name: button.dataset.name, project }));
}

// ---- Add to project panel ------------------------------------------------------

function closeKitPanel() {
  const box = document.getElementById("kit-panel");
  if (!box || box.hidden) return false;
  box.hidden = true;
  box.replaceChildren();
  return true;
}

function projectOptions(selected, recent) {
  const paths = [...recent];
  if (selected && !paths.includes(selected)) paths.unshift(selected);
  const first = selected ? "" : `<option value="" selected>Pick a project…</option>`;
  return first + paths.map((path) => `<option value="${kitView.esc(path)}"${path === selected ? " selected" : ""} title="${kitView.esc(path)}">${kitView.esc(kitView.projectLabel(path))} — ${kitView.esc(path)}</option>`).join("");
}

function agentOptions(selected) {
  return kitAgents().map((agent) => `<option value="${kitView.esc(agent.id)}"${agent.id === selected ? " selected" : ""}>${kitView.esc(agent.label)}</option>`).join("");
}

function paintPanel() {
  const box = document.getElementById("kit-panel");
  const tool = state.tools.find((item) => item.name === panel.name);
  if (!tool) return;
  const where = kitView.destination(state.kit.agents, panel.agent, tool);
  box.innerHTML = `<div class="kp-card" role="dialog" aria-label="Add to project"><button type="button" class="kp-x" data-kit="panel-close" aria-label="Close">${icon("x")}</button><h2>Add ${kitView.esc(tool.name)} to a project</h2><label class="kp-l" for="kp-project">Project</label><div class="kp-row"><select id="kp-project" class="kin">${projectOptions(panel.project, state.kit.recent)}</select><button type="button" class="kb quiet" data-kit="panel-browse">Browse…</button></div><label class="kp-l" for="kp-agent">For</label><select id="kp-agent" class="kin">${agentOptions(panel.agent)}</select><p class="knote">${panel.project ? `Goes to <span class="mono">${kitView.esc(where)}</span> inside the project. Nothing leaves this computer.` : "Pick the folder you work in. Nothing is copied until you press Add."}</p><div class="kp-result">${panel.result}</div><div class="kp-actions"><button type="button" class="kb" data-kit="panel-add"${panel.project ? "" : " disabled"}>Add to project</button><button type="button" class="kb quiet" data-kit="panel-close">Close</button></div></div>`;
  box.querySelector("#kp-project").addEventListener("change", (event) => {
    panel.project = event.target.value;
    panel.result = "";
    paintPanel();
  });
  box.querySelector("#kp-agent").addEventListener("change", (event) => {
    panel.agent = event.target.value;
    panel.result = "";
    paintPanel();
  });
}

async function openAddPanel(name) {
  await loadKitBasics();
  panel.name = name;
  panel.project = state.kit.project || (state.kit.recent[0] || "");
  panel.agent = state.kit.agent;
  panel.result = "";
  const box = document.getElementById("kit-panel");
  box.hidden = false;
  paintPanel();
  const focus = box.querySelector("[data-kit='panel-add']:not([disabled]), [data-kit='panel-browse']");
  if (focus) focus.focus();
}

async function panelBrowse() {
  const path = await tauri("pick_project");
  if (!path) return;
  panel.project = path;
  panel.result = "";
  if (!state.kit.recent.includes(path)) state.kit.recent.unshift(path);
  paintPanel();
}

async function panelAdd(replace) {
  if (!panel.project) return;
  try {
    const result = await tauri("add_skill_to_project", { name: panel.name, project: panel.project, agent: panel.agent, replace });
    panel.result = kitView.resultLineHtml(panel.name, result);
    state.kit.project = panel.project;
    state.kit.agent = panel.agent;
    await kitRefresh();
  } catch (err) {
    panel.result = kitView.errorLineHtml(panel.name, String(err));
  }
  paintPanel();
}

// ---- Project kit view ------------------------------------------------------------

async function kitRefresh() {
  const kit = state.kit;
  if (!kit.project) {
    kit.status = null;
    kit.picks = null;
    return;
  }
  try {
    const [status, picks] = await Promise.all([
      tauri("project_status", { project: kit.project, agent: kit.agent }),
      tauri("project_picks", { project: kit.project }),
    ]);
    kit.status = Array.isArray(status) ? status : [];
    kit.picks = picks || null;
    if (kit.suggestions) {
      kit.suggestions = await tauri("project_suggestions", { goal: kit.goal, project: kit.project });
    }
    kit.error = "";
  } catch (err) {
    kit.error = String(err);
  }
}

async function kitSetProject(path) {
  const kit = state.kit;
  kit.project = path;
  kit.status = null;
  kit.picks = null;
  kit.suggestions = null;
  kit.ticked = new Set();
  kit.results = [];
  await kitRefresh();
  if (state.view === "kit") render();
}

async function kitBrowse() {
  const path = await tauri("pick_project");
  if (!path) return;
  if (!state.kit.recent.includes(path)) state.kit.recent.unshift(path);
  await kitSetProject(path);
}

async function kitSuggest() {
  const kit = state.kit;
  const input = document.getElementById("kit-goal");
  kit.goal = input ? input.value.trim() : kit.goal;
  if (!kit.goal) {
    kit.suggestions = null;
    kit.error = "Say what the project is first, in a few words.";
    render();
    return;
  }
  try {
    kit.suggestions = await tauri("project_suggestions", { goal: kit.goal, project: kit.project });
    kit.error = "";
  } catch (err) {
    kit.error = String(err);
  }
  render();
}

function kitGroups() {
  const kit = state.kit;
  return [(kit.picks && kit.picks.picks) || [], kit.suggestions || []];
}

function setKitResult(name, html) {
  const results = state.kit.results;
  const at = results.findIndex((item) => item.name === name);
  if (at >= 0) results[at].html = html;
  else results.push({ name, html });
}

async function kitAddSelected() {
  const kit = state.kit;
  const names = kitView.selectedNames(kitGroups(), kit.ticked);
  if (!names.length || !kit.project) return;
  kit.results = [];
  for (const name of names) {
    try {
      const result = await tauri("add_skill_to_project", { name, project: kit.project, agent: kit.agent, replace: false });
      setKitResult(name, kitView.resultLineHtml(name, result));
      if (result.status !== "conflict") kit.ticked.delete(name);
    } catch (err) {
      setKitResult(name, kitView.errorLineHtml(name, String(err)));
    }
  }
  await kitRefresh();
  render();
}

async function kitReplace(name) {
  const kit = state.kit;
  try {
    const result = await tauri("add_skill_to_project", { name, project: kit.project, agent: kit.agent, replace: true });
    setKitResult(name, kitView.resultLineHtml(name, result));
    kit.ticked.delete(name);
  } catch (err) {
    setKitResult(name, kitView.errorLineHtml(name, String(err)));
  }
  await kitRefresh();
  render();
}

async function kitUpdate(name) {
  const kit = state.kit;
  try {
    const result = await tauri("update_project_skill", { name, project: kit.project, agent: kit.agent });
    setKitResult(name, kitView.resultLineHtml(name, result));
  } catch (err) {
    setKitResult(name, kitView.errorLineHtml(name, String(err)));
  }
  await kitRefresh();
  render();
}

function syncAddSelected() {
  const button = document.getElementById("kit-add-selected");
  if (!button) return;
  const count = kitView.selectedNames(kitGroups(), state.kit.ticked).length;
  button.textContent = kitView.addSelectedLabel(count);
  button.disabled = count === 0;
}

function renderKit() {
  const kit = state.kit;
  document.getElementById("title").textContent = "Project kit";
  document.getElementById("folds").hidden = true;
  document.getElementById("scope").hidden = true;
  paintChips([]);
  const totals = new Map();
  for (const tool of state.tools) totals.set(shelfOf(tool), (totals.get(shelfOf(tool)) || 0) + 1);
  paintShelves((letter) => totals.get(letter) || 0, "");

  const sub = document.getElementById("sub");
  const showing = document.getElementById("showing");
  const list = document.getElementById("list");
  list.replaceChildren();
  showing.replaceChildren(el(`<b>Nothing is copied until you click Add.</b>`));
  if (!window.__TAURI_INTERNALS__) {
    sub.textContent = "Project kit works in the Tool Shelf app.";
    return;
  }
  if (kit.loaded && kit.stale) {
    // The view was just opened: read the project again, so files written since
    // (such as picks Claude saved) show up. What was drawn last stays until then.
    kit.stale = false;
    kitRefresh().then(() => { if (state.view === "kit") render(); });
  }
  if (!kit.loaded) {
    kit.stale = false;
    sub.textContent = kit.error || "Reading your projects…";
    if (!kit.error) {
      loadKitBasics().then(async () => {
        await kitRefresh();
        if (state.view === "kit") render();
      });
    }
    return;
  }
  const agent = kitAgents().find((item) => item.id === kit.agent) || kitAgents()[0];
  sub.textContent = kit.project ? `${kitView.projectLabel(kit.project)} · for ${agent.label}` : "Pick a project to see its skills and get suggestions.";

  const box = el(`<div class="kit"></div>`);
  if (kit.error) box.append(el(`<p class="kresult" data-status="error">${kitView.esc(kit.error)}</p>`));
  box.insertAdjacentHTML("beforeend", `<section class="kitcard kpick-bar"><label class="kp-l" for="kit-project">Project</label><div class="kp-row"><select id="kit-project" class="kin">${projectOptions(kit.project, kit.recent)}</select><button type="button" class="kb quiet" data-kit="kit-browse">Browse…</button><button type="button" class="kb quiet" data-kit="kit-refresh" title="Read the project again">Refresh</button></div><label class="kp-l" for="kit-agent">For</label><select id="kit-agent" class="kin">${agentOptions(kit.agent)}</select></section>`);
  if (!kit.project) {
    box.append(el(`<p class="knote">Pick the folder you work in. Tool Shelf only reads it until you add something.</p>`));
    list.append(box);
    wireKit(box);
    return;
  }
  const folder = agent.folder;
  box.insertAdjacentHTML("beforeend", `<h3 class="kh">In this project</h3>${kitView.projectListHtml(kit.status || [], folder)}`);
  if (kit.picks) {
    const goal = kit.picks.goal ? ` for “${kitView.esc(kit.picks.goal)}”` : "";
    box.insertAdjacentHTML("beforeend", `<h3 class="kh">Recommended by Claude</h3><p class="knote">Picks Claude saved in this project${goal}. Tick the ones you want.</p>${kit.picks.picks.length ? kitView.pickListHtml(kit.picks.picks, kit.ticked, "picks") : `<p class="knote">The file has no picks in it.</p>`}`);
  }
  box.insertAdjacentHTML("beforeend", `<h3 class="kh">Suggested by Tool Shelf</h3><div class="kask"><input id="kit-goal" class="kin" type="text" placeholder="What is this project? For example: a website that sends invoices" value="${kitView.esc(kit.goal)}" autocomplete="off"><button type="button" class="kb" data-kit="suggest">Suggest skills</button><button type="button" class="kb quiet" data-kit="ask-claude">Ask Claude</button></div>`);
  if (kit.suggestions) {
    box.insertAdjacentHTML("beforeend", kit.suggestions.length ? kitView.pickListHtml(kit.suggestions, kit.ticked, "suggested") : `<p class="knote">No skill on your shelf fits that. Try other words, or ask Claude.</p>`);
  } else {
    box.insertAdjacentHTML("beforeend", `<p class="knote">Type what the project is and press Suggest skills. Ask Claude copies a prompt that has Claude pick, then asks you before copying anything.</p>`);
  }
  const count = kitView.selectedNames(kitGroups(), kit.ticked).length;
  box.insertAdjacentHTML("beforeend", `<div class="kbar kadd"><button type="button" class="kb" id="kit-add-selected" data-kit="add-selected"${count ? "" : " disabled"}>${kitView.addSelectedLabel(count)}</button></div>`);
  if (kit.results.length) box.insertAdjacentHTML("beforeend", `<div class="kresults">${kit.results.map((item) => item.html).join("")}</div>`);
  list.append(box);
  wireKit(box);
}

function wireKit(box) {
  const project = box.querySelector("#kit-project");
  if (project) project.addEventListener("change", (event) => kitSetProject(event.target.value));
  const agent = box.querySelector("#kit-agent");
  if (agent) {
    agent.addEventListener("change", async (event) => {
      state.kit.agent = event.target.value;
      await kitRefresh();
      render();
    });
  }
  const goal = box.querySelector("#kit-goal");
  if (goal) {
    goal.addEventListener("input", () => { state.kit.goal = goal.value; });
    goal.addEventListener("keydown", (event) => {
      if (event.key === "Enter") { event.preventDefault(); kitSuggest(); }
    });
  }
}

// ---- One click handler for every kit button ----------------------------------------

document.addEventListener("click", async (event) => {
  const button = event.target.closest("[data-kit]");
  if (!button || button.disabled || !window.__TAURI_INTERNALS__) return;
  const act = button.dataset.kit;
  if (act === "tick") return;
  event.stopPropagation();
  const name = button.dataset.name;
  if (act === "add") return openAddPanel(name);
  if (act === "send") return sendToClaude(button);
  if (act === "panel-close") return closeKitPanel();
  if (act === "panel-browse") return panelBrowse();
  if (act === "panel-add") return panelAdd(false);
  if (act === "replace") return button.closest("#kit-panel") ? panelAdd(true) : kitReplace(name);
  if (act === "add-folder" || act === "rescan") return mineAct(act);
  if (act === "use-folder" || act === "remove-folder") return mineAct(act, button.dataset.path);
  if (act === "kit-browse") return kitBrowse();
  if (act === "kit-refresh") {
    await kitRefresh();
    return render();
  }
  if (act === "suggest") return kitSuggest();
  if (act === "add-selected") return kitAddSelected();
  if (act === "update") return kitUpdate(name);
  if (act === "ask-claude") {
    const input = document.getElementById("kit-goal");
    const goal = input ? input.value : state.kit.goal;
    state.kit.goal = goal;
    return copyPrompt(button, () => tauri("ask_claude_prompt", { project: state.kit.project || null, goal }));
  }
}, true);

document.addEventListener("change", (event) => {
  const box = event.target.closest("[data-kit='tick']");
  if (!box) return;
  const ticked = state.kit.ticked;
  if (box.checked) ticked.add(box.dataset.name);
  else ticked.delete(box.dataset.name);
  syncAddSelected();
});

// A click outside the panel's card closes it.
document.getElementById("kit-panel").addEventListener("click", (event) => {
  if (event.target.id === "kit-panel") closeKitPanel();
});
