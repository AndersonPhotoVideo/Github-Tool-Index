// The side list of shelves, its marker, and the Discover links.

function shelfLettersVisible(letters) {
  return (letters || []).filter((letter) => SHELVES.some(([id]) => id === letter));
}

async function goShelf(letter) {
  state.view = "shelf";
  if (!listFresh()) state.list = await loadList();
  const plan = shelfNav.planShelfJump({
    cat: state.cat,
    q: state.q,
    allShut: state.allShut,
    shut: [...state.shut],
    letter: letter,
    shelves: SHELVES.map(([id]) => id),
    visibleLetters: shelfLettersVisible(state.list && state.list.shelves),
    visibleWithoutCategory: shelfLettersVisible(state.list && state.list.shelves_any_topic),
  });
  state.cat = plan.cat;
  state.q = plan.q;
  if (!plan.q) state.meaning = null;
  state.allShut = plan.allShut;
  state.shut = new Set(plan.shut);
  state.active = plan.active;
  const input = document.getElementById("q");
  if (input) input.value = state.q;
  jumpTo = letter;
  if (!writeUrl()) render();
}

function paintActive(letter, snap) {
  document.querySelectorAll("#shelves li").forEach((item) => {
    const on = item.dataset.shelf === letter;
    item.classList.toggle("here", on);
    if (on) item.setAttribute("aria-current", "true");
    else item.removeAttribute("aria-current");
  });
  moveMarker(letter, snap);
}

// E4: the gold marker slides to a clicked shelf and snaps while scrolling.
function moveMarker(letter, snap) {
  const shelves = document.getElementById("shelves");
  const mark = shelves && shelves.querySelector(".mk");
  if (!mark) return;
  const rows = [...shelves.querySelectorAll("li")].map((item) => ({ letter: item.dataset.shelf, top: item.offsetTop, height: item.offsetHeight }));
  const at = motion.markerAt(rows, letter);
  if (!at.show) {
    mark.classList.remove("show");
    return;
  }
  if (snap) mark.classList.remove("ready");
  mark.style.height = `${at.h}px`;
  mark.style.transform = `translateY(${at.y}px)`;
  mark.classList.add("show");
  if (snap) {
    void mark.offsetWidth;
    mark.classList.add("ready");
  }
}

function shelfOffsets() {
  const list = document.getElementById("list");
  if (!list) return [];
  const base = list.getBoundingClientRect().top - list.scrollTop;
  return [...list.querySelectorAll("section[data-shelf]")].map((section) => ({
    letter: section.dataset.shelf,
    top: section.getBoundingClientRect().top - base,
  }));
}

function syncActiveFromScroll() {
  const list = document.getElementById("list");
  if (!list || jumpTo) return;
  const letter = shelfNav.activeFromOffsets(shelfOffsets(), list.scrollTop);
  if (!letter || letter === state.active) return;
  state.active = letter;
  paintActive(letter, true);
}

function scrollListToShelf(letter) {
  const list = document.getElementById("list");
  const node = document.getElementById("shelf-" + letter);
  if (!list || !node) {
    jumpTo = "";
    return;
  }
  const top = Math.max(0, node.getBoundingClientRect().top - list.getBoundingClientRect().top + list.scrollTop - 2);
  const reduce = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduce || Math.abs(top - list.scrollTop) < 2) {
    list.scrollTop = top;
    jumpTo = "";
    syncActiveFromScroll();
    return;
  }
  const start = list.scrollTop;
  const delta = top - start;
  const began = performance.now();
  const duration = 340;
  const step = (now) => {
    const t = Math.min(1, (now - began) / duration);
    const eased = 1 - Math.pow(1 - t, 3);
    list.scrollTop = start + delta * eased;
    if (t < 1) requestAnimationFrame(step);
    else {
      jumpTo = "";
      syncActiveFromScroll();
    }
  };
  requestAnimationFrame(step);
}

// Built once, then updated in place, so the marker (E4) and a press (E1) can show.
function paintShelves(countOf, active) {
  const shelves = document.getElementById("shelves");
  if (!shelves.querySelector("li")) {
    shelves.replaceChildren(el(`<i class="mk" aria-hidden="true"></i>`));
    for (const [letter, name] of SHELVES) {
      const item = el(`<li data-shelf="${letter}"><span class="sl">${letter}</span><span class="sn">${escapeHtml(name)}</span><span class="sc num"></span></li>`);
      item.addEventListener("click", () => goShelf(letter));
      shelves.append(item);
    }
    requestAnimationFrame(() => requestAnimationFrame(() => shelves.querySelector(".mk").classList.add("ready")));
  }
  shelves.querySelectorAll("li").forEach((item) => {
    const count = countOf(item.dataset.shelf);
    item.classList.toggle("on", count > 0);
    item.classList.toggle("dim", !(count > 0));
    item.querySelector(".sc").textContent = count > 0 ? count : "–";
  });
  paintActive(active, !pointerStarted());
}

// The side list with every tool counted, for the pages that filter nothing.
function paintAllShelves() {
  const totals = new Map();
  for (const tool of state.tools) totals.set(shelfOf(tool), (totals.get(shelfOf(tool)) || 0) + 1);
  paintShelves((letter) => totals.get(letter) || 0, "");
}

function paintDiscover() {
  const here = state.view === "trending";
  const list = document.getElementById("discover");
  let item = list.querySelector("li");
  if (item) {
    // Updated in place so a press (E1) can spring back.
    item.classList.toggle("here", here);
    if (here) item.setAttribute("aria-current", "true");
    else item.removeAttribute("aria-current");
    return;
  }
  item = el(`<li class="on${here ? " here" : ""}" ${here ? 'aria-current="true"' : ""}><span class="sl"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 17l6-6 4 4 8-8"/><path d="M15 7h6v6"/></svg></span><span class="sn">Trending on GitHub</span><span class="sc num"></span></li>`);
  item.addEventListener("click", () => {
    // Opening the view again is how a person retries after it did not load.
    const failed = !!state.trend.error;
    state.trend.error = "";
    if (state.view === "trending") {
      if (failed) render();
      return;
    }
    state.view = "trending";
    closePopover();
    if (!writeUrl()) render();
  });
  list.append(item);
}

// The Yours group: My skills, Project kit and On this PC. Built once, then updated in place.
const YOURS = [
  ["myskills", "My skills", '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>'],
  ["kit", "Project kit", '<path d="M4 8h16v12H4z"/><path d="M9 8V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v3M4 13h16"/>'],
  ["pc", "On this PC", '<rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/>'],
];

function mineCount() {
  return state.tools.filter((tool) => tool.mine).length;
}

// Skills from the person's own folders are counted under My skills.
function pcCount() {
  return state.tools.filter((tool) => tool.on_pc && !tool.mine).length;
}

function goView(view) {
  if (state.view === view) return;
  state.view = view;
  closePopover();
  if (!writeUrl()) render();
}

function paintYours() {
  const list = document.getElementById("yours");
  if (!list) return;
  if (!list.querySelector("li")) {
    for (const [view, label, path] of YOURS) {
      const item = el(`<li class="on" data-view="${view}"><span class="sl"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${path}</svg></span><span class="sn">${label}</span><span class="sc num"></span></li>`);
      item.addEventListener("click", () => goView(view));
      list.append(item);
    }
  }
  list.querySelectorAll("li").forEach((item) => {
    const here = state.view === item.dataset.view;
    item.classList.toggle("here", here);
    if (here) item.setAttribute("aria-current", "true");
    else item.removeAttribute("aria-current");
    const count = { myskills: mineCount, pc: pcCount }[item.dataset.view];
    item.querySelector(".sc").textContent = count ? String(count()) : "";
  });
}
