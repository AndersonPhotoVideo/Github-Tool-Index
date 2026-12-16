// The My skills view: the folders the person pointed Tool Shelf at, and the
// skills found in them. Folders are only added by a click.

state.mine = { info: null, suggestions: [], error: "", note: "", loading: false };

function tauri(cmd, args) {
  return window.__TAURI_INTERNALS__.invoke(cmd, args || {});
}

async function loadMine() {
  const mine = state.mine;
  if (mine.loading) return;
  if (!window.__TAURI_INTERNALS__) {
    mine.error = "My skills works in the Tool Shelf app.";
    if (state.view === "myskills") render();
    return;
  }
  mine.loading = true;
  try {
    const [info, suggestions] = await Promise.all([tauri("my_skills_state"), tauri("my_skills_suggestions")]);
    mine.info = info;
    mine.suggestions = Array.isArray(suggestions) ? suggestions : [];
    mine.error = "";
  } catch (err) {
    mine.error = `Your skills folders could not be read: ${String(err)}`;
  }
  mine.loading = false;
  if (state.view === "myskills") render();
}

// After a folder changed, the shelf has to be read again so the skills show up.
async function reloadTools(info) {
  const mine = state.mine;
  if (info) mine.info = info;
  try {
    const tools = await tauri("load_tools");
    if (Array.isArray(tools) && tools.length) state.tools = tools;
    mine.suggestions = (await tauri("my_skills_suggestions")) || [];
  } catch (err) {
    mine.error = String(err);
  }
  render();
}

async function mineAct(act, path) {
  const mine = state.mine;
  mine.error = "";
  mine.note = "";
  try {
    if (act === "add-folder") {
      const info = await tauri("my_skills_add_folder");
      if (!info) return;
      mine.note = "Folder added. Nothing was copied or uploaded.";
      await reloadTools(info);
      return;
    }
    if (act === "use-folder") {
      mine.note = "Folder added. Nothing was copied or uploaded.";
      await reloadTools(await tauri("my_skills_add_suggested", { path }));
      return;
    }
    if (act === "remove-folder") {
      mine.note = "Folder removed from Tool Shelf. Its files were not touched.";
      await reloadTools(await tauri("my_skills_remove_folder", { path }));
      return;
    }
    if (act === "rescan") {
      mine.note = "Folders read again.";
      await reloadTools(await tauri("my_skills_rescan"));
    }
  } catch (err) {
    mine.note = "";
    mine.error = String(err);
    render();
  }
}

function renderMySkills() {
  const mine = state.mine;
  document.getElementById("title").textContent = "My skills";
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
  showing.replaceChildren(el(`<b>Stays on this computer. Never uploaded.</b>`));
  if (!mine.info && !mine.error) {
    sub.textContent = "Reading your skills folders…";
    loadMine();
    return;
  }
  if (!mine.info) {
    sub.textContent = mine.error;
    return;
  }
  const info = mine.info;
  sub.textContent = kitView.foldersLine(info);
  const box = el(`<div class="kit"></div>`);
  if (mine.error) box.append(el(`<p class="kresult" data-status="error">${kitView.esc(mine.error)}</p>`));
  if (mine.note) box.append(el(`<p class="kresult" data-status="ok">${kitView.esc(mine.note)}</p>`));
  if (!info.folders.length) {
    box.insertAdjacentHTML("beforeend", kitView.emptyHtml() + kitView.suggestionsHtml(mine.suggestions));
    list.append(box);
    return;
  }
  box.insertAdjacentHTML("beforeend", `<div class="kbar"><button type="button" class="kb" data-kit="add-folder">Add folder</button><button type="button" class="kb quiet" data-kit="rescan">Rescan</button></div>${kitView.foldersHtml(info)}${kitView.suggestionsHtml(mine.suggestions)}<h3 class="kh">Your skills</h3>`);
  const skills = state.tools.filter((tool) => tool.mine);
  if (!skills.length) {
    box.append(el(`<p class="knote">No skills were found in these folders. A skill is a folder with a SKILL.md file in it.</p>`));
  } else {
    const items = el(`<div class="items"></div>`);
    for (const tool of skills) items.append(row(tool));
    box.append(items);
  }
  list.append(box);
  list.scrollTop = 0;
}
