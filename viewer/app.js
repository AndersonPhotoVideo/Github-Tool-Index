import { KIND_LABEL, filterEntries, groupEntries } from "./filter.js";
import { buildIndex, closeMatches } from "./vector.js";

const PATHS = {
  grid: `<rect x="4" y="4" width="6.5" height="6.5"/><rect x="13.5" y="4" width="6.5" height="6.5"/><rect x="4" y="13.5" width="6.5" height="6.5"/><rect x="13.5" y="13.5" width="6.5" height="6.5"/>`,
  cube: `<path d="M12 3.2 20 7.6v8.8L12 20.8 4 16.4V7.6L12 3.2z"/><path d="M12 12.2 20 7.6M12 12.2v8.6M12 12.2 4 7.6"/>`,
  camera: `<path d="M4 8.5h16v10H4z"/><path d="M9 8.5 10.4 6h3.2L15 8.5"/><circle cx="12" cy="13.2" r="2.4"/>`,
  sun: `<circle cx="12" cy="12" r="3.2"/><path d="M12 3.5v2.2M12 18.3v2.2M3.5 12h2.2M18.3 12h2.2M5.8 5.8l1.6 1.6M16.6 16.6l1.6 1.6M18.2 5.8l-1.6 1.6M7.4 16.6l-1.6 1.6"/>`,
  pen: `<path d="M4 20.2 8.1 19 19.2 7.9 16.1 4.8 5 15.9 4 20.2z"/><path d="M14.2 6.7 17.3 9.8"/>`,
  bookmark: `<path d="M7 3.8h10V20l-5-3.1L7 20V3.8z"/>`,
  nodes: `<circle cx="6" cy="12" r="2.2"/><circle cx="12" cy="6.5" r="2.2"/><circle cx="18" cy="14.5" r="2.2"/><path d="M8 11.2 10.2 8M13.6 8.2 16.2 12.8"/>`,
  chip: `<rect x="7" y="7" width="10" height="10"/><path d="M9 7V4.5M12 7V4.5M15 7V4.5M9 19.5V17M12 19.5V17M15 19.5V17M7 9H4.5M7 12H4.5M7 15H4.5M19.5 9H17M19.5 12H17M19.5 15H17"/>`,
  globe: `<circle cx="12" cy="12" r="8"/><path d="M4 12h16"/><path d="M12 4c2.4 2.3 3.6 4.8 3.6 8s-1.2 5.7-3.6 8c-2.4-2.3-3.6-4.8-3.6-8s1.2-5.7 3.6-8z"/>`,
  case: `<rect x="3.5" y="8" width="17" height="11"/><path d="M9 8V6.2h6V8"/>`,
  bubble: `<path d="M5 5.5h14v9H9.2L5 18.2V5.5z"/>`,
  coin: `<circle cx="12" cy="12" r="7.5"/><path d="M12 8.2v7.6"/>`,
  book: `<path d="M4.5 5h6.2A2.3 2.3 0 0 1 13 7.3V19H6.8A2.3 2.3 0 0 0 4.5 21.3V5z"/><path d="M19.5 5h-6.2A2.3 2.3 0 0 0 11 7.3V19h6.2a2.3 2.3 0 0 1 2.3 2.3V5z"/>`,
  monitor: `<rect x="3.5" y="4.5" width="17" height="11"/><path d="M8 19.5h8M12 15.5v4"/>`,
  lock: `<rect x="6.5" y="11" width="11" height="8.5"/><path d="M8.5 11V8.2a3.5 3.5 0 0 1 7 0V11"/>`,
  target: `<circle cx="12" cy="12" r="6.5"/><circle cx="12" cy="12" r="2"/><path d="M12 2.8v2.4M12 18.8v2.4M2.8 12h2.4M18.8 12h2.4"/>`,
  search: `<circle cx="11" cy="11" r="5.5"/><path d="M15.2 15.2 20 20"/>`,
  frames: `<rect x="3.5" y="6" width="7.5" height="12"/><rect x="13" y="6" width="7.5" height="12"/>`,
  film: `<rect x="4" y="5" width="16" height="14" rx="1"/><path d="M8 5v14M16 5v14M4 9h4M4 15h4M16 9h4M16 15h4"/>`,
  wave: `<path d="M3 13c1.6-3.2 3.2-3.2 4.8 0s3.2 3.2 4.8 0 3.2-3.2 4.8 0 3.2 3.2 4.8 0"/>`,
  stack: `<path d="M5 8h14M5 12h14M5 16h14"/>`,
  code: `<path d="M9 8 5 12l4 4M15 8l4 4-4 4"/>`,
  plug: `<path d="M9 7V4M15 7V4M7 7h10v5a5 5 0 0 1-10 0V7zM12 17v3"/>`,
};

const CLUSTERS = [
  { id: "make", label: "Making things" },
  { id: "ai", label: "AI helpers" },
  { id: "other", label: "Other tools" },
];

const HEADS = [
  [/deleted/i, "Repo was deleted"],
  [/archived/i, "Repo is archived"],
  [/dormant|inactive|unmaintained|defunct|limited long-term/i, "May be unmaintained"],
  [/proprietary/i, "No public code"],
  [/experimental/i, "Marked experimental"],
  [/duplicate/i, "May be a duplicate"],
];

const state = {
  entries: [],
  topics: [],
  byId: new Map(),
  cats: [],
  q: "",
  cost: "",
  allShut: false,
  pickerOpen: false,
  index: null,
};

const tilesEl = document.getElementById("tiles");
const pickedEl = document.getElementById("picked");
const toolsEl = document.getElementById("tools");
const showingEl = document.getElementById("showing");
const searchEl = document.getElementById("q");

function icon(name) {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("fill", "none");
  svg.setAttribute("stroke", "currentColor");
  svg.setAttribute("stroke-width", "1.75");
  svg.setAttribute("stroke-linecap", "round");
  svg.setAttribute("stroke-linejoin", "round");
  svg.classList.add("icon");
  svg.innerHTML = PATHS[name] || PATHS.grid;
  return svg;
}

function headsUp(note) {
  if (!note) return "";
  for (const [pattern, label] of HEADS) {
    if (pattern.test(note)) return label;
  }
  return "";
}

let writingUrl = false;

function urlQuery() {
  const hash = location.hash.startsWith("#") ? location.hash.slice(1) : "";
  // A double-clicked file cannot use ?query. The hash works in Chrome and Edge,
  // including when the folder path has spaces. The optional local server still uses ?query.
  if (location.protocol === "file:") return new URLSearchParams(hash);
  if (location.search.length > 1) return new URLSearchParams(location.search);
  return new URLSearchParams(hash);
}

function readUrl() {
  const params = urlQuery();
  const known = new Set(state.topics.map((topic) => topic.id));
  state.cats = (params.get("cat") || "")
    .split(",")
    .map((part) => part.trim())
    .filter((id) => known.has(id));
  state.q = params.get("q") || "";
  const cost = (params.get("cost") || "").toLowerCase();
  state.cost = ["free", "free_only", "freemium", "paid", "unknown"].includes(cost) ? cost : "";
  state.allShut = params.get("folded") === "1";
  searchEl.value = state.q;
}

function writeUrl() {
  if (writingUrl) return;
  const params = new URLSearchParams();
  if (state.cats.length) params.set("cat", state.cats.join(","));
  if (state.q.trim()) params.set("q", state.q.trim());
  if (state.cost) params.set("cost", state.cost);
  if (state.allShut) params.set("folded", "1");
  const next = params.toString();
  writingUrl = true;
  try {
    if (location.protocol === "file:") {
      const current = location.hash.startsWith("#") ? location.hash.slice(1) : "";
      if (new URLSearchParams(current).toString() === next) return;
      try {
        const url = new URL(location.href);
        url.search = "";
        url.hash = next;
        history.replaceState(null, "", url.href);
      } catch {
        location.hash = next;
      }
      return;
    }
    const path = `${location.pathname}${next ? `?${next}` : ""}`;
    history.replaceState(null, "", path);
  } catch {
    /* The address bar can stay as it is. The shelf itself still filters. */
  } finally {
    writingUrl = false;
  }
}

function matching(cats) {
  return filterEntries(state.entries, { cats, q: state.q, cost: state.cost });
}

function paintCost() {
  for (const button of document.querySelectorAll("#cost-filter button")) {
    const on = (button.dataset.cost || "") === state.cost;
    button.classList.toggle("button--solid", on);
    button.setAttribute("aria-pressed", on ? "true" : "false");
  }
}

function topicById(id) {
  return state.byId.get(id);
}

function topicButton(topic) {
  const count = matching([topic.id]).length;
  const pressed = state.cats.includes(topic.id);
  const button = document.createElement("button");
  button.type = "button";
  button.className = "tile";
  button.style.setProperty("--pigment", topic.pigment);
  button.setAttribute("aria-pressed", pressed ? "true" : "false");
  button.dataset.cat = topic.id;

  const text = document.createElement("span");
  text.className = "tile__text";
  const label = document.createElement("span");
  label.className = "tile__label";
  label.textContent = topic.label;
  const hint = document.createElement("span");
  hint.className = "tile__hint";
  hint.textContent = topic.hint;
  text.append(label, hint);

  const countEl = document.createElement("span");
  countEl.className = "tile__count";
  countEl.textContent = String(count);

  button.append(icon(topic.icon), text, countEl);
  button.addEventListener("click", () => toggleCat(topic.id));
  return button;
}

function renderTiles() {
  const showGrid = state.cats.length === 0 || state.pickerOpen;
  tilesEl.hidden = !showGrid;
  tilesEl.replaceChildren();
  if (!showGrid) return;

  for (const cluster of CLUSTERS) {
    const topics = state.topics.filter((topic) => topic.cluster === cluster.id);
    if (!topics.length) continue;
    const block = document.createElement("section");
    block.className = "cluster";
    const heading = document.createElement("h3");
    heading.className = "cluster__label";
    heading.textContent = cluster.label;
    const grid = document.createElement("div");
    grid.className = "tiles";
    grid.setAttribute("role", "group");
    grid.setAttribute("aria-label", cluster.label);
    for (const topic of topics) grid.append(topicButton(topic));
    block.append(heading, grid);
    tilesEl.append(block);
  }
}

function renderPicked() {
  pickedEl.replaceChildren();
  if (state.cats.length === 0) {
    pickedEl.hidden = true;
    return;
  }
  pickedEl.hidden = false;

  const lead = document.createElement("p");
  lead.className = "picked__lead";
  lead.textContent = state.cats.length === 1 ? "Showing only" : "Showing";
  pickedEl.append(lead);

  for (const id of state.cats) {
    const topic = topicById(id);
    const button = document.createElement("button");
    button.type = "button";
    button.className = "tile";
    button.style.setProperty("--pigment", topic.pigment);
    button.setAttribute("aria-pressed", "true");
    const label = document.createElement("span");
    label.className = "tile__label";
    label.textContent = topic.label;
    const remove = document.createElement("span");
    remove.className = "tile__hint";
    remove.textContent = "Tap to remove";
    const text = document.createElement("span");
    text.className = "tile__text";
    text.append(label, remove);
    button.append(icon(topic.icon), text);
    button.addEventListener("click", () => toggleCat(id));
    pickedEl.append(button);
  }

  const add = document.createElement("button");
  add.type = "button";
  add.className = "button";
  add.textContent = state.pickerOpen ? "Hide the other boxes" : "Add another box";
  add.addEventListener("click", () => {
    state.pickerOpen = !state.pickerOpen;
    render();
  });

  const clear = document.createElement("button");
  clear.type = "button";
  clear.className = "button button--solid";
  clear.textContent = "Show everything";
  clear.addEventListener("click", () => {
    state.cats = [];
    state.pickerOpen = false;
    render();
  });

  pickedEl.append(add, clear);
}

function renderTools() {
  const visible = matching(state.cats);
  const order = state.topics.map((topic) => topic.id);
  const groups = groupEntries(visible, state.cats, order);
  const nearHits = state.index
    ? closeMatches(state.index, {
        cats: state.cats,
        q: state.q,
        exclude: new Set(visible.map((entry) => entry.name)),
        limit: 6,
        minScore: 0.2,
      })
    : [];
  toolsEl.replaceChildren();

  const names = state.cats.map((id) => topicById(id).label);
  const exactLabel =
    state.cats.length === 0
      ? `${visible.length} tools`
      : names.length === 1
        ? `${visible.length} in ${names[0]}`
        : `${visible.length} in ${names.join(" and ")}`;
  showingEl.textContent = nearHits.length
    ? `${exactLabel}, plus ${nearHits.length} close`
    : exactLabel;

  if (groups.length === 0 && nearHits.length === 0) {
    const empty = document.createElement("p");
    empty.className = "empty";
    empty.textContent = state.q.trim()
      ? "Nothing matched. Try a shorter word, or tap Show everything."
      : "Nothing is in that box.";
    toolsEl.append(empty);
    return;
  }

  if (groups.length === 0) {
    const empty = document.createElement("p");
    empty.className = "empty";
    empty.textContent = "No tool uses those exact words. Close matches are below.";
    toolsEl.append(empty);
  }

  for (const group of groups) {
    const topic = topicById(group.id);
    const section = document.createElement("section");
    section.className = "section";
    section.dataset.cat = group.id;
    if (state.allShut) section.classList.add("is-shut");

    const toggle = document.createElement("button");
    toggle.type = "button";
    toggle.className = "section__toggle";
    toggle.setAttribute("aria-expanded", state.allShut ? "false" : "true");

    const name = document.createElement("span");
    name.className = "section__name";
    name.textContent = topic.label;

    const count = document.createElement("span");
    count.className = "section__count";
    count.textContent = String(group.items.length);

    const chevron = document.createElement("span");
    chevron.className = "section__chevron";
    chevron.setAttribute("aria-hidden", "true");
    toggle.append(icon(topic.icon), name, count, chevron);

    const body = document.createElement("div");
    body.className = "section__body";
    for (const entry of group.items) body.append(card(entry, group.id, topic));

    toggle.addEventListener("click", () => {
      const shut = section.classList.toggle("is-shut");
      toggle.setAttribute("aria-expanded", shut ? "false" : "true");
      const sections = [...toolsEl.querySelectorAll(".section")];
      state.allShut = sections.length > 0 && sections.every((node) => node.classList.contains("is-shut"));
      writeUrl();
    });

    section.append(toggle, body);
    toolsEl.append(section);
  }

  if (nearHits.length) toolsEl.append(closeSection(nearHits));
}

function closeSection(nearHits) {
  const section = document.createElement("section");
  section.className = "section";
  section.dataset.cat = "near";
  if (state.allShut) section.classList.add("is-shut");

  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "section__toggle";
  toggle.setAttribute("aria-expanded", state.allShut ? "false" : "true");

  const name = document.createElement("span");
  name.className = "section__name";
  name.textContent = "Close matches";

  const count = document.createElement("span");
  count.className = "section__count";
  count.textContent = String(nearHits.length);

  const chevron = document.createElement("span");
  chevron.className = "section__chevron";
  chevron.setAttribute("aria-hidden", "true");
  toggle.append(icon("search"), name, count, chevron);

  const body = document.createElement("div");
  body.className = "section__body";
  for (const hit of nearHits) {
    const homeId = hit.entry.topics[0];
    const home = topicById(homeId) || {
      id: homeId,
      label: homeId,
      pigment: "#1c1612",
      icon: "search",
    };
    body.append(card(hit.entry, homeId, home, true));
  }

  toggle.addEventListener("click", () => {
    const shut = section.classList.toggle("is-shut");
    toggle.setAttribute("aria-expanded", shut ? "false" : "true");
    const sections = [...toolsEl.querySelectorAll(".section")];
    state.allShut = sections.length > 0 && sections.every((node) => node.classList.contains("is-shut"));
    writeUrl();
  });

  section.append(toggle, body);
  return section;
}

function card(entry, groupId, topic, near = false) {
  const article = document.createElement("article");
  article.className = "card";
  article.dataset.name = entry.name;
  article.dataset.topics = entry.topics.join(" ");
  if (near) article.dataset.near = "1";
  article.style.setProperty("--pigment", topic.pigment);

  const top = document.createElement("div");
  top.className = "card__top";
  const kind = document.createElement("span");
  kind.className = "chip";
  kind.textContent = KIND_LABEL[entry.kind] || "Tool";
  top.append(kind);
  const cost = document.createElement("span");
  cost.className = "chip";
  const costName = { free: "Free", freemium: "Freemium", paid: "Paid", unknown: "Unknown" };
  cost.textContent = costName[String(entry.cost || "").toLowerCase()] || "Unknown";
  if (entry.cost_note) cost.title = entry.cost_note;
  top.append(cost);
  if (near) {
    const nearChip = document.createElement("span");
    nearChip.className = "chip";
    nearChip.textContent = "Close match";
    top.append(nearChip);
  }
  const warning = headsUp(entry.note);
  if (warning) {
    const warn = document.createElement("span");
    warn.className = "chip chip--warn";
    warn.textContent = warning;
    top.append(warn);
  }

  const name = document.createElement("h3");
  name.className = "card__name";
  name.textContent = entry.name;

  const summary = document.createElement("p");
  summary.className = "card__summary";
  summary.textContent = entry.summary || "";

  article.append(top, name, summary);

  const also = entry.topics
    .filter((id) => id !== groupId)
    .map((id) => topicById(id)?.label)
    .filter(Boolean);
  if (also.length) {
    const line = document.createElement("p");
    line.className = "card__also";
    line.textContent = `Also in ${also.join(", ")}`;
    article.append(line);
  }

  const direct = entry.link && /^https?:\/\//.test(entry.link) ? entry.link : "";
  const repo = entry.repo && entry.repo.includes("/") && !entry.repo.includes(" ") ? entry.repo : "";
  if (direct || repo) {
    const link = document.createElement("a");
    link.className = "card__link";
    link.href = direct || `https://github.com/${repo}`;
    link.target = "_blank";
    link.rel = "noopener noreferrer";
    link.textContent = direct ? direct.replace(/^https?:\/\//, "") : repo;
    article.append(link);
  } else {
    const quiet = document.createElement("p");
    quiet.className = "card__also";
    quiet.textContent = "No public repo";
    article.append(quiet);
  }

  const more = document.createElement("details");
  more.className = "more";
  const summaryNode = document.createElement("summary");
  summaryNode.textContent = "More about this";
  const how = document.createElement("p");
  how.textContent = entry.how_used || "";
  const description = document.createElement("p");
  description.textContent = entry.description || "";
  more.append(summaryNode, how, description);
  if (Array.isArray(entry.keywords) && entry.keywords.length) {
    const words = document.createElement("p");
    words.className = "meta";
    words.textContent = entry.keywords.join(" · ");
    more.append(words);
  }
  if (entry.note) {
    const note = document.createElement("p");
    note.className = "meta";
    note.textContent = entry.note;
    more.append(note);
  }
  article.append(more);
  return article;
}

function render() {
  document.body.dataset.filtered = state.cats.length || state.cost ? "1" : "0";
  paintCost();
  renderPicked();
  renderTiles();
  renderTools();
  writeUrl();
}

function toggleCat(id) {
  if (state.cats.includes(id)) {
    state.cats = state.cats.filter((cat) => cat !== id);
  } else {
    state.cats = [...state.cats, id];
  }
  if (state.cats.length === 0) state.pickerOpen = false;
  render();
}

function setAllShut(shut) {
  state.allShut = shut;
  for (const section of toolsEl.querySelectorAll(".section")) {
    section.classList.toggle("is-shut", shut);
    const toggle = section.querySelector(".section__toggle");
    if (toggle) toggle.setAttribute("aria-expanded", shut ? "false" : "true");
  }
  writeUrl();
}

document.getElementById("cost-filter").addEventListener("click", (event) => {
  const button = event.target.closest("button");
  if (!button) return;
  state.cost = button.dataset.cost || "";
  render();
});

document.getElementById("open-all").addEventListener("click", () => setAllShut(false));
document.getElementById("fold-all").addEventListener("click", () => setAllShut(true));
document.getElementById("copy-link").addEventListener("click", async () => {
  const button = document.getElementById("copy-link");
  try {
    await navigator.clipboard.writeText(location.href);
    button.textContent = "Link copied";
  } catch {
    button.textContent = "Copy the address bar";
  }
  setTimeout(() => {
    button.textContent = "Copy link";
  }, 1600);
});

document.getElementById("search-form").addEventListener("submit", (event) => {
  event.preventDefault();
});

searchEl.addEventListener("input", () => {
  state.q = searchEl.value;
  render();
});

window.addEventListener("popstate", () => {
  if (!state.topics.length) return;
  readUrl();
  render();
});

window.addEventListener("hashchange", () => {
  if (writingUrl || !state.topics.length) return;
  readUrl();
  render();
});

function entriesFromText(text) {
  return String(text)
    .replace(/^\uFEFF/, "")
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => JSON.parse(line));
}

async function boot() {
  try {
    const inlineEntries = window.SHELF_ENTRIES;
    const inlineTopics = window.SHELF_TOPICS;
    if (Array.isArray(inlineEntries) && Array.isArray(inlineTopics)) {
      state.topics = inlineTopics;
      state.entries = inlineEntries;
    } else {
      const [topicRes, toolRes] = await Promise.all([
        fetch("../design/topics.json"),
        fetch("../tools.jsonl"),
      ]);
      if (!topicRes.ok || !toolRes.ok) throw new Error("fetch failed");
      state.topics = await topicRes.json();
      state.entries = entriesFromText(await toolRes.text());
    }
    state.byId = new Map(state.topics.map((topic) => [topic.id, topic]));
    try {
      state.index = buildIndex(state.entries);
    } catch (error) {
      console.error(error);
      state.index = null;
    }
    readUrl();
    render();
  } catch (error) {
    console.error(error);
    showingEl.textContent = "The shelf did not load.";
    const message = document.createElement("div");
    message.className = "banner-error";
    message.textContent =
      "Double-click Tool Shelf.html in this folder. It opens in Chrome or Edge with no setup. The optional developer server is open-shelf.cmd on Windows, then http://localhost:8790/viewer/ . Do not use port 8765. That one belongs to Winston.";
    toolsEl.replaceChildren(message);
  }
}

boot();
