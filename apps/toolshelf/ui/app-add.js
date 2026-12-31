// Part 1: "+ Add tool" modal — paste a GitHub repo, website, or saved post,
// auto-fetch metadata, optionally run local AI auto-fill, review, and save to
// personal my-tools.jsonl (marked unchecked).

(function () {
  const TOPICS = [
    "3d", "video", "pictures", "audio", "writing", "coding", "web", "agents",
    "skills", "connectors", "models", "data", "automation", "safety", "money",
    "games", "design", "research",
  ];
  const KINDS = ["tool", "app", "skill", "mcp", "model", "library"];
  const COSTS = ["unknown", "free", "freemium", "paid"];

  const esc = (s) => String(s || "").replace(/[&<>"']/g, (c) => (
    { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]
  ));

  const emptyDraft = () => ({
    name: "", repo: "", link: "", summary: "", description: "",
    how_used: "", keywords: [], kind: "tool", topic: "coding",
    cost: "unknown", source_note: "", category: "Added by you",
  });

  const modal = { raw: "", draft: emptyDraft(), status: "", statusKind: "", busy: false };

  function todayIso() {
    const d = new Date();
    return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  }

  function closeAddPanel() {
    const box = document.getElementById("add-panel");
    if (!box || box.hidden) return false;
    box.hidden = true;
    box.replaceChildren();
    return true;
  }

  function syncDraftFromDom(box) {
    const val = (id) => (box.querySelector(`#${id}`) || {}).value || "";
    modal.raw = val("add-raw");
    modal.draft = {
      ...modal.draft,
      name: val("add-name").trim(),
      repo: val("add-repo").trim(),
      link: val("add-link").trim(),
      summary: val("add-summary").trim(),
      description: val("add-desc").trim(),
      how_used: val("add-how").trim(),
      keywords: val("add-kw").split(",").map((k) => k.trim()).filter(Boolean),
      kind: val("add-kind") || "tool",
      topic: val("add-topic") || "coding",
      cost: val("add-cost") || "unknown",
    };
  }

  function paint() {
    const box = document.getElementById("add-panel");
    if (!box) return;
    const d = modal.draft;
    const opt = (list, sel) => list.map((x) => `<option value="${esc(x)}"${x === sel ? " selected" : ""}>${esc(x)}</option>`).join("");
    const statusCls = modal.statusKind === "err" ? "kp-status err" : modal.statusKind === "ok" ? "kp-status ok" : "kp-status";
    box.innerHTML = `<div class="kp-card wide" role="dialog" aria-label="Add tool to your shelf">
      <button type="button" class="kp-x" data-add="close" aria-label="Close">✕</button>
      <h2>Add a tool, repo, website, or saved post</h2>
      <p class="knote" style="margin-left:0">Saves to your personal <code>my-tools.jsonl</code> as <b>unchecked</b>. Nothing touches the shared list.</p>
      <label class="kp-l" for="add-raw">Paste a GitHub URL, owner/repo, website link, or saved post caption</label>
      <div class="kp-row">
        <textarea id="add-raw" class="kin" rows="2" placeholder="https://github.com/sakalond/StableGen or paste an IG/X post...">${esc(modal.raw)}</textarea>
      </div>
      <div class="kp-actions" style="margin-top:8px">
        <button type="button" class="kb" data-add="fetch"${modal.busy ? " disabled" : ""}>Fetch info</button>
        <button type="button" class="kb ai" data-add="ai"${modal.busy ? " disabled" : ""}>✦ Auto-fill with AI</button>
      </div>
      <div class="kp-grid">
        <div>
          <label class="kp-l" for="add-name">Name</label>
          <input id="add-name" class="kin" value="${esc(d.name)}" placeholder="Tool name" />
        </div>
        <div>
          <label class="kp-l" for="add-repo">GitHub repo (optional)</label>
          <input id="add-repo" class="kin" value="${esc(d.repo)}" placeholder="owner/repo" />
        </div>
      </div>
      <label class="kp-l" for="add-link">Link</label>
      <input id="add-link" class="kin" value="${esc(d.link)}" placeholder="https://..." />
      <div class="kp-grid3">
        <div>
          <label class="kp-l" for="add-topic">Topic</label>
          <select id="add-topic" class="kin">${opt(TOPICS, d.topic || "coding")}</select>
        </div>
        <div>
          <label class="kp-l" for="add-kind">Kind</label>
          <select id="add-kind" class="kin">${opt(KINDS, d.kind || "tool")}</select>
        </div>
        <div>
          <label class="kp-l" for="add-cost">Cost</label>
          <select id="add-cost" class="kin">${opt(COSTS, d.cost || "unknown")}</select>
        </div>
      </div>
      <label class="kp-l" for="add-summary">One-line summary</label>
      <input id="add-summary" class="kin" value="${esc(d.summary)}" placeholder="What it does in plain words" />
      <label class="kp-l" for="add-desc">Description / saved post notes</label>
      <textarea id="add-desc" class="kin" rows="2">${esc(d.description)}</textarea>
      <div class="kp-grid">
        <div>
          <label class="kp-l" for="add-kw">Keywords (comma-separated)</label>
          <input id="add-kw" class="kin" value="${esc((d.keywords || []).join(", "))}" placeholder="blender, 3d, rig, glb" />
        </div>
        <div>
          <label class="kp-l" for="add-how">How used</label>
          <input id="add-how" class="kin" value="${esc(d.how_used)}" placeholder="Open repo and follow README" />
        </div>
      </div>
      ${modal.status ? `<div class="${statusCls}">${esc(modal.status)}</div>` : ""}
      <div class="kp-actions">
        <button type="button" class="kb quiet" data-add="close">Cancel</button>
        <button type="button" class="kb" style="margin-left:auto;background:var(--amb);color:var(--on-amb)" data-add="save"${modal.busy ? " disabled" : ""}>Save to shelf</button>
      </div>
    </div>`;

    box.onclick = (event) => {
      if (event.target === box) closeAddPanel();
      const btn = event.target.closest("[data-add]");
      if (!btn) return;
      const act = btn.dataset.add;
      if (act === "close") return closeAddPanel();
      syncDraftFromDom(box);
      if (act === "fetch") return doFetch();
      if (act === "ai") return doAi();
      if (act === "save") return doSave();
    };
  }

  async function doFetch() {
    if (!modal.raw.trim()) {
      modal.status = "Paste a GitHub URL, website link, or saved post first.";
      modal.statusKind = "err";
      return paint();
    }
    if (!window.__TAURI_INTERNALS__) {
      modal.status = "Open the desktop app to fetch live links.";
      modal.statusKind = "err";
      return paint();
    }
    modal.busy = true;
    modal.status = "Fetching info…";
    modal.statusKind = "";
    paint();
    try {
      const fetched = await window.__TAURI_INTERNALS__.invoke("fetch_tool_link", { raw: modal.raw });
      modal.draft = { ...emptyDraft(), ...fetched };
      modal.status = "Fetched. Review or tweak any field, then click Save to shelf.";
      modal.statusKind = "ok";
    } catch (err) {
      modal.status = String(err);
      modal.statusKind = "err";
    }
    modal.busy = false;
    paint();
  }

  async function doAi() {
    if (!window.__TAURI_INTERNALS__) {
      modal.status = "Open the desktop app to use local AI auto-fill.";
      modal.statusKind = "err";
      return paint();
    }
    modal.busy = true;
    modal.status = "Asking your local AI (127.0.0.1:8080)…";
    modal.statusKind = "";
    paint();
    try {
      const filled = await window.__TAURI_INTERNALS__.invoke("autofill_tool_ai", {
        draft: modal.draft,
        rawInput: modal.raw || modal.draft.description || modal.draft.link,
        endpoint: null,
        model: null,
      });
      modal.draft = { ...modal.draft, ...filled };
      modal.status = "AI filled the fields. Double-check them before saving.";
      modal.statusKind = "ok";
    } catch (err) {
      modal.status = String(err);
      modal.statusKind = "err";
    }
    modal.busy = false;
    paint();
  }

  async function doSave() {
    if (!window.__TAURI_INTERNALS__) {
      modal.status = "Open the desktop app to save to my-tools.jsonl.";
      modal.statusKind = "err";
      return paint();
    }
    modal.busy = true;
    modal.status = "Saving…";
    modal.statusKind = "";
    paint();
    try {
      const updated = await window.__TAURI_INTERNALS__.invoke("save_manual_tool", {
        draft: modal.draft,
        today: todayIso(),
      });
      if (Array.isArray(updated) && updated.length) {
        state.tools = updated;
        if (typeof loadUnusable === "function") await loadUnusable();
        if (typeof render === "function") render();
      }
      modal.busy = false;
      closeAddPanel();
    } catch (err) {
      modal.busy = false;
      modal.status = String(err);
      modal.statusKind = "err";
      paint();
    }
  }

  function openAddTool() {
    modal.raw = "";
    modal.draft = emptyDraft();
    modal.status = "";
    modal.statusKind = "";
    modal.busy = false;
    const box = document.getElementById("add-panel");
    if (!box) return;
    box.hidden = false;
    paint();
    const input = box.querySelector("#add-raw");
    if (input) input.focus();
  }

  window.closeAddToolPanel = closeAddPanel;
  document.addEventListener("DOMContentLoaded", () => {
    const btn = document.getElementById("open-add-tool");
    if (btn) btn.addEventListener("click", openAddTool);
  });
})();
