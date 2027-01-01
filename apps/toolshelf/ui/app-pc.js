// The On this PC page: look for shelf tools on this computer, let the person
// confirm them, and save the answer to their own file.

const PC_LAYOUT = "toolshelf-pc-layout";
state.pc = { scan: null, edits: new Map(), skipped: new Set(), error: "", loading: false, saving: false };

async function pcLook() {
  const pc = state.pc;
  if (pc.loading) return;
  pc.error = "";
  pc.loading = true;
  render();
  try {
    if (!window.__TAURI_INTERNALS__) throw new Error("This page works in the Tool Shelf app.");
    pc.scan = await tauri("pc_scan");
  } catch (err) {
    pc.error = `The scan did not finish: ${String((err && err.message) || err)}`;
  }
  pc.loading = false;
  render();
}

const pcContext = {
  summary: (name) => (toolNamed(name) || {}).summary || "",
  icon: (name) => icon(kindIcon((toolNamed(name) || {}).kind)),
};

function renderPc() {
  const pc = state.pc;
  const layout = pcView.layout(remembered(PC_LAYOUT));
  const before = document.getElementById("list");
  const top = before.querySelector(".pc") ? before.scrollTop : 0;
  const held = document.activeElement && document.activeElement.closest("[data-pc]");
  const list = plainView("On this PC", "Tick what you have, and every plan can tell what you already own.", "Stays on this computer.");
  document.getElementById("pc-tools").hidden = false;
  document.getElementById("pc-again").disabled = pc.loading || pc.saving;
  document.querySelectorAll("#pc-layout button").forEach((button) => {
    const on = button.dataset.layout === layout;
    button.classList.toggle("on", on);
    button.setAttribute("aria-pressed", String(on));
  });
  if (!pc.scan && !pc.error && !pc.loading) {
    pcLook();
    return;
  }
  const box = el(`<div class="pc"></div>`);
  if (pc.error) box.append(el(`<p class="kresult" data-status="error">${kitView.esc(pc.error)}</p>`));
  if (pc.loading) box.append(el(`<p class="kresult" role="status">Looking for your tools…</p>`));
  const bar = document.getElementById("pc-bar");
  bar.hidden = !pc.scan || pc.loading;
  if (!bar.hidden) {
    box.insertAdjacentHTML("beforeend", layout === "one" ? pcView.oneHtml(pc.scan, pc.edits, pc.skipped) : pcView.listHtml(pc.scan, pc.edits, pcContext));
    bar.innerHTML = pcView.barHtml(pc.scan, pc.edits, pc.saving);
  }
  list.append(box);
  list.scrollTop = top;
  // A redraw must not lose the keyboard's place.
  if (held) {
    const same = [...document.querySelectorAll("[data-pc]")].find((node) => node.dataset.pc === held.dataset.pc && node.dataset.name === held.dataset.name);
    const next = same || list.querySelector(".pc-q button");
    if (next) next.focus({ preventScroll: true });
  }
}

async function pcSave() {
  const pc = state.pc;
  pc.saving = true;
  render();
  try {
    state.tools = await tauri("pc_save", pcView.answers(pc.scan, pc.edits));
    pc.edits = new Map();
    pc.scan = await tauri("pc_scan");
    toast("Saved. These tools now say On your PC.");
  } catch (err) {
    toast(`Not saved: ${String(err)}`, [], true);
  }
  pc.saving = false;
  render();
}

function pcAct(act, name) {
  const pc = state.pc;
  if (pc.saving) return;
  if (act === "save") return pcSave();
  if (act === "suggest") return invoke("open_repo", { repo: pcView.suggestUrl(name) });
  if (act === "skip") pc.skipped.add(name);
  if (act === "yes" || act === "no") pc.edits.set(name, act === "yes");
  render();
}

document.querySelector(".main").addEventListener("click", (event) => {
  const button = event.target.closest("button[data-pc]");
  if (button) pcAct(button.dataset.pc, button.dataset.name);
});
document.getElementById("list").addEventListener("change", (event) => {
  const box = event.target.closest('input[data-pc="tick"]');
  if (!box) return;
  state.pc.edits.set(box.dataset.name, box.checked);
  render();
});
document.getElementById("pc-layout").addEventListener("click", (event) => {
  const button = event.target.closest("[data-layout]");
  if (!button) return;
  rememberAs(PC_LAYOUT, button.dataset.layout);
  document.getElementById("list").scrollTop = 0;
  render();
});
document.getElementById("pc-again").addEventListener("click", () => {
  state.pc.skipped = new Set();
  pcLook();
});
