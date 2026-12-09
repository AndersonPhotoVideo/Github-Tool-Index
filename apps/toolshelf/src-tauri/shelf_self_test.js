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
    const ok = first.near && first.here && first.open && first.moved && cleared && shown;
    report(ok, JSON.stringify({ first: first, cleared: cleared, shown: shown, hash: location.hash }));
  } catch (err) {
    report(false, String(err && err.stack || err));
  }
})();
