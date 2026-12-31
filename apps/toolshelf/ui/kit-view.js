// How the My skills and Project kit views are drawn, and the small decisions
// behind their buttons. Kept apart from the window code so it can be tested
// without one (tests/kit-view.test.mjs). Every name, path and line that came
// from a person's own files goes through esc(): a skill's SKILL.md can hold
// anything.
(function (root) {
  function esc(value) {
    return String(value == null ? "" : value).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }

  // The agents the app offers when it cannot ask Rust (the same three, same order).
  const AGENTS = [
    { id: "claude-code", label: "Claude Code", folder: ".claude/skills" },
    { id: "codex", label: "Codex", folder: ".agents/skills" },
    { id: "cursor", label: "Cursor", folder: ".cursor/skills" },
  ];

  const svg = (paths) => `<svg class="ic" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${paths}</svg>`;
  const ICONS = {
    folder: svg('<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>'),
    skill: svg('<path d="m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3z"/>'),
    plus: svg('<path d="M12 5v14M5 12h14"/>'),
    check: svg('<path d="m5 12.5 4.5 4.5L19 7.5"/>'),
    copy: svg('<rect x="9" y="9" width="12" height="12" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>'),
    chev: svg('<path d="m6 9 6 6 6-6"/>'),
    out: svg('<path d="M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>'),
    link: svg('<path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.8 1.7M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"/>'),
    book: svg('<path d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20V2H6.5A2.5 2.5 0 0 0 4 4.5zM4 19.5A2.5 2.5 0 0 0 6.5 22H20v-5"/>'),
    tool: svg('<path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/>'),
  };

  // A skill that can be added to a project or sent to Claude is a skill entry.
  function isSkill(tool) { return !!tool && tool.kind === "skill"; }
  // Adding needs a copy on this computer. A shelf skill without one can only be sent.
  function canAdd(tool) { return isSkill(tool) && !!String(tool.local_path || "").trim(); }

  function agentList(agents) { return Array.isArray(agents) && agents.length ? agents : AGENTS; }
  function agentFolder(agents, id) {
    const found = agentList(agents).find((agent) => agent.id === id);
    return found ? found.folder : "";
  }

  // The folder name a skill keeps inside a project: the last part of its own folder.
  function folderName(tool) {
    const parts = String(tool.local_path || "").split(/[\\/]+/).filter(Boolean);
    return parts.length ? parts[parts.length - 1] : String(tool.name || "");
  }

  // Where the copy will go, relative to the project. Never a full path.
  function destination(agents, id, tool) {
    const folder = agentFolder(agents, id);
    return folder ? `${folder}/${folderName(tool)}` : "";
  }

  function countLabel(count, one, many) { return `${count} ${count === 1 ? one : many}`; }

  // "12 skills from 2 folders", or the line that invites the first folder.
  function foldersLine(info) {
    const folders = (info && info.folders) || [];
    if (!folders.length) return "No skills folder yet";
    return `${countLabel(info.total || 0, "skill", "skills")} from ${countLabel(folders.length, "folder", "folders")}`;
  }

  function folderRowHtml(folder) {
    const why = folder.from_env ? `<p class="kwhy">Set by the TOOLSHELF_SKILLS_DIR setting. Change it there.</p>` : "";
    const missing = folder.count === 0 ? `<span class="tag unv">No skills found</span>` : "";
    const action = folder.from_env ? "" : `<button type="button" class="kb quiet" data-kit="remove-folder" data-path="${esc(folder.path)}">Remove</button>`;
    return `<article class="row krow"><span class="kt">${ICONS.folder}</span><div class="rb"><h2 class="mono">${esc(folder.path)}</h2><p>${countLabel(folder.count, "skill", "skills")}</p>${why}</div><div class="rt">${missing}</div><div class="act">${action}</div></article>`;
  }

  function foldersHtml(info) {
    const folders = (info && info.folders) || [];
    if (!folders.length) return "";
    return `<div class="items">${folders.map(folderRowHtml).join("")}</div>`;
  }

  function suggestionRowHtml(item) {
    return `<article class="row krow"><span class="kt">${ICONS.folder}</span><div class="rb"><h2 class="mono">${esc(item.path)}</h2><p>${countLabel(item.count, "skill", "skills")} found here</p></div><div class="rt"></div><div class="act"><button type="button" class="kb" data-kit="use-folder" data-path="${esc(item.path)}">Use this folder</button></div></article>`;
  }

  function suggestionsHtml(list) {
    if (!list || !list.length) return "";
    return `<h3 class="kh">Folders that look like they hold skills</h3><p class="knote">Nothing is added until you click.</p><div class="items">${list.map(suggestionRowHtml).join("")}</div>`;
  }

  // What the My skills view says before any folder is set.
  function emptyHtml() {
    return `<section class="kitcard"><h2>Add your own skills</h2><p>Point Tool Shelf at a folder that holds your skills. They then show up on your shelf, in search, and to Claude through the router.</p><p><button type="button" class="kb" data-kit="add-folder">Add folder</button></p></section>`;
  }

  const STATE_TEXT = {
    current: "Up to date",
    out_of_date: "Shelf copy is newer",
    changed_in_project: "Changed in this project",
    not_from_shelf: "Not from your shelf",
  };
  function stateText(state) { return STATE_TEXT[state] || ""; }
  function stateTag(state) {
    const text = stateText(state);
    if (!text) return "";
    const cls = state === "current" ? " pc" : state === "out_of_date" ? " newer" : " unv";
    return `<span class="tag${cls}">${esc(text)}</span>`;
  }

  // One skill already in the project. Update is offered only when the shelf's
  // copy is newer and the project's copy was not edited.
  function projectRowHtml(skill) {
    const update = skill.state === "out_of_date" ? `<button type="button" class="kb" data-kit="update" data-name="${esc(skill.name)}">Update</button>` : "";
    return `<article class="row krow"><span class="kt">${ICONS.skill}</span><div class="rb"><h2>${esc(skill.name)}</h2><p class="mono">${esc(skill.folder)}</p></div><div class="rt">${stateTag(skill.state)}</div><div class="act">${update}</div></article>`;
  }

  function projectListHtml(rows, folder) {
    if (!rows || !rows.length) return `<p class="knote">No skills in ${esc(folder)} yet.</p>`;
    return `<div class="items">${rows.map(projectRowHtml).join("")}</div>`;
  }

  // A line in the Recommended and Suggested lists. A skill with no copy on this
  // computer, or one the shelf does not have, cannot be ticked.
  function tickable(item) { return !!item && item.on_shelf !== false && !!item.can_add; }

  function pickNote(item) {
    if (item.on_shelf === false) return `<span class="tag unv">Not on your shelf</span>`;
    if (item.is_skill === false) return "";
    if (!item.can_add) return `<span class="tag unv">No copy on this PC</span>`;
    if (item.in_project === "current") return `<span class="tag pc">Already in project</span>`;
    if (item.in_project === "out_of_date") return `<span class="tag newer">In project, older</span>`;
    if (item.in_project === "changed_in_project") return `<span class="tag unv">In project, edited</span>`;
    return "";
  }

  function pickRowHtml(item, ticked, group) {
    const name = item.shelf_name || item.name;
    const can = tickable(item);
    const mark = item.is_skill === false ? `<span class="kt">${ICONS.tool}</span>` : "";
    const box = `<input type="checkbox" class="kbox" data-kit="tick" data-group="${esc(group)}" data-name="${esc(name)}" aria-label="Add ${esc(name)}"${can ? "" : " disabled"}${can && ticked && ticked.has(name) ? " checked" : ""}>`;
    const yours = item.yours ? `<span class="tag yours">Yours</span>` : "";
    const drop = group === "picks" ? `<button type="button" class="kb quiet" data-pick="remove" data-name="${esc(item.name)}">Remove</button>` : "";
    const send = item.on_shelf !== false && item.is_skill !== false && !item.can_add ? `<button type="button" class="kb quiet" data-kit="send" data-name="${esc(name)}">Send to Claude</button>` : "";
    return `<article class="row krow kpick">${mark || `<label class="kt kcheck">${box}</label>`}<div class="rb"><h2>${esc(item.name)}</h2><p>${esc(item.why || "")}</p></div><div class="rt">${yours}${pickNote(item)}</div><div class="act">${send}${drop}</div></article>`;
  }

  function pickListHtml(items, ticked, group) {
    return `<div class="items">${items.map((item) => pickRowHtml(item, ticked, group)).join("")}</div>`;
  }

  // The names to add: ticked, and still something that can be added.
  function selectedNames(groups, ticked) {
    const names = [];
    for (const items of groups) {
      for (const item of items || []) {
        const name = item.shelf_name || item.name;
        if (tickable(item) && ticked.has(name) && !names.includes(name)) names.push(name);
      }
    }
    return names;
  }

  function addSelectedLabel(count) { return count > 0 ? `Add ${count} selected` : "Add selected"; }

  // One result line per skill after an add. A conflict carries the Replace button.
  function resultLineHtml(name, result) {
    const replace = result.status === "conflict" ? ` <button type="button" class="kb" data-kit="replace" data-name="${esc(name)}">Replace, keep the old copy</button>` : "";
    return `<p class="kresult" data-status="${esc(result.status)}"><b>${esc(name)}</b> ${esc(result.message)}${replace}</p>`;
  }

  function errorLineHtml(name, message) {
    return `<p class="kresult" data-status="error"><b>${esc(name)}</b> ${esc(message)}</p>`;
  }

  // The box shown when neither the window nor Rust could put text on the clipboard.
  function copyBoxHtml(text) {
    return `<div class="kp-card" role="dialog" aria-label="Copy by hand"><h2>Copy it by hand</h2><p class="knote">The clipboard did not take it. Select the text below, press Ctrl C, then paste it where you need it.</p><textarea class="kin kcopy" readonly rows="10" spellcheck="false">${esc(text)}</textarea><div class="kp-actions"><button type="button" class="kb" data-copybox="close">Close</button></div></div>`;
  }

  function projectLabel(path) {
    const parts = String(path || "").split(/[\\/]+/).filter(Boolean);
    return parts.length ? parts[parts.length - 1] : String(path || "");
  }

  root.kitView = { ICONS,
    esc: esc, AGENTS: AGENTS, isSkill: isSkill, canAdd: canAdd, agentList: agentList, agentFolder: agentFolder,
    folderName: folderName, destination: destination, countLabel: countLabel,
    foldersLine: foldersLine, folderRowHtml: folderRowHtml, foldersHtml: foldersHtml, suggestionsHtml: suggestionsHtml,
    emptyHtml: emptyHtml, stateText: stateText, stateTag: stateTag, projectRowHtml: projectRowHtml,
    projectListHtml: projectListHtml, tickable: tickable, pickNote: pickNote, pickRowHtml: pickRowHtml,
    pickListHtml: pickListHtml, selectedNames: selectedNames, addSelectedLabel: addSelectedLabel,
    resultLineHtml: resultLineHtml, errorLineHtml: errorLineHtml, projectLabel: projectLabel, copyBoxHtml: copyBoxHtml,
  };
})(typeof window !== "undefined" ? window : globalThis);
