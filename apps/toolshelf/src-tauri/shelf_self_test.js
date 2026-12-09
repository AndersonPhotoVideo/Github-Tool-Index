(async () => {
  if (window.__shelfTestRan) return;
  window.__shelfTestRan = true;
  const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const report = (ok, detail) => {
    const invoke = window.__TAURI_INTERNALS__ && window.__TAURI_INTERNALS__.invoke;
    if (invoke) invoke("shelf_self_test_result", { ok: ok, detail: detail });
  };
  try {
    for (let i = 0; i < 80 && !document.querySelector("#shelves li"); i += 1) await wait(100);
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
    const copyOk = copyIds.every((id) => copyState[id].present && copyState[id].shown);
    const ok = copyOk && first.near && first.here && first.open && first.moved && cleared && shown && backOk;
    report(ok, JSON.stringify({ copy: copyState, first: first, cleared: cleared, shown: shown, hash: location.hash, back: backResult }));
  } catch (err) {
    report(false, String(err && err.stack || err));
  }
})();
