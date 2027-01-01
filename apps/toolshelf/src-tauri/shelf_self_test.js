(async () => {
  if (window.__shelfTestRan) return;
  window.__shelfTestRan = true;
  const scriptErrors = [];
  window.addEventListener("error", (event) => scriptErrors.push(String(event.message || event.error)));
  window.addEventListener("unhandledrejection", (event) => scriptErrors.push(String(event.reason)));
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const report = (ok, detail) => {
    const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    if (invoke) invoke("shelf_self_test_result", { ok: ok, detail: detail });
  };
  const rust = (cmd, args) => window.__TAURI_INTERNALS__.invoke(cmd, args || {});
  let savedClipboard = null;
  let clipboardSaved = false;
  try {
    // What the clipboard held, so the test can put it back at the end.
    savedClipboard = await rust("clipboard_read");
    clipboardSaved = true;
    for (let i = 0; i < 800 && !document.querySelector("#shelves li"); i += 1) await wait(10);
    const listReadyMs = Math.round(performance.now());
    const finance = () => document.querySelector('#shelves li[data-shelf="F"]');
    const list = document.getElementById("list");
    if (!finance() || !list) throw new Error("shelf list did not render");
    finance().click();
    await wait(700);
    const section = document.getElementById("shelf-F");
    const gap = Math.abs(section.getBoundingClientRect().top - list.getBoundingClientRect().top);
    const first = {
      near: gap < 48,
      here: finance().classList.contains("here"),
      open: section && !section.classList.contains("folded"),
      moved: list.scrollTop > 40,
      gap: Math.round(gap),
      scroll: Math.round(list.scrollTop),
    };
    const chip = [...document.querySelectorAll(".chip")].find((button) => button.textContent.includes("3D"));
    chip.click();
    await wait(80);
    finance().click();
    await wait(700);
    const after = document.getElementById("shelf-F");
    const cleared = !location.hash.includes("cat=");
    const shown = !!(after && !after.classList.contains("folded") && finance().classList.contains("here"));
    const scrollBefore = Math.round(list.scrollTop);
    const hashBefore = location.hash;
    const row = document.querySelector("#shelf-F .row");
    row.dispatchEvent(new MouseEvent("dblclick", { bubbles: true, cancelable: true }));
    await wait(200);
    const back = document.getElementById("detail-back");
    const rect = back.getBoundingClientRect();
    const hit = document.elementFromPoint(rect.left + rect.width / 2, rect.top + rect.height / 2);
    const hitOk = !!(hit && hit.closest && hit.closest("#detail-back"));
    if (hitOk) hit.closest("#detail-back").click();
    else if (back) back.click();
    await wait(200);
    const backResult = {
      hit: hitOk,
      detailHidden: document.getElementById("detail").hidden,
      listVisible: document.getElementById("list").getBoundingClientRect().height > 40,
      scroll: Math.round(list.scrollTop),
      scrollBefore: scrollBefore,
      hash: location.hash,
      hashBefore: hashBefore,
    };
    const backOk = backResult.hit && backResult.detailHidden && backResult.listVisible && Math.abs(backResult.scroll - scrollBefore) < 4 && backResult.hash === hashBefore;
    // The Rust clipboard path, without a focused window: the window's own copy is made to
    // fail (as it does when the window is not in front), copyText must fall back to Rust,
    // and the text is read back through a second command.
    const marker = `toolshelf self-test ${Date.now()}`;
    const realWebCopy = window.webCopy;
    window.webCopy = async () => false;
    const viaRust = await window.copyText(marker);
    window.webCopy = realWebCopy;
    const readBack = await rust("clipboard_read");
    const rustClip = { copied: viaRust, readBack: readBack === marker };
    // If everything fails the text is shown in a box to copy by hand.
    const handText = "Add the skill \"x\" <b>here</b>";
    showCopyBox(handText);
    const handBox = {
      shown: !document.getElementById("copy-box").hidden,
      text: (document.querySelector("#copy-box textarea") || {}).value === handText,
    };
    closeCopyBox();
    handBox.closed = document.getElementById("copy-box").hidden;
    // The prompts and the config are on the MCP page, one button away.
    document.getElementById("open-mcp").click();
    await wait(200);
    // Text and symbols fit inside every button on the page in view.
    const cut = [];
    const lookForCut = () => document.querySelectorAll(".kb, .mode").forEach((button) => {
      if (button.offsetWidth && (button.scrollHeight > button.clientHeight + 1 || button.scrollWidth > button.clientWidth + 1)) cut.push(button.textContent.trim() || button.id);
    });
    lookForCut();
    const copyIds = ["copy-mcp", "copy-setup", "copy-use"];
    const copyState = {};
    for (const id of copyIds) {
      const b = document.getElementById(id);
      copyState[id] = { present: !!b, shown: !!b && b.getBoundingClientRect().width > 20 };
    }
    for (const id of ["copy-setup", "copy-use"]) {
      const b = document.getElementById(id);
      if (b) { b.click(); await wait(400); copyState[id].copied = b.dataset.copied || ""; }
    }
    closeCopyBox();
    // Agent configuration opens, and "Add agent" gives a form to fill in. Nothing is saved.
    document.getElementById("open-agents").click();
    for (let i = 0; i < 40 && !document.querySelector('#list [data-ag="add"]'); i += 1) await wait(100);
    const addAgent = document.querySelector('#list [data-ag="add"]');
    if (addAgent) addAgent.click();
    await wait(200);
    lookForCut();
    const agentsOk = !!document.querySelector("#list #ag-launcher") && document.getElementById("title").textContent === "Agent configuration";
    // No button on the top bar is narrower than what is in it, or on top of the next.
    const bar = [...document.querySelectorAll(".title .mode")].map((button) => button.getBoundingClientRect());
    const barOk = bar.every((box, i) => box.width >= 28 && (!i || box.left >= bar[i - 1].right))
      && [...document.querySelectorAll(".title .mode")].every((button) => button.scrollWidth <= button.clientWidth + 1);
    const copyOk = copyIds.every((id) => copyState[id].present && copyState[id].shown)
      && copyState["copy-setup"].copied === "yes" && copyState["copy-use"].copied === "yes"
      && rustClip.copied && rustClip.readBack && handBox.shown && handBox.text && handBox.closed;
    // My skills and Project kit open and draw without a script error.
    const waitFor = async (test, ms) => {
      for (let i = 0; i < ms / 100 && !test(); i += 1) await wait(100);
      return !!test();
    };
    const yoursItem = (view) => document.querySelector(`#yours li[data-view="${view}"]`);
    const ownTotal = Number((yoursItem("myskills").querySelector(".sc") || {}).textContent || 0);
    yoursItem("myskills").click();
    const mineDrew = await waitFor(() => document.querySelector("#list .kit"), 8000);
    const mineRows = document.querySelectorAll("#list .kit .row:not(.krow)").length;
    const mineYours = document.querySelectorAll("#list .kit .row:not(.krow) .tag.yours").length;
    const mine = {
      drew: mineDrew,
      title: document.getElementById("title").textContent,
      here: yoursItem("myskills").classList.contains("here"),
      folders: [...document.querySelectorAll("#list .kit .krow")].filter((row) => !row.querySelector('[data-kit="use-folder"]')).length,
      suggested: document.querySelectorAll('#list .kit [data-kit="use-folder"]').length,
      empty: !!document.querySelector('#list .kit [data-kit="add-folder"]'),
      rescan: !!document.querySelector('#list .kit [data-kit="rescan"]'),
      rows: mineRows,
      yours: mineYours,
      total: ownTotal,
    };
    const mineOk = mine.drew && mine.title === "My skills" && mine.here && mine.empty
      && (ownTotal === 0 ? mine.folders === 0 && mine.rows === 0 : mine.rescan && mine.rows === ownTotal && mine.yours === ownTotal);
    yoursItem("kit").click();
    const kitDrew = await waitFor(() => document.querySelector("#list .kit #kit-project"), 8000);
    const kitView = {
      drew: kitDrew,
      title: document.getElementById("title").textContent,
      here: yoursItem("kit").classList.contains("here"),
      agents: [...document.querySelectorAll("#kit-agent option")].map((option) => option.textContent),
    };
    const kitOk = kitView.drew && kitView.title === "Project kit" && kitView.here
      && kitView.agents.join(",") === "Claude Code,Codex,Cursor";
    // On this PC scans, draws both layouts, and a tick reaches the bar. Nothing is saved.
    yoursItem("pc").click();
    const pcDrew = await waitFor(() => !document.getElementById("pc-bar").hidden, 20000);
    const press = async (sel) => { const b = document.querySelector(sel); if (b) b.click(); await wait(150); return !!b; };
    const layoutBefore = localStorage.getItem("toolshelf-pc-layout");
    await press('#pc-layout [data-layout="list"]');
    const barCount = () => Number(document.querySelector("#pc-bar b").textContent.split(" ")[0]);
    const pc = { drew: pcDrew, title: document.getElementById("title").textContent, found: state.pc.scan ? state.pc.scan.found.length : -1, rows: document.querySelectorAll("#list .pc-row, #list .pc-ask").length };
    const countBefore = barCount();
    const ticked = await press("#list .pc-box:checked");
    pc.tick = ticked ? barCount() === countBefore - 1 : pc.found === 0 || countBefore === 0;
    state.pc.edits.clear();
    lookForCut();
    await press('#pc-layout [data-layout="one"]');
    pc.one = pc.found === 0 || !!document.querySelector("#list .pc-q");
    lookForCut();
    if (layoutBefore === null) localStorage.removeItem("toolshelf-pc-layout");
    else localStorage.setItem("toolshelf-pc-layout", layoutBefore);
    const pcOk = pc.drew && pc.title === "On this PC" && pc.rows === pc.found && pc.tick && pc.one;
    // The main list again: every tool has the split button, and its menu opens.
    finance().click();
    await waitFor(() => document.getElementById("title").textContent === "GitHub Tools", 3000);
    await wait(300);
    const rowButtons = {
      rows: document.querySelectorAll("#list .row").length,
      split: document.querySelectorAll("#list .row .split").length,
    };
    lookForCut();
    const more = document.querySelector('#list .row [data-pick="menu"]');
    if (more) more.click();
    const menu = document.getElementById("pick-menu");
    let panelOk = !menu.hidden && menu.querySelectorAll("button").length >= 3;
    window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
    panelOk = panelOk && menu.hidden;
    const rowsOk = rowButtons.rows > 0 && rowButtons.split === rowButtons.rows;
    const noErrors = scriptErrors.length === 0;
    const kit = { mine: mine, kit: kitView, pc: pc, rowButtons: rowButtons, panelOk: panelOk, agentsOk: agentsOk, barOk: barOk, cut: cut.slice(0, 8), bar: bar.map((box) => [box.left, box.right, box.width]), errors: scriptErrors };
    // Put the person's clipboard back (its text, or empty).
    if (clipboardSaved) await rust("clipboard_restore", { text: savedClipboard });
    const ok = mineOk && kitOk && pcOk && rowsOk && panelOk && agentsOk && barOk && cut.length === 0 && noErrors && copyOk && first.near && first.here && first.open && first.moved && cleared && shown && backOk;
    report(ok, JSON.stringify({ listReadyMs: listReadyMs, rustClip: rustClip, handBox: handBox, kit: kit, copy: copyState, first: first, cleared: cleared, shown: shown, hash: location.hash, back: backResult }));
  } catch (err) {
    if (clipboardSaved) { try { await rust("clipboard_restore", { text: savedClipboard }); } catch (e) { /* nothing to do */ } }
    report(false, String(err && err.stack || err));
  }
})();
