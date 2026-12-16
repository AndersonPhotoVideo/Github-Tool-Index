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
    // The main list again: skill rows carry Send to Claude, and an own skill also Add to project.
    finance().click();
    await waitFor(() => document.getElementById("title").textContent === "GitHub Tools", 3000);
    await wait(300);
    const skillRow = document.querySelector("#list .row.kskill");
    const rowButtons = {
      skillRows: document.querySelectorAll("#list .row.kskill").length,
      send: document.querySelectorAll('#list .row.kskill [data-kit="send"]').length,
      add: document.querySelectorAll('#list .row.kskill [data-kit="add"]').length,
    };
    let panelOk = true;
    const addButton = document.querySelector('#list .row.kskill [data-kit="add"]');
    if (addButton) {
      addButton.click();
      panelOk = await waitFor(() => !document.getElementById("kit-panel").hidden && document.querySelector("#kp-agent"), 4000);
      panelOk = panelOk && document.querySelectorAll("#kp-agent option").length === 3 && !!document.querySelector('#kit-panel [data-kit="panel-add"]');
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape" }));
      await wait(100);
      panelOk = panelOk && document.getElementById("kit-panel").hidden;
    }
    const rowsOk = rowButtons.skillRows === 0 || (rowButtons.send === rowButtons.skillRows && (ownTotal > 0 || rowButtons.add === 0));
    const noErrors = scriptErrors.length === 0;
    const kit = { mine: mine, kit: kitView, rowButtons: rowButtons, panelOk: panelOk, errors: scriptErrors };
    // Put the person's clipboard back (its text, or empty).
    if (clipboardSaved) await rust("clipboard_restore", { text: savedClipboard });
    const ok = mineOk && kitOk && rowsOk && panelOk && noErrors && copyOk && first.near && first.here && first.open && first.moved && cleared && shown && backOk;
    report(ok, JSON.stringify({ listReadyMs: listReadyMs, rustClip: rustClip, handBox: handBox, kit: kit, copy: copyState, first: first, cleared: cleared, shown: shown, hash: location.hash, back: backResult }));
  } catch (err) {
    if (clipboardSaved) { try { await rust("clipboard_restore", { text: savedClipboard }); } catch (e) { /* nothing to do */ } }
    report(false, String(err && err.stack || err));
  }
})();
