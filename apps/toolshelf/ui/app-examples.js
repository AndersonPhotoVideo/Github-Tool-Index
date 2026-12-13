// The rotating examples in the empty search box.

// R6: the empty search box shows three example jobs once per app launch, then rests.
let examplesOn = false;
let examplesRun = 0;
let examplesTimer = null;
function stopExamples() {
  examplesRun += 1;
  clearTimeout(examplesTimer);
  if (!examplesOn) return;
  examplesOn = false;
  const ph = document.querySelector(".search .ph");
  ph.getAnimations().forEach((item) => item.cancel());
  ph.classList.remove("show");
  ph.textContent = "";
  document.getElementById("q").placeholder = PLACEHOLDER;
}
async function swapExample(ph, html) {
  const reduce = reduceMotion();
  await ph.animate(motion.exampleOut(reduce), { duration: 140, easing: "ease", fill: "forwards" }).finished;
  ph.innerHTML = html;
  ph.animate(motion.exampleIn(reduce), { duration: 240, easing: motion.EASE_OUT, fill: "forwards" });
}
async function playExamples(firstDelay) {
  const input = document.getElementById("q");
  const ph = document.querySelector(".search .ph");
  const run = ++examplesRun;
  const pause = (ms) => new Promise((done) => { examplesTimer = setTimeout(done, ms); });
  await pause(firstDelay);
  if (run !== examplesRun || input.value || document.activeElement === input) return;
  examplesOn = true;
  ph.textContent = input.placeholder;
  input.placeholder = "";
  ph.classList.add("show");
  try {
    for (const job of motion.EXAMPLES) {
      await swapExample(ph, `<b>Try:</b> ${escapeHtml(job)}`);
      if (run !== examplesRun) return;
      await pause(2600);
      if (run !== examplesRun) return;
    }
    await swapExample(ph, escapeHtml(PLACEHOLDER));
    await pause(300);
  } catch (err) {
    return; // stopped part way (a click or a key in the box)
  }
  if (run === examplesRun) stopExamples();
}
