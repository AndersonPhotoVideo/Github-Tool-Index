// Motion values and the small decisions behind them. Screen-only: no data
// logic lives here. Kept apart from app.js so it can be tested without a
// window (tests/motion.test.mjs). Timings match the approved preview
// (mockups/D-motion/demo.html).
(function (root) {
  const EASE_OUT = "cubic-bezier(0.23, 1, 0.32, 1)";
  const EASE_IN_OUT = "cubic-bezier(0.77, 0, 0.175, 1)";
  const FADE_IN = [{ opacity: 0 }, { opacity: 1 }];
  const FADE_OUT = [{ opacity: 1 }, { opacity: 0 }];

  // Only a pointer starts an animation. Ctrl K, typing and Enter never do.
  function animates(lastInput) { return lastInput === "pointer"; }

  // E6: the parts of a view rise 6 px and fade in together.
  function viewIn(reduce) { return reduce ? FADE_IN : [{ opacity: 0, transform: "translateY(6px)" }, { opacity: 1, transform: "none" }]; }
  function viewMs(reduce) { return reduce ? 150 : 200; }
  // E2: the list fades up from 35%. Opacity only, so reduced motion keeps it.
  function listFade() { return [{ opacity: 0.35 }, { opacity: 1 }]; }
  // E8: the tool card grows from the click point.
  function cardIn(reduce) { return reduce ? FADE_IN : [{ opacity: 0, transform: "scale(0.97)" }, { opacity: 1, transform: "none" }]; }
  // E7: a 2 px blur masks the label swap.
  function labelOut(reduce) { return reduce ? FADE_OUT : [{ opacity: 1, filter: "blur(0)" }, { opacity: 0, filter: "blur(2px)" }]; }
  function labelIn(reduce) { return reduce ? FADE_IN : [{ opacity: 0, filter: "blur(2px)" }, { opacity: 1, filter: "blur(0)" }]; }
  // R6: an example leaves upward and the next comes up from below.
  function exampleOut(reduce) { return reduce ? FADE_OUT : [{ opacity: 1, transform: "none" }, { opacity: 0, transform: "translateY(-8px)" }]; }
  function exampleIn(reduce) { return reduce ? FADE_IN : [{ opacity: 0, transform: "translateY(8px)" }, { opacity: 1, transform: "none" }]; }

  // E3: is this shelf folded? Fold all wins, otherwise the shelf's own switch.
  function folded(letter, allShut, shut) { return !!allShut || shut.has(letter); }

  // E4: where the sidebar marker sits. rows: [{ letter, top, height }].
  function markerAt(rows, letter) {
    const row = letter ? rows.find((item) => item.letter === letter) : null;
    return row ? { show: true, y: row.top, h: row.height } : { show: false };
  }

  // E7: the button's words, in order.
  const ADD_STEPS = ["Add to shelf", "✓ Added", "Remove"];

  // R6: three real example jobs, the same ones the router's docs use.
  const EXAMPLES = ["a web scraper that saves to a database", "remove the background from a photo", "red team my web app"];
  // True the first time in this app launch, false after. The app asks once
  // per page load with sessionStorage, so a reload inside one launch does not
  // replay them; a new launch starts a new session.
  function examplesDue(session) {
    try {
      if (session.getItem("toolshelf-examples")) return false;
      session.setItem("toolshelf-examples", "1");
    } catch (err) { /* no storage: this page load still shows them once */ }
    return true;
  }

  root.motion = {
    EASE_OUT: EASE_OUT,
    EASE_IN_OUT: EASE_IN_OUT,
    animates: animates,
    viewIn: viewIn,
    viewMs: viewMs,
    listFade: listFade,
    cardIn: cardIn,
    labelOut: labelOut,
    labelIn: labelIn,
    exampleOut: exampleOut,
    exampleIn: exampleIn,
    folded: folded,
    markerAt: markerAt,
    ADD_STEPS: ADD_STEPS,
    EXAMPLES: EXAMPLES,
    examplesDue: examplesDue,
  };
})(typeof globalThis !== "undefined" ? globalThis : this);
