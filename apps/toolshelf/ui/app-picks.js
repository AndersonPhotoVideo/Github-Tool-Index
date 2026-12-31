// Add to project and Copy for agent, on every tool: the clicks, the keys, the
// menu, picking several at once, and the note that says what was done.

const PICK_FACE = "toolshelf-pick-face";
const PICK_PROJECT = "toolshelf-pick-project";
const ticks = { on: false, names: new Set() };
let pickPanel = null; // { names, project } while the project picker is open

function remembered(key) {
  try { return localStorage.getItem(key) || ""; } catch (err) { return ""; }
}
function rememberAs(key, value) {
  try { localStorage.setItem(key, value); } catch (err) { /* private file window */ }
}
function toolNamed(name) { return state.tools.find((tool) => tool.name === name); }

function pickedNames() {
  const rows = (state.kit.picks && state.kit.picks.picks) || [];
  return new Set(rows.map((pick) => pick.shelf_name || pick.name));
}
function pickSplit(tool) {
  const faceId = picksView.face(remembered(PICK_FACE), pickedNames().has(tool.name));
  return picksView.splitHtml(tool, faceId, kitView.projectLabel(state.kit.project));
}
// Redraw the buttons in place after a pick changed, so the list keeps its spot.
function syncPicks() {
  document.querySelectorAll(".split[data-for]").forEach((node) => {
    const tool = toolNamed(node.dataset.for);
    if (tool) node.replaceWith(el(pickSplit(tool)));
  });
}
async function loadPicks() {
  await loadKitBasics();
  const last = remembered(PICK_PROJECT);
  if (last && state.kit.recent.includes(last)) state.kit.project = last;
  await kitRefresh();
  syncPicks();
}

// ---- The note at the bottom -----------------------------------------------------

let toastTimer = null;
function toast(line, actions = [], bad = false) {
  const box = document.getElementById("toast");
  box.replaceChildren(el(`<span>${kitView.esc(line)}</span>`));
  box.classList.toggle("bad", bad);
  for (const [label, run] of actions) {
    const button = el(`<button type="button" class="kb quiet">${kitView.esc(label)}</button>`);
    button.addEventListener("click", () => { box.hidden = true; run(); });
    box.append(button);
  }
  box.hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => { box.hidden = true; }, actions.length ? 8000 : 2600);
}

// ---- Adding and taking out ------------------------------------------------------

async function addPicks(names, project) {
  try {
    const added = await tauri("project_add_picks", { project, names });
    state.kit.project = project;
    rememberAs(PICK_PROJECT, project);
    if (!state.kit.recent.includes(project)) state.kit.recent.unshift(project);
    await afterPicks();
    const actions = [];
    if (added.length) actions.push(["Undo", () => removePicks(added, project, true)]);
    actions.push(["Other project…", () => openPickPanel(names)]);
    const skill = names.length === 1 && toolNamed(names[0]);
    if (skill && kitView.canAdd(skill)) actions.push(["Copy the skill in too…", () => openAddPanel(skill.name)]);
    toast(picksView.addedLine(added, names.length, kitView.projectLabel(project)), actions);
    return true;
  } catch (err) {
    toast(String(err), names.length === 1 ? [["Copy for agent", () => copyForAgent(names[0])]] : [], true);
    return false;
  }
}

async function removePicks(names, project, quiet) {
  try {
    await tauri("project_remove_picks", { project, names });
    await afterPicks();
    const what = names.length === 1 ? names[0] : `${names.length} tools`;
    toast(`Took ${what} out of ${kitView.projectLabel(project)}`, quiet ? [] : [["Undo", () => addPicks(names, project)]]);
  } catch (err) {
    toast(String(err), [], true);
  }
}

async function afterPicks() {
  await kitRefresh();
  if (state.view === "kit") render();
  syncPicks();
}

// One click once a project has been chosen here. The first time, ask which.
async function startAdd(names) {
  if (!names.length) return false;
  await loadKitBasics();
  const project = state.kit.project;
  if (project && project === remembered(PICK_PROJECT)) return addPicks(names, project);
  openPickPanel(names);
  return false;
}

function openPickPanel(names) {
  pickPanel = { names, project: state.kit.project || state.kit.recent[0] || "" };
  document.getElementById("kit-panel").hidden = false;
  paintPickPanel();
}

function paintPickPanel() {
  const { names, project } = pickPanel;
  const box = document.getElementById("kit-panel");
  const what = names.length === 1 ? kitView.esc(names[0]) : `${names.length} tools`;
  box.innerHTML = `<div class="kp-card" role="dialog" aria-label="Pick a project"><button type="button" class="kp-x" data-kit="panel-close" aria-label="Close">${icon("x")}</button><h2>Add ${what} to a project</h2><p class="knote">Records the pick in your project. Installs nothing.</p><label class="kp-l" for="pp-project">Project</label><div class="kp-row"><select id="pp-project" class="kin">${projectOptions(project, state.kit.recent)}</select><button type="button" class="kb quiet" data-pick="panel-browse">Choose folder…</button></div><div class="kp-actions"><button type="button" class="kb" data-pick="panel-add"${project ? "" : " disabled"}>Add to project</button><button type="button" class="kb quiet" data-kit="panel-close">Cancel</button></div></div>`;
  box.querySelector("#pp-project").addEventListener("change", (event) => {
    pickPanel.project = event.target.value;
    paintPickPanel();
  });
  box.querySelector(project ? "[data-pick='panel-add']" : "[data-pick='panel-browse']").focus();
}

async function copyMade(make, line) {
  try {
    if (await copyWithFallback(await make())) toast(line);
  } catch (err) {
    toast(String(err), [], true);
  }
}
function copyForAgent(name) {
  return copyMade(() => tauri("agent_prompt", { name }), "Copied for your agent");
}

// ---- The menu behind the arrow --------------------------------------------------

function closePickMenu() {
  const menu = document.getElementById("pick-menu");
  if (menu.hidden) return false;
  menu.hidden = true;
  return true;
}

function openPickMenu(button, tool) {
  const menu = document.getElementById("pick-menu");
  const again = !menu.hidden && menu.dataset.for === tool.name;
  closePickMenu();
  if (again) return;
  closePopover();
  menu.dataset.for = tool.name;
  menu.innerHTML = picksView.menuHtml(tool, button.closest(".split").dataset.face, (toolLink(tool) || {}).href);
  menu.hidden = false;
  const at = button.getBoundingClientRect();
  const below = at.bottom + 6 + menu.offsetHeight < window.innerHeight;
  menu.style.left = `${Math.max(8, at.right - menu.offsetWidth)}px`;
  menu.style.top = `${below ? at.bottom + 6 : at.top - 6 - menu.offsetHeight}px`;
  menu.querySelector("button").focus();
}

// ---- Picking several at once ----------------------------------------------------

function setTicking(on) {
  ticks.on = on;
  ticks.names.clear();
  document.body.classList.toggle("ticking", on);
  document.getElementById("pick-many").classList.toggle("on", on);
  syncTicks();
}

function syncTicks() {
  const count = ticks.names.size;
  document.getElementById("pick-bar").hidden = !ticks.on;
  const add = document.getElementById("pick-bar-add");
  add.textContent = picksView.addLabel(count);
  add.disabled = !count;
  document.querySelectorAll(".row[data-name]").forEach((row) => {
    const on = ticks.names.has(row.dataset.name);
    row.classList.toggle("ticked", on);
    if (ticks.on) row.setAttribute("aria-selected", String(on));
    else row.removeAttribute("aria-selected");
  });
}

function toggleTick(name) {
  if (!ticks.names.delete(name)) ticks.names.add(name);
  syncTicks();
}

// ---- Clicks and keys ------------------------------------------------------------

async function pickAct(act, name, button) {
  const tool = toolNamed(name);
  if (act === "menu") return openPickMenu(button, tool);
  closePickMenu();
  if (act === "add" || act === "copy") {
    rememberAs(PICK_FACE, act);
    syncPicks();
    return act === "add" ? startAdd([name]) : copyForAgent(name);
  }
  if (act === "remove") return removePicks([name], state.kit.project);
  if (act === "add-other") {
    await loadKitBasics();
    return openPickPanel([name]);
  }
  if (act === "guide") {
    toast("Reading the install guide…");
    return copyMade(() => tauri("install_guide_text", { name }), "Install guide copied");
  }
  if (act === "open") return invoke("open_repo", { repo: toolLink(tool).href });
  if (act === "copy-link") return copyMade(() => toolLink(tool).href, "Link copied");
  if (act === "copy-skill") return openAddPanel(name);
  if (act === "send") return copyMade(() => tauri("skill_prompt", { name, project: state.kit.project || null }), "Copied for your agent");
  if (act === "stack") return copyMade(() => tauri("project_stack_prompt", { project: state.kit.project }), "Whole stack copied for your agent");
  if (act === "many") return setTicking(!ticks.on);
  if (act === "many-add") {
    const names = [...ticks.names];
    if (await startAdd(names)) setTicking(false);
    return undefined;
  }
  if (act === "panel-browse") {
    const path = await tauri("pick_project");
    if (!path) return undefined;
    if (!state.kit.recent.includes(path)) state.kit.recent.unshift(path);
    pickPanel.project = path;
    return paintPickPanel();
  }
  if (act === "panel-add") {
    const { names, project } = pickPanel;
    closeKitPanel();
    if (await addPicks(names, project) && ticks.on) setTicking(false);
  }
  return undefined;
}

document.addEventListener("click", (event) => {
  const button = event.target.closest("[data-pick]");
  if (!button) {
    closePickMenu();
    const row = ticks.on && event.target.closest(".row[data-name]");
    if (row && !event.target.closest("a, button")) {
      event.stopPropagation();
      toggleTick(row.dataset.name);
    }
    return;
  }
  event.stopPropagation();
  if (!button.disabled && window.__TAURI_INTERNALS__) pickAct(button.dataset.pick, button.dataset.name, button);
}, true);

// A adds and C copies, for the row that has the focus or is under the pointer.
document.addEventListener("keydown", (event) => {
  if (event.ctrlKey || event.metaKey || event.altKey || !window.__TAURI_INTERNALS__) return;
  if (event.target.closest("input, textarea, select, .kit-panel")) return;
  const focused = event.target.closest(".row[data-name]");
  if (event.key === "Enter" && focused === event.target && focused) {
    openDetail(toolNamed(focused.dataset.name));
    return;
  }
  const key = event.key.toLowerCase();
  if (key !== "a" && key !== "c") return;
  const row = focused || document.querySelector(".row[data-name]:hover");
  if (!row) return;
  event.preventDefault();
  if (ticks.on && key === "a") toggleTick(row.dataset.name);
  else if (key === "c") copyForAgent(row.dataset.name);
  else if (pickedNames().has(row.dataset.name)) removePicks([row.dataset.name], state.kit.project);
  else startAdd([row.dataset.name]);
});
