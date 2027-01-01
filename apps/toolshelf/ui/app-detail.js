// The hover popover and the full detail panel.

let popTimer = null;
let returnScroll = 0;
let returnPlace = null;
let detailHistory = false;
let suppressPop = 0;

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
  const needs = (tool.use_when || []).map((line) => `<span class="tag">${escapeHtml(line)}</span>`).join("");
  const partial = tool.content_status === "partial" ? `<p class="partial">Partial: the repo page could not be read for this pass, so this stays with the description already on file.</p>` : "";
  view.innerHTML = `<button type="button" class="detail-back" id="detail-back" data-tauri-drag-region="false">Back</button><h2>${escapeHtml(tool.name)}</h2><p class="repo-line">${link ? `<a href="${escapeHtml(link.href)}">${escapeHtml(link.label)}</a>` : "No public repo"}</p><div class="tags">${costTag(tool)}<span class="tag">${escapeHtml(face(tool.kind))}</span><span class="tag">${escapeHtml(effect(tool.kind))}</span>${statusTag(tool)}</div><p class="pop-how">${escapeHtml(tool.cost_note || "")}</p>${window.__TAURI_INTERNALS__ ? `<div class="kdetail">${pickSplit(tool)}</div>` : ""}${tool.mine && tool.local_path ? `<p class="pop-how">Your copy is in <span class="mono">${escapeHtml(tool.local_path)}</span>. It stays on this computer.</p>` : ""}<h3>What it is</h3><p>${escapeHtml(tool.details || tool.description || tool.summary || "")}</p>${needs ? `<h3>Used when you would say</h3><div class="tags">${needs}</div>` : ""}<h3>Highlighted use cases</h3><div class="cards">${cards(tool.use_cases)}</div><h3>What you could build with it</h3><div class="cards">${cards(tool.build_ideas)}</div><h3>Works well with</h3><div>${pairs || "<p>No paired tools were listed.</p>"}</div>${partial}`;
  view.hidden = false;
  view.scrollTop = 0;
}

function restoreList() {
  const place = returnPlace;
  const scroll = returnScroll;
  returnPlace = null;
  let drawn = Promise.resolve();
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
    if (!same) drawn = render();
  }
  drawn.then(() => {
    const list = document.getElementById("list");
    if (list) list.scrollTop = scroll;
  });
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
