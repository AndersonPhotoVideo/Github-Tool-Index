// Drawing the main list: chips, groups, cards, rows, and folds.

// E1: chips are rebuilt only when their set or counts change, otherwise
// updated in place, so a pressed chip springs back instead of being swapped.
function paintChips(specs) {
  const chips = document.getElementById("chips");
  const sig = specs.map((spec) => spec.html).join("");
  if (chips.dataset.sig !== sig) {
    chips.replaceChildren(...specs.map((spec) => {
      const button = el(spec.html);
      button.addEventListener("click", spec.click);
      return button;
    }));
    chips.dataset.sig = sig;
  }
  specs.forEach((spec, index) => {
    const button = chips.children[index];
    button.classList.toggle("is-on", spec.on);
    button.setAttribute("aria-pressed", spec.on ? "true" : "false");
  });
}

// E2: the list fades up when a filter chip is clicked. Typing stays instant.
function fadeList() {
  if (!pointerStarted()) return;
  document.getElementById("list").animate(motion.listFade(), { duration: 150, easing: motion.EASE_OUT });
}

// The list's rows come from Rust (loadList). render() draws at once when they
// are current; otherwise it asks, and only the newest answer is drawn.
// It returns a promise that settles once that draw is done.
let listGen = 0;
function render() {
  if (state.view !== "shelf" || listFresh()) {
    paint();
    return Promise.resolve();
  }
  const gen = ++listGen;
  return loadList().then((list) => {
    if (gen !== listGen) return;
    state.list = list;
    paint();
  });
}

// E6: a view fades in, all parts together, when the person switches views.
let shownView = "";
function paint() {
  const switched = !!shownView && shownView !== state.view;
  // Opening the Project kit reads the project again (see renderKit).
  if (state.view === "kit" && shownView !== "kit") state.kit.stale = true;
  shownView = state.view;
  drawView();
  if (switched) enterView();
  updateBlur();
}

function enterView() {
  if (!pointerStarted()) return;
  const reduce = reduceMotion();
  const parts = [document.querySelector(".hd > div"), document.getElementById("chips"), document.querySelector(".tb"), document.getElementById("list")];
  for (const part of parts) if (part) part.animate(motion.viewIn(reduce), { duration: motion.viewMs(reduce), easing: motion.EASE_OUT });
}

// R2: the soft blur at the list's bottom edge goes away at the end of the list.
function updateBlur() {
  const list = document.getElementById("list");
  const blur = document.querySelector(".gblur");
  if (!list || !blur) return;
  blur.classList.toggle("gone", list.scrollTop + list.clientHeight >= list.scrollHeight - 4);
}

function drawView() {
  paintDiscover();
  paintYours();
  const shelf = state.view === "shelf";
  document.getElementById("folds").hidden = !shelf;
  document.getElementById("pick-many").parentElement.hidden = !shelf || !window.__TAURI_INTERNALS__;
  document.getElementById("scope").hidden = state.view !== "trending";
  document.getElementById("pc-tools").hidden = true;
  document.getElementById("pc-bar").hidden = true;
  if (!shelf && ticks.on) setTicking(false);
  for (const view of ["mcp", "agents"]) {
    const button = document.getElementById(`open-${view}`);
    button.classList.toggle("here", state.view === view);
    button.setAttribute("aria-pressed", state.view === view ? "true" : "false");
  }
  const page = { trending: renderTrending, myskills: renderMySkills, kit: renderKit, pc: renderPc, mcp: renderMcp, agents: renderAgents }[state.view];
  if (page) {
    page();
    return;
  }
  document.getElementById("title").textContent = "GitHub Tools";
  const rows = visible();
  const catName = (CATS.find((item) => item[0] === state.cat) || CATS[0])[1];
  const ready = state.tools.filter((tool) => tool.kind === "skill").length;
  const power = state.tools.filter((tool) => tool.kind === "mcp").length;
  const idle = state.tools.length - ready - power;
  document.getElementById("sub").textContent = `${state.tools.length} tools · ${ready} work right away · ${power} add a power · ${idle} idle until used`;
  if (!examplesOn) document.getElementById("q").placeholder = PLACEHOLDER;

  const chipSpecs = CATS.map(([id, label, color, glyph]) => ({
    html: `<button type="button" class="chip" style="--c:${color}">${icon(glyph)}<span class="cl">${label}</span><span class="cn num">${countTopic(id)}</span></button>`,
    on: id ? state.cat === id : !state.cat,
    click: () => {
      state.cat = id && state.cat !== id ? id : "";
      writeUrl();
      render().then(fadeList);
    },
  }));
  for (const [id, label] of COST_CHIPS) {
    const count = costCount(id);
    const title = id === "free" ? ` title="Usable at no cost, including a free plan or free self-hosting"` : "";
    chipSpecs.push({
      html: `<button type="button" class="chip"${title}><span class="cl">${label}</span><span class="cn num">${count}</span></button>`,
      on: state.cost === id,
      click: () => {
        state.cost = id;
        writeUrl();
        render().then(fadeList);
      },
    });
  }
  paintChips(chipSpecs);

  const showing = document.getElementById("showing");
  showing.replaceChildren();
  if (state.cat) {
    showing.append(el(`<b class="num">${rows.length}</b>`), document.createTextNode(" of "), el(`<span class="num">${state.tools.length}</span>`), document.createTextNode(" tools in "), el(`<b>${catName}</b>`));
    const clear = el(`<button type="button" class="clear">${icon("x")} Show everything</button>`);
    clear.addEventListener("click", () => { state.cat = ""; writeUrl(); render(); });
    showing.append(clear);
  } else {
    showing.append(el(`<b class="num">${rows.length}</b>`), document.createTextNode(" tools"));
  }
  if (state.cost) showing.append(document.createTextNode(` · ${costLabel(state.cost)}`));

  const byShelf = new Map(SHELVES.map(([letter]) => [letter, []]));
  const loose = [];
  for (const tool of rows) {
    const letter = shelfOf(tool);
    if (byShelf.has(letter)) byShelf.get(letter).push(tool);
    else loose.push(tool);
  }
  const shelfTotals = new Map();
  for (const tool of state.tools) {
    const letter = shelfOf(tool);
    shelfTotals.set(letter, (shelfTotals.get(letter) || 0) + 1);
  }
  // Skills from the person's own folders that no shelf holds get a group of their own.
  const yours = loose.filter((tool) => tool.mine);
  if (yours.length) loose.splice(0, loose.length, ...loose.filter((tool) => !tool.mine));
  const present = SHELVES.filter(([letter]) => (byShelf.get(letter) || []).length);
  if (state.cat) present.sort((a, b) => (byShelf.get(b[0]) || []).length - (byShelf.get(a[0]) || []).length);
  if (!present.some(([letter]) => letter === state.active)) state.active = present.length ? present[0][0] : "";

  paintShelves((letter) => (byShelf.get(letter) || []).length, state.active);

  const list = document.getElementById("list");
  const savedTop = jumpTo ? 0 : list.scrollTop;
  list.replaceChildren();
  const card = recommendation(rows);
  if (card) list.append(recommendCard(card));
  if (state.q.trim() && Array.isArray(state.meaning)) {
    for (const tool of rows) list.append(row(tool));
    if (!rows.length) list.append(el(`<p class="showing">No tools match that description.</p>`));
    list.scrollTop = 0;
    return;
  }
  for (const [letter, name] of present) {
    const items = byShelf.get(letter) || [];
    list.append(group(letter, name, items, shelfTotals.get(letter) || items.length));
  }
  if (yours.length) list.append(group("Y", "Your skills", yours, yours.length));
  if (loose.length) list.append(group("•", "Not on a shelf", loose, loose.length));
  const hidden = SHELVES.filter(([letter]) => !(byShelf.get(letter) || []).length).length;
  if (state.cat && hidden) {
    const label = (CATS.find((item) => item[0] === state.cat) || ["", "this"])[1];
    list.append(el(`<section class="grp folded empty-shelves"><button type="button" class="gt" disabled><span class="gn">${hidden} more shelves</span><span class="gc">no ${label} tools in them</span></button></section>`));
  }
  if (jumpTo) {
    const letter = jumpTo;
    requestAnimationFrame(() => scrollListToShelf(letter));
  } else {
    list.scrollTop = savedTop;
  }
}

function recommendCard(card) {
  const chips = card.picks.map((tool) => `<button type="button" class="rec-chip" data-tool="${escapeHtml(tool.name)}">${escapeHtml(tool.name)}</button>`).join("");
  const node = el(`<section class="rec"><span class="tag best">Best pick</span>${costTag(card.best)}<h2>${escapeHtml(card.best.name)}</h2><p>${escapeHtml(card.why)}</p>${chips ? `<div class="rec-pairs">Pairs well with ${chips}</div>` : ""}</section>`);
  node.querySelectorAll(".rec-chip").forEach((button) => {
    const tool = state.tools.find((item) => item.name === button.dataset.tool);
    if (!tool) return;
    button.addEventListener("click", (event) => {
      const point = { x: event.clientX, y: event.clientY };
      clearTimeout(popTimer);
      popTimer = setTimeout(() => openPopover(tool, point.x, point.y), 280);
    });
    button.addEventListener("dblclick", () => {
      clearTimeout(popTimer);
      closePopover();
      openDetail(tool);
    });
  });
  return node;
}

function group(letter, name, items, total) {
  const shut = state.allShut || state.shut.has(letter);
  const section = el(`<section class="grp ${shut ? "folded" : "open"}" id="shelf-${letter}" data-shelf="${letter}"><button type="button" class="gt" aria-expanded="${shut ? "false" : "true"}">${icon("chev")}<span class="ltr">${letter}</span><span class="gn">${escapeHtml(name)}</span><span class="gc num">${items.length} of ${total}</span></button><div class="fold"><div class="items"${shut ? " inert" : ""}></div></div></section>`);
  const box = section.querySelector(".items");
  for (const tool of items) box.append(row(tool));
  section.querySelector(".gt").addEventListener("click", () => {
    const next = shelfNav.toggleFold({
      allShut: state.allShut,
      shut: [...state.shut],
      letter: letter,
      shelves: SHELVES.map(([id]) => id),
    });
    state.allShut = next.allShut;
    state.shut = new Set(next.shut);
    applyFolds();
  });
  return section;
}

// E3: fold in place so a shelf can open and shut by height. Fold all and
// Open all still redraw the list, so they stay instant. Folded rows are
// inert, so the Tab key skips them.
function applyFolds() {
  const list = document.getElementById("list");
  const instant = !pointerStarted();
  if (instant) list.classList.add("no-anim");
  list.querySelectorAll("section.grp[data-shelf]").forEach((section) => {
    const shut = motion.folded(section.dataset.shelf, state.allShut, state.shut);
    section.classList.toggle("folded", shut);
    section.classList.toggle("open", !shut);
    section.querySelector(".gt").setAttribute("aria-expanded", shut ? "false" : "true");
    section.querySelector(".items").inert = shut;
  });
  if (instant) requestAnimationFrame(() => requestAnimationFrame(() => list.classList.remove("no-anim")));
  setTimeout(updateBlur, 260);
}

function kindIcon(kind) {
  return { model: "spark", skill: "spark", mcp: "plug", tool: "code", library: "code" }[kind] || "monitor";
}

function row(tool) {
  const repo = tool.repo && tool.repo.includes("/") ? tool.repo : "";
  const kact = window.__TAURI_INTERNALS__ ? pickSplit(tool) : "";
  const article = el(`<article class="row${ticks.names.has(tool.name) ? " ticked" : ""}" data-name="${escapeHtml(tool.name)}" tabindex="0"><span class="kt">${icon(kindIcon(tool.kind))}</span><div class="rb"><h2>${escapeHtml(tool.name)}</h2><p>${escapeHtml(tool.summary || "")}</p></div><div class="rt">${costTag(tool)}<span class="tag">${escapeHtml(face(tool.kind))}</span><span class="tag">${escapeHtml(effect(tool.kind))}</span>${statusTag(tool)}</div>${(() => { const link = toolLink(tool); return link ? `<a class="repo" href="${escapeHtml(link.href)}">${escapeHtml(link.label)} ${icon("out")}</a>` : `<span class="repo">${tool.mine ? "On this computer" : "No public repo"}</span>`; })()}${kact}</article>`);
  const link = article.querySelector("a.repo");
  if (link) {
    link.addEventListener("click", (event) => {
      event.stopPropagation();
      if (!window.__TAURI_INTERNALS__) return;
      event.preventDefault();
      window.__TAURI_INTERNALS__.invoke("open_repo", { repo: (toolLink(tool) || {}).href || repo });
    });
  }
  article.addEventListener("click", (event) => {
    if (event.target.closest("a, .kactions")) return;
    const point = { x: event.clientX, y: event.clientY };
    clearTimeout(popTimer);
    popTimer = setTimeout(() => openPopover(tool, point.x, point.y), 280);
  });
  article.addEventListener("dblclick", (event) => {
    if (event.target.closest("a, .kactions")) return;
    clearTimeout(popTimer);
    closePopover();
    openDetail(tool);
  });
  return article;
}

function setAll(shut) {
  state.allShut = shut;
  state.shut = new Set();
  document.getElementById("fold-all").classList.toggle("on", shut);
  document.getElementById("open-all").classList.toggle("on", !shut);
  writeUrl();
  render();
}
