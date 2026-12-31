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

// Copies text to the clipboard. The window's own clipboard fails whenever the
// window is not focused, so Rust copies it when that happens. If both fail the
// caller shows the text for copying by hand (copyWithFallback).
async function webCopy(text) {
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
}

async function rustCopy(text) {
  if (!window.__TAURI_INTERNALS__) return false;
  try {
    await window.__TAURI_INTERNALS__.invoke("clipboard_write", { text });
    return true;
  } catch (err) {
    console.error(err);
    return false;
  }
}

async function copyText(text) {
  return (await webCopy(text)) || (await rustCopy(text));
}

function closeCopyBox() {
  const box = document.getElementById("copy-box");
  if (!box || box.hidden) return false;
  box.hidden = true;
  box.replaceChildren();
  return true;
}

// Shows the text in a box to select and copy by hand.
function showCopyBox(text) {
  const box = document.getElementById("copy-box");
  box.innerHTML = kitView.copyBoxHtml(text);
  box.hidden = false;
  const area = box.querySelector("textarea");
  area.focus();
  area.select();
  box.querySelector("[data-copybox='close']").addEventListener("click", closeCopyBox);
  box.onclick = (event) => { if (event.target === box) closeCopyBox(); };
}

async function copyWithFallback(text) {
  const ok = await copyText(text);
  if (!ok) showCopyBox(text);
  return ok;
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
  wirePage();
  if (!window.__TAURI_INTERNALS__) return;
  loadPicks();
  await refreshList();
  setInterval(refreshList, 24 * 60 * 60 * 1000);
}

// Look for a newer list on GitHub. Quiet unless the list changed.
async function refreshList() {
  try {
    const check = await window.__TAURI_INTERNALS__.invoke("refresh_tools");
    const note = document.getElementById("list-note");
    const day = check.as_of ? new Date(check.as_of * 1000).toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric" }) : "";
    note.textContent = check.note || (day ? `List as of ${day}` : "Built-in list");
    note.classList.toggle("fresh", !!check.note);
    if (check.tools) {
      state.tools = check.tools;
      await loadUnusable();
      render();
    }
  } catch (err) {
    console.error(err);
  }
}

function wirePage() {
  document.querySelectorAll("[data-icon]").forEach((button) => button.prepend(el(icon(button.dataset.icon))));
  // The same button opens its page and goes back to the shelf.
  for (const view of ["mcp", "agents"]) {
    document.getElementById(`open-${view}`).addEventListener("click", () => goView(state.view === view ? "shelf" : view));
  }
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
    if (state.view !== "shelf") state.view = "shelf";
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
      if (
        closePickMenu()
        || closeAddToolPanel()
        || closeStackLaunchPanel()
        || closeCopyBox()
        || closeKitPanel()
      ) return;
      if (!document.getElementById("detail").hidden) {
        closeDetail();
        return;
      }
      if (ticks.on) setTicking(false);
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
