// The Trending on GitHub view: loading, actions, and drawing.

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
