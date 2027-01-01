// How the On this PC page is drawn, and what its answers add up to. Kept apart
// from the window code so it can be tested without one (tests/pc-view.test.mjs).
// `edits` holds the clicks since the last save: tool name -> true or false.
(function (root) {
  function esc(value) {
    return String(value == null ? "" : value).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
  }
  const NEW_ISSUE = "https://github.com/AndersonPhotoVideo/Github-Tool-Index/issues/new";

  // Yes, no, or null while the person has not said. A sure tool starts as yes.
  function value(finding, edits) {
    if (edits.has(finding.name)) return edits.get(finding.name);
    if (finding.answer === true || finding.answer === false) return finding.answer;
    return finding.sure ? true : null;
  }
  function counts(scan, edits) {
    const all = scan.found.map((finding) => value(finding, edits));
    return { yes: all.filter((v) => v === true).length, ask: all.filter((v) => v === null).length };
  }
  function answers(scan, edits) {
    const named = (want) => scan.found.filter((finding) => value(finding, edits) === want).map((finding) => finding.name);
    return { yes: named(true), no: named(false) };
  }
  function changed(scan, edits) {
    return scan.found.some((finding) => {
      const now = value(finding, edits);
      return now !== null && now !== finding.answer;
    });
  }
  // The next tool to ask about. `skipped` holds the ones answered "I don't know".
  function question(scan, edits, skipped) {
    const open = scan.found.filter((finding) => !finding.sure && typeof finding.answer !== "boolean");
    const at = open.findIndex((finding) => value(finding, edits) === null && !skipped.has(finding.name));
    return at < 0 ? null : { name: open[at].name, number: at + 1, total: open.length };
  }
  function layout(saved) { return saved === "one" ? "one" : "list"; }
  function suggestUrl(name) { return `${NEW_ISSUE}?${new URLSearchParams({ template: "suggest-a-tool.yml", title: `Add: ${name}` })}`; }

  const head = (title, note) => `<h2 class="pc-h">${title}<span>${note}</span></h2>`;
  const tick = (finding, edits) => `<input type="checkbox" class="pc-box" data-pc="tick" data-name="${esc(finding.name)}"${value(finding, edits) === true ? " checked" : ""}>`;

  function askRow(finding, edits, ctx) {
    const now = value(finding, edits);
    const button = (act, label, on) => `<button type="button" class="kb${on ? " solid" : act === "no" ? " quiet" : ""}" data-pc="${act}" data-name="${esc(finding.name)}" aria-pressed="${on}">${label}</button>`;
    return `<article class="row pc-ask"><span class="kt">${ctx.icon(finding.name)}</span><div class="rb"><h2>${esc(finding.name)}</h2><p>${esc(finding.why)}</p></div><div class="kactions">${button("yes", "I have it", now === true)}${button("no", "No", now === false)}</div></article>`;
  }
  function sureRow(finding, edits, ctx) {
    return `<label class="row pc-row">${tick(finding, edits)}<span class="kt">${ctx.icon(finding.name)}</span><span class="rb"><strong>${esc(finding.name)}</strong><span class="pc-sum">${esc(ctx.summary(finding.name))}</span></span><span class="pc-via">${esc(finding.via)}</span></label>`;
  }
  function missingHtml(scan) {
    if (!scan.not_on_shelf.length) return "";
    const rows = scan.not_on_shelf.map((name) => `<span class="pc-new">${esc(name)}<button type="button" class="kb" data-pc="suggest" data-name="${esc(name)}">Suggest</button></span>`).join("");
    return `${head("Installed, but not on the shelf yet", "Suggest opens a GitHub form. You send it, or not.")}<div class="pc-wall">${rows}</div>`;
  }
  function split(scan) {
    return [scan.found.filter((finding) => !finding.sure), scan.found.filter((finding) => finding.sure)];
  }
  const nothing = `<p class="knote">No shelf tools were found on this PC.</p>`;

  function listHtml(scan, edits, ctx) {
    const [unsure, sure] = split(scan);
    const open = unsure.filter((finding) => value(finding, edits) === null).length;
    const ticked = sure.filter((finding) => value(finding, edits) === true).length;
    return (scan.found.length ? "" : nothing)
      + (unsure.length ? `${head("Not sure about these", open ? `${open} to answer` : "All answered")}<div class="items">${unsure.map((finding) => askRow(finding, edits, ctx)).join("")}</div>` : "")
      + (sure.length ? `${head("Found on this PC", `${ticked} of ${sure.length} ticked`)}<div class="items">${sure.map((finding) => sureRow(finding, edits, ctx)).join("")}</div>` : "")
      + missingHtml(scan);
  }

  function oneHtml(scan, edits, skipped) {
    const next = question(scan, edits, skipped);
    const [, sure] = split(scan);
    let top = nothing;
    if (next) {
      const name = esc(next.name);
      const why = scan.found.find((finding) => finding.name === next.name).why;
      const steps = Array.from({ length: next.total }, (_, i) => `<i class="${i + 1 < next.number ? "done" : i + 1 === next.number ? "now" : ""}"></i>`).join("");
      top = `<div class="pc-steps">${steps}<span>Question ${next.number} of ${next.total}</span></div>
        <section class="pc-q"><div><h2>Do you have ${name}?</h2><p>${esc(why)}</p></div><div class="pc-q-act">
        <button type="button" class="kb solid" data-pc="yes" data-name="${name}">Yes</button>
        <button type="button" class="kb quiet" data-pc="no" data-name="${name}">No</button>
        <button type="button" class="pc-skip" data-pc="skip" data-name="${name}">I don’t know</button></div></section>`;
    } else if (scan.found.length) {
      const { ask } = counts(scan, edits);
      top = `<section class="pc-q done"><div><h2>${ask ? "No more questions." : "That’s everything."}</h2><p>${ask ? `The ${ask} you weren’t sure about will be asked again next time. ` : ""}Check the names below, then save. To change an answer, switch to One list.</p></div></section>`;
    }
    const pills = sure.map((finding) => `<label class="pc-pill">${tick(finding, edits)}<span>${esc(finding.name)}</span></label>`).join("");
    return top + (sure.length ? `${head("Already sure about these", "Untick any that are wrong")}<div class="pc-wall">${pills}</div>` : "") + missingHtml(scan);
  }

  function barHtml(scan, edits, saving) {
    const { yes, ask } = counts(scan, edits);
    const fresh = changed(scan, edits);
    const label = saving ? "Saving…" : fresh ? "Save my list" : "Saved";
    return `<p><b>${yes} ${yes === 1 ? "tool" : "tools"}</b> ${fresh ? "will be " : ""}marked as yours${ask ? `, <b>${ask}</b> still to answer` : ""}</p><button type="button" class="kb solid" data-pc="save"${saving || !fresh ? " disabled" : ""}>${label}</button>`;
  }

  root.pcView = { value, counts, answers, changed, question, layout, suggestUrl, listHtml, oneHtml, barHtml };
})(globalThis);
