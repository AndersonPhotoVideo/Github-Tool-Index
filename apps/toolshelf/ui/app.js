const SHELVES = [
  ["A", "Claude Code skills & plugins"],
  ["B", "Model runners & AI platforms"],
  ["C", "Agents, MCP & context tools"],
  ["D", "Browser & web data"],
  ["E", "Video, image & creative"],
  ["F", "Finance & trading"],
  ["G", "Security: defensive"],
  ["H", "Business & productivity"],
  ["I", "Instagram & social"],
  ["J", "Learning & research"],
  ["K", "System & devices"],
  ["L", "Security: red team"],
  ["M", "OSINT & intel"],
  ["N", "LoRAs for ComfyUI"],
];

const CATS = [
  ["", "Everything", "#0e1116", "grid"],
  ["3d", "3D", "#d23a0a", "cube"],
  ["animation", "Animation", "#d6337a", "layers"],
  ["video", "Video", "#2f5bea", "film"],
  ["pictures", "Pictures", "#0f9d77", "image"],
  ["voice", "Voice", "#7a4dff", "mic"],
  ["memory", "Memory", "#0b8fb3", "db"],
  ["coding", "Coding", "#1f2937", "code"],
  ["connectors", "Connectors", "#c27a00", "plug"],
  ["design", "Design", "#e0457b", "palette"],
  ["agents", "Agents", "#3c6e47", "bot"],
  ["skills", "Skills", "#8a5cf6", "spark"],
  ["money", "Money", "#2b8a3e", "coin"],
  ["web", "Web", "#1971c2", "globe"],
  ["safety", "Safety", "#b42318", "shield"],
];

const KIND_LABEL = { skill: "Skill", tool: "Tool", app: "App", model: "Model", mcp: "Connector", library: "Library" };
const KIND_FACE = { skill: "Skill", tool: "Tool", app: "App", model: "AI model", mcp: "Add-on (MCP)", library: "Library" };

const state = { tools: [], unusable: new Set(), cat: "", q: "", cost: "", shut: new Set(), allShut: false, active: "", meaning: null, view: "shelf", trend: { data: null, error: "", loading: false, scope: "ai", period: "week" } };
const TREND_PERIODS = [
  ["week", "This week", "Stars gained in the last 7 days"],
  ["month", "This month", "Stars gained in the last 30 days"],
  ["year", "New this year", "Repos created this year, by stars"],
  ["ever", "Most starred ever", "All-time stars"],
];
const COST_FILTERS = new Set(["free", "free_only", "freemium", "paid", "unknown"]);
const COST_CHIPS = [["", "All"], ["free", "Free"], ["free_only", "Free only"], ["freemium", "Freemium"], ["paid", "Paid"], ["unknown", "Unknown"]];
let jumpTo = "";
let ownHash = "";
const PLACEHOLDER = "Search or describe what you want to make";

// Motion (motion.js): only an action a pointer started animates. Ctrl K,
// typing and Enter stay instant.
let lastInput = "pointer";
window.addEventListener("pointerdown", () => { lastInput = "pointer"; }, true);
window.addEventListener("keydown", () => { lastInput = "key"; }, true);
function pointerStarted() { return motion.animates(lastInput); }
function reduceMotion() { return window.matchMedia("(prefers-reduced-motion: reduce)").matches; }

function kindLabel(kind) { return KIND_LABEL[kind] || ""; }
function face(kind) { return KIND_FACE[kind] || "Tool"; }
function statusTag(tool) {
  if (tool.unchecked) return `<span class="tag unv">Not checked</span>`;
  return tool.on_pc ? `<span class="tag pc">On your PC</span>` : "";
}
function costLabel(cost) {
  const key = String(cost || "").toLowerCase();
  if (key === "free") return "Free";
  if (key === "free_only") return "Free only";
  if (key === "freemium") return "Freemium";
  if (key === "paid") return "Paid";
  if (key === "unknown") return "Unknown";
  return "";
}
function costTag(tool) {
  const label = costLabel(tool.cost);
  if (!label) return "";
  const note = tool.cost_note ? ` title="${escapeHtml(tool.cost_note)}"` : "";
  return `<span class="tag"${note}>${label}</span>`;
}
function toolLink(tool) {
  if (tool.link) return { href: tool.link, label: String(tool.link).replace(/^https?:\/\//, "") };
  if (tool.repo && String(tool.repo).includes("/")) return { href: `https://github.com/${tool.repo}`, label: tool.repo };
  return null;
}
function effect(kind) {
  if (kind === "skill") return "Works right away";
  if (kind === "mcp") return "Adds a power";
  return "Idle until used";
}
function entryMatchesCost(entry, cost) {
  const want = String(cost || "").trim().toLowerCase();
  if (!COST_FILTERS.has(want)) return true;
  const tag = String(entry.cost || "").toLowerCase();
  if (want === "free") return tag === "free" || tag === "freemium";
  if (want === "free_only") return tag === "free";
  return tag === want;
}
function filterEntries(entries, cats, q, cost) {
  const selected = cats.filter(Boolean);
  const query = (q || "").trim().toLowerCase();
  return entries.filter((entry) => {
    if (!entryMatchesCost(entry, cost)) return false;
    if (selected.length && !(entry.topics || []).some((topic) => selected.includes(topic))) return false;
    if (!query) return true;
    const keywords = Array.isArray(entry.keywords) ? entry.keywords.join(" ") : "";
    const hay = [entry.name, entry.summary, entry.description, entry.how_used, entry.repo || "", keywords, kindLabel(entry.kind), (entry.topics || []).join(" ")].join("\n").toLowerCase();
    return hay.includes(query);
  });
}
function countTopic(id) {
  if (!id) return state.tools.length;
  return state.tools.filter((tool) => (tool.topics || []).includes(id)).length;
}
function shelfOf(tool) { return tool.shelf || ""; }
function visible() {
  const query = state.q.trim();
  if (query && Array.isArray(state.meaning)) {
    const byName = new Map(state.tools.map((tool) => [tool.name, tool]));
    let rows = state.meaning.map((name) => byName.get(name)).filter(Boolean);
    if (state.cat) rows = rows.filter((tool) => (tool.topics || []).includes(state.cat));
    if (state.cost) rows = rows.filter((tool) => entryMatchesCost(tool, state.cost));
    return rows.slice(0, 12);
  }
  return filterEntries(state.tools, state.cat ? [state.cat] : [], state.q, state.cost);
}

function isDescription(query) {
  const text = query.trim().toLowerCase();
  if (!text) return false;
  return !state.tools.some((tool) => tool.name.toLowerCase() === text);
}

function whyLine(tool) {
  const source = (tool.description || "").trim() || (tool.use_cases && tool.use_cases[0]) || tool.summary || "";
  const sentence = source.split(/(?<=\.)\s/)[0] || source;
  return sentence.length > 180 ? `${sentence.slice(0, 177)}…` : sentence;
}

function recommendation(rows) {
  if (!isDescription(state.q)) return null;
  const choice = bestPick.choose(rows, state.tools, state.unusable);
  if (!choice) return null;
  return { best: choice.best, why: whyLine(choice.best), picks: choice.picks };
}

function icon(name) {
  const paths = {
    grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
    cube: '<path d="M21 16V8a2 2 0 0 0-1-1.73l-7-4a2 2 0 0 0-2 0l-7 4A2 2 0 0 0 3 8v8a2 2 0 0 0 1 1.73l7 4a2 2 0 0 0 2 0l7-4A2 2 0 0 0 21 16z"/><path d="M3.27 6.96 12 12.01l8.73-5.05"/><path d="M12 22.08V12"/>',
    layers: '<path d="m12 2 10 5-10 5L2 7z"/><path d="m2 17 10 5 10-5"/><path d="m2 12 10 5 10-5"/>',
    film: '<rect x="2" y="2" width="20" height="20" rx="2.2"/><path d="M7 2v20M17 2v20M2 12h20M2 7h5M2 17h5M17 17h5M17 7h5"/>',
    image: '<rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-3.1-3.1a2 2 0 0 0-2.8 0L6 21"/>',
    mic: '<rect x="9" y="2" width="6" height="12" rx="3"/><path d="M19 10v2a7 7 0 0 1-14 0v-2M12 19v3"/>',
    db: '<ellipse cx="12" cy="5" rx="9" ry="3"/><path d="M3 5v14c0 1.7 4 3 9 3s9-1.3 9-3V5"/><path d="M3 12c0 1.7 4 3 9 3s9-1.3 9-3"/>',
    code: '<path d="m16 18 6-6-6-6M8 6l-6 6 6 6"/>',
    plug: '<path d="M12 22v-5M9 8V2M15 8V2M18 8v5a6 6 0 0 1-12 0V8z"/>',
    palette: '<circle cx="13.5" cy="6.5" r="1.2"/><circle cx="17.5" cy="10.5" r="1.2"/><circle cx="8.5" cy="7.5" r="1.2"/><circle cx="6.5" cy="12.5" r="1.2"/><path d="M12 2a10 10 0 0 0 0 20c.9 0 1.7-.8 1.7-1.7 0-.4-.2-.8-.4-1.1-.3-.3-.4-.7-.4-1.1a1.6 1.6 0 0 1 1.6-1.7h2A5.5 5.5 0 0 0 22 11c0-5-4.5-9-10-9z"/>',
    bot: '<rect x="3" y="11" width="18" height="10" rx="2"/><circle cx="12" cy="5" r="2"/><path d="M12 7v4M8 16h.01M16 16h.01"/>',
    spark: '<path d="m12 3-1.9 5.8a2 2 0 0 1-1.3 1.3L3 12l5.8 1.9a2 2 0 0 1 1.3 1.3L12 21l1.9-5.8a2 2 0 0 1 1.3-1.3L21 12l-5.8-1.9a2 2 0 0 1-1.3-1.3z"/>',
    coin: '<circle cx="12" cy="12" r="10"/><path d="M16 8h-6a2 2 0 1 0 0 4h4a2 2 0 1 1 0 4H8M12 18V6"/>',
    globe: '<circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20M2 12h20"/>',
    shield: '<path d="M20 13c0 5-3.5 7.5-7.7 9a1 1 0 0 1-.6 0C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.2-2.7a1.2 1.2 0 0 1 1.6 0C14.5 3.8 17 5 19 5a1 1 0 0 1 1 1z"/>',
    monitor: '<rect x="2" y="3" width="20" height="14" rx="2"/><path d="M8 21h8M12 17v4"/>',
    search: '<circle cx="11" cy="11" r="7.5"/><path d="m21 21-4.6-4.6"/>',
    x: '<path d="M18 6 6 18M6 6l12 12"/>',
    chev: '<path d="m6 9 6 6 6-6"/>',
    chevRight: '<path d="m9 18 6-6-6-6"/>',
    out: '<path d="M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>',
  };
  const stroke = name === "grid" || name === "cube" ? "1.8" : "1.8";
  return `<svg class="ic" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="${stroke}" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${paths[name] || ""}</svg>`;
}

function el(html) {
  const box = document.createElement("template");
  box.innerHTML = html.trim();
  return box.content.firstChild;
}

function readUrl() {
  const params = new URLSearchParams((location.hash || "").replace(/^#/, ""));
  const cat = params.get("cat") || "";
  state.cat = CATS.some((item) => item[0] === cat) ? cat : "";
  const cost = (params.get("cost") || "").toLowerCase();
  state.cost = COST_FILTERS.has(cost) ? cost : "";
  state.q = params.get("q") || "";
  state.view = params.get("view") === "trending" ? "trending" : "shelf";
  const input = document.getElementById("q");
  if (input && input.value !== state.q) input.value = state.q;
}

function writeUrl() {
  const params = new URLSearchParams();
  if (state.view === "trending") params.set("view", "trending");
  if (state.cat) params.set("cat", state.cat);
  if (state.cost) params.set("cost", state.cost);
  if (state.q.trim()) params.set("q", state.q.trim());
  if (state.allShut) params.set("folded", "1");
  const next = params.toString();
  const current = (location.hash || "").replace(/^#/, "");
  if (new URLSearchParams(current).toString() === next) return false;
  ownHash = next;
  location.hash = next;
  return true;
}

function applyMode(mode) {
  const light = mode === "light";
  document.body.classList.toggle("light", light);
  document.body.classList.toggle("dark", !light);
  const button = document.getElementById("mode");
  button.textContent = light ? "Dark mode" : "Light mode";
  button.setAttribute("aria-pressed", light ? "true" : "false");
  try { localStorage.setItem("toolshelf-mode", light ? "light" : "dark"); } catch (err) { /* private file window */ }
}

function shelfLettersVisible(cat, q) {
  const rows = filterEntries(state.tools, cat ? [cat] : [], q);
  return [...new Set(rows.map((tool) => shelfOf(tool)).filter((letter) => SHELVES.some(([id]) => id === letter)))];
}

function goShelf(letter) {
  state.view = "shelf";
  const plan = shelfNav.planShelfJump({
    cat: state.cat,
    q: state.q,
    allShut: state.allShut,
    shut: [...state.shut],
    letter: letter,
    shelves: SHELVES.map(([id]) => id),
    visibleLetters: shelfLettersVisible(state.cat, state.q),
    visibleWithoutCategory: shelfLettersVisible("", state.q),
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

async function loadTrending() {
  const trend = state.trend;
  if (trend.loading) return;
  if (!window.__TAURI_INTERNALS__) {
    trend.error = "Trending works in the Tool Shelf app.";
    render();
    return;
  }
  trend.loading = true;
  try {
    trend.data = await window.__TAURI_INTERNALS__.invoke("load_trending");
    trend.error = "";
  } catch (err) {
    trend.error = String(err || "Trending did not load.");
  }
  trend.loading = false;
  if (state.view === "trending") render();
}

function trendRows() {
  const trend = state.trend;
  return (trend.data && trend.data[trend.scope] && trend.data[trend.scope][trend.period]) || [];
}

async function trendAct(act, repo) {
  const row = trendRows().find((item) => item.repo === repo);
  if (!row) return;
  if (act === "open") {
    const tool = state.tools.find((item) => String(item.repo || "").toLowerCase() === repo.toLowerCase());
    if (!tool) return;
    state.view = "shelf";
    if (!writeUrl()) render();
    openDetail(tool);
    return;
  }
  if (!window.__TAURI_INTERNALS__) return;
  const animate = pointerStarted();
  try {
    const today = new Date().toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric" });
    const next = act === "add"
      ? await window.__TAURI_INTERNALS__.invoke("add_own_tool", { row, today })
      : await window.__TAURI_INTERNALS__.invoke("remove_own_tool", { repo });
    if (Array.isArray(next) && next.length) state.tools = next;
    if (act === "add" && animate) await showAdded(repo);
    else render();
  } catch (err) {
    document.getElementById("showing").textContent = String(err || "That did not save.");
  }
}

// E7: "Add to shelf" turns into "Added" (a 2 px blur masks each word swap),
// then the row settles to Remove. The list keeps its place while it redraws.
async function showAdded(repo) {
  const list = document.getElementById("list");
  const find = () => [...list.querySelectorAll(".trow")].find((item) => item.dataset.repo === repo);
  const row = find();
  const button = row && row.querySelector('[data-act="add"]');
  const label = button && button.querySelector(".lbl");
  const tag = row && row.querySelector(".tag.unv .tx");
  if (!label || !tag) {
    render();
    return;
  }
  const reduce = reduceMotion();
  const play = (node, ms, frames) => node.animate(frames, { duration: ms, easing: "ease", fill: "forwards" }).finished.catch(() => {});
  await Promise.all([play(label, 110, motion.labelOut(reduce)), play(tag, 110, motion.labelOut(reduce))]);
  button.classList.add("done");
  label.textContent = motion.ADD_STEPS[1];
  tag.textContent = "Added by you";
  play(label, 180, motion.labelIn(reduce));
  play(tag, 180, motion.labelIn(reduce));
  await new Promise((done) => setTimeout(done, 1300));
  if (!button.isConnected) return;
  await play(label, 110, motion.labelOut(reduce));
  const top = list.scrollTop;
  render();
  list.scrollTop = top;
  const settled = find();
  const next = settled && settled.querySelector(".act .lbl");
  if (next) play(next, 180, motion.labelIn(reduce));
}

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

function renderTrending() {
  const trend = state.trend;
  document.getElementById("title").textContent = "Trending on GitHub";
  document.getElementById("folds").hidden = true;
  const scope = document.getElementById("scope");
  scope.hidden = false;
  scope.querySelectorAll("button").forEach((button) => button.classList.toggle("on", button.dataset.scope === trend.scope));

  paintChips(TREND_PERIODS.map(([id, label]) => ({
    html: `<button type="button" class="chip"><span class="cl">${label}</span></button>`,
    on: id === trend.period,
    click: () => { trend.period = id; render(); fadeList(); },
  })));

  const totals = new Map();
  for (const tool of state.tools) totals.set(shelfOf(tool), (totals.get(shelfOf(tool)) || 0) + 1);
  paintShelves((letter) => totals.get(letter) || 0, "");

  const sub = document.getElementById("sub");
  const showing = document.getElementById("showing");
  const list = document.getElementById("list");
  list.replaceChildren();
  showing.replaceChildren();
  if (!trend.data) {
    sub.textContent = trend.error || "Getting today's lists from GitHub…";
    if (!trend.error) loadTrending();
    return;
  }
  const rows = trendRows();
  sub.textContent = trendingView.subLine(trend.data, rows, state.tools);
  const what = (TREND_PERIODS.find((item) => item[0] === trend.period) || TREND_PERIODS[0])[2];
  showing.append(el(`<b>${what}</b>`), document.createTextNode(trend.scope === "ai" ? " · AI and agent tools only" : " · every kind of repo"));
  if (!rows.length) {
    list.append(el(`<p class="showing">GitHub gave no repos for this list today.</p>`));
    return;
  }
  const max = Math.max(...rows.map((row) => (row.gained != null ? row.gained : row.stars) || 0), 1);
  const items = el(`<div class="items"></div>`);
  items.innerHTML = rows.map((row, index) => trendingView.rowHtml(row, index, max, trend.period, trendingView.status(row, state.tools))).join("");
  list.append(items);
  list.append(el(`<p class="tnote">GitHub's lists are not checked. A repo you add goes on your own shelf, marked Not checked, and your agent is told so.</p>`));
  list.scrollTop = 0;
}

// E6: a view fades in, all parts together, when the person switches views.
let shownView = "";
function render() {
  const switched = !!shownView && shownView !== state.view;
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
  if (state.view === "trending") {
    renderTrending();
    return;
  }
  document.getElementById("title").textContent = "GitHub Tools";
  document.getElementById("folds").hidden = false;
  document.getElementById("scope").hidden = true;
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
      render();
      fadeList();
    },
  }));
  for (const [id, label] of COST_CHIPS) {
    const count = id ? state.tools.filter((tool) => entryMatchesCost(tool, id)).length : state.tools.length;
    const title = id === "free" ? ` title="Usable at no cost, including a free plan or free self-hosting"` : "";
    chipSpecs.push({
      html: `<button type="button" class="chip"${title}><span class="cl">${label}</span><span class="cn num">${count}</span></button>`,
      on: state.cost === id,
      click: () => {
        state.cost = id;
        writeUrl();
        render();
        fadeList();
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

let popTimer = null;
let returnScroll = 0;
let returnPlace = null;
let detailHistory = false;
let suppressPop = 0;

function row(tool) {
  const repo = tool.repo && tool.repo.includes("/") ? tool.repo : "";
  const article = el(`<article class="row"><span class="kt">${icon(tool.kind === "model" || tool.kind === "skill" ? "spark" : tool.kind === "mcp" ? "plug" : tool.kind === "tool" || tool.kind === "library" ? "code" : "monitor")}</span><div class="rb"><h2>${escapeHtml(tool.name)}</h2><p>${escapeHtml(tool.summary || "")}</p></div><div class="rt">${costTag(tool)}<span class="tag">${escapeHtml(face(tool.kind))}</span><span class="tag">${escapeHtml(effect(tool.kind))}</span>${statusTag(tool)}</div>${(() => { const link = toolLink(tool); return link ? `<a class="repo" href="${escapeHtml(link.href)}">${escapeHtml(link.label)} ${icon("out")}</a>` : `<span class="repo">No public repo</span>`; })()}</article>`);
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
    if (event.target.closest("a")) return;
    const point = { x: event.clientX, y: event.clientY };
    clearTimeout(popTimer);
    popTimer = setTimeout(() => openPopover(tool, point.x, point.y), 280);
  });
  article.addEventListener("dblclick", (event) => {
    if (event.target.closest("a")) return;
    clearTimeout(popTimer);
    closePopover();
    openDetail(tool);
  });
  return article;
}

function closePopover() {
  const pop = document.getElementById("popover");
  pop.hidden = true;
}

function openPopover(tool, x, y) {
  const pop = document.getElementById("popover");
  const wasOpen = !pop.hidden;
  const link = toolLink(tool);
  pop.innerHTML = `<h2>${escapeHtml(tool.name)}</h2><div class="tags">${costTag(tool)}<span class="tag">${escapeHtml(face(tool.kind))}</span><span class="tag">${escapeHtml(effect(tool.kind))}</span>${statusTag(tool)}</div><p class="pop-how"><strong>How it's used.</strong> ${escapeHtml(tool.how_used || "")}</p><p class="pop-links">${link ? `<a href="${escapeHtml(link.href)}">${escapeHtml(link.label)}</a> · ` : ""}<a href="#" id="open-full">Open full page</a></p><p class="pop-body">${escapeHtml(tool.description || tool.summary || "")}</p>`;
  pop.hidden = false;
  const pad = 12;
  const width = pop.offsetWidth;
  const height = pop.offsetHeight;
  let left = x + 14;
  let top = y + 14;
  if (left + width > window.innerWidth - pad) left = window.innerWidth - width - pad;
  if (top + height > window.innerHeight - pad) top = y - height - 14;
  if (left < pad) left = pad;
  if (top < pad) top = pad;
  pop.style.left = `${left}px`;
  pop.style.top = `${top}px`;
  // E8: the card grows from the clicked spot; a card opened while one shows appears at once.
  if (!wasOpen && pointerStarted()) {
    pop.style.transformOrigin = `${Math.round(x - left)}px ${Math.round(y - top)}px`;
    pop.animate(motion.cardIn(reduceMotion()), { duration: 150, easing: motion.EASE_OUT });
  }
  pop.querySelector("#open-full").addEventListener("click", (event) => {
    event.preventDefault();
    closePopover();
    openDetail(tool);
  });
}

function sameShelves(left, right) {
  if (left.size !== right.size) return false;
  for (const letter of left) if (!right.has(letter)) return false;
  return true;
}

function openDetail(tool) {
  const list = document.getElementById("list");
  const view = document.getElementById("detail");
  if (view.hidden) {
    returnScroll = list ? list.scrollTop : 0;
    returnPlace = {
      cat: state.cat,
      q: state.q,
      cost: state.cost,
      allShut: state.allShut,
      shut: new Set(state.shut),
      active: state.active,
    };
    if (!detailHistory) {
      history.pushState({ toolshelfDetail: 1 }, "");
      detailHistory = true;
    }
  }
  const link = toolLink(tool);
  const cards = (items) => (items || []).map((line) => `<article class="mini">${escapeHtml(line)}</article>`).join("");
  const pairs = (tool.pairs_with || []).map((name) => `<button type="button" class="pair" data-tool="${escapeHtml(name)}">${escapeHtml(name)}</button>`).join("");
  const partial = tool.content_status === "partial" ? `<p class="partial">Partial: the repo page could not be read for this pass, so this stays with the description already on file.</p>` : "";
  view.innerHTML = `<button type="button" class="detail-back" id="detail-back" data-tauri-drag-region="false">Back</button><h2>${escapeHtml(tool.name)}</h2><p class="repo-line">${link ? `<a href="${escapeHtml(link.href)}">${escapeHtml(link.label)}</a>` : "No public repo"}</p><div class="tags">${costTag(tool)}<span class="tag">${escapeHtml(face(tool.kind))}</span><span class="tag">${escapeHtml(effect(tool.kind))}</span>${statusTag(tool)}</div><p class="pop-how">${escapeHtml(tool.cost_note || "")}</p><h3>What it is</h3><p>${escapeHtml(tool.details || tool.description || tool.summary || "")}</p><h3>Highlighted use cases</h3><div class="cards">${cards(tool.use_cases)}</div><h3>What you could build with it</h3><div class="cards">${cards(tool.build_ideas)}</div><h3>Works well with</h3><div>${pairs || "<p>No paired tools were listed.</p>"}</div>${partial}`;
  view.hidden = false;
  view.scrollTop = 0;
}

function restoreList() {
  const place = returnPlace;
  returnPlace = null;
  if (place) {
    const same = state.cat === place.cat && state.q === place.q && state.cost === place.cost && state.allShut === place.allShut && state.active === place.active && sameShelves(state.shut, place.shut);
    state.cat = place.cat;
    state.q = place.q;
    state.cost = place.cost || "";
    state.allShut = place.allShut;
    state.shut = new Set(place.shut);
    state.active = place.active;
    const input = document.getElementById("q");
    if (input && input.value !== state.q) input.value = state.q;
    if (!same) render();
  }
  const list = document.getElementById("list");
  if (list) list.scrollTop = returnScroll;
}

function closeDetail() {
  const view = document.getElementById("detail");
  if (!view || view.hidden) return;
  view.hidden = true;
  restoreList();
  if (detailHistory) {
    detailHistory = false;
    suppressPop += 1;
    history.back();
  }
}

function escapeHtml(value) {
  return String(value).replace(/[&<>"']/g, (char) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[char]));
}

function setAll(shut) {
  state.allShut = shut;
  state.shut = new Set();
  document.getElementById("fold-all").classList.toggle("on", shut);
  document.getElementById("open-all").classList.toggle("on", !shut);
  writeUrl();
  render();
}

// R6: the empty search box shows three example jobs once per app launch, then rests.
let examplesOn = false;
let examplesRun = 0;
let examplesTimer = null;
function stopExamples() {
  examplesRun += 1;
  clearTimeout(examplesTimer);
  if (!examplesOn) return;
  examplesOn = false;
  const ph = document.querySelector(".search .ph");
  ph.getAnimations().forEach((item) => item.cancel());
  ph.classList.remove("show");
  ph.textContent = "";
  document.getElementById("q").placeholder = PLACEHOLDER;
}
async function swapExample(ph, html) {
  const reduce = reduceMotion();
  await ph.animate(motion.exampleOut(reduce), { duration: 140, easing: "ease", fill: "forwards" }).finished;
  ph.innerHTML = html;
  ph.animate(motion.exampleIn(reduce), { duration: 240, easing: motion.EASE_OUT, fill: "forwards" });
}
async function playExamples(firstDelay) {
  const input = document.getElementById("q");
  const ph = document.querySelector(".search .ph");
  const run = ++examplesRun;
  const pause = (ms) => new Promise((done) => { examplesTimer = setTimeout(done, ms); });
  await pause(firstDelay);
  if (run !== examplesRun || input.value || document.activeElement === input) return;
  examplesOn = true;
  ph.textContent = input.placeholder;
  input.placeholder = "";
  ph.classList.add("show");
  try {
    for (const job of motion.EXAMPLES) {
      await swapExample(ph, `<b>Try:</b> ${escapeHtml(job)}`);
      if (run !== examplesRun) return;
      await pause(2600);
      if (run !== examplesRun) return;
    }
    await swapExample(ph, escapeHtml(PLACEHOLDER));
    await pause(300);
  } catch (err) {
    return; // stopped part way (a click or a key in the box)
  }
  if (run === examplesRun) stopExamples();
}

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
  const copyText = async (text) => {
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
  };
  const wireCopy = (id, text) => {
    const button = document.getElementById(id);
    const label = button.textContent;
    button.addEventListener("click", async () => {
      const ok = await copyText(text);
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
    const ok = await copyText(text);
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
    if (state.view === "trending") state.view = "shelf";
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
