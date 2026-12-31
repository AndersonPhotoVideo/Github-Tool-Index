// The split button on every tool: Add to project, Copy for agent, and the menu
// behind its arrow. A pick is a note of a choice. Nothing here installs a tool.
(function (root) {
  const { esc, isSkill, canAdd, ICONS } = root.kitView;

  const FACES = {
    add: { act: "add", label: "Add to project", icon: "plus", key: "A" },
    picked: { act: "remove", label: "In project", icon: "check", key: "A" },
    copy: { act: "copy", label: "Copy for agent", icon: "copy", key: "C" },
  };

  // The main face is the action this person used last.
  function face(preferred, picked) {
    if (preferred === "copy") return "copy";
    return picked ? "picked" : "add";
  }

  function splitHtml(tool, faceId, project) {
    const show = FACES[faceId];
    const name = esc(tool.name);
    const where = project ? esc(project) : "a project";
    const title = { add: `Add to ${where} (A)`, picked: `In ${where}. Click to take it out (A)`, copy: "Copy a prompt for your agent (C)" }[faceId];
    return `<span class="kactions split" data-face="${faceId}" data-for="${name}"><button type="button" class="kb solid" data-pick="${show.act}" data-name="${name}" title="${title}" aria-label="${show.label}: ${name}">${ICONS[show.icon]}<span class="lbl">${show.label}</span></button><button type="button" class="kb more" data-pick="menu" data-name="${name}" aria-haspopup="menu" aria-label="More for ${name}" title="More">${ICONS.chev}</button></span>`;
  }

  function menuHtml(tool, faceId, link) {
    const items = [
      faceId === "copy" ? ["add", "plus", "Add to project"] : ["copy", "copy", "Copy for agent"],
      ["add-other", "folder", "Add to another project…"],
      ["guide", "book", "Copy install guide"],
      link && ["open", "out", "Open its page"],
      link && ["copy-link", "link", "Copy its link"],
      canAdd(tool) && ["copy-skill", "folder", "Copy skill files into a project…"],
      isSkill(tool) && ["send", "copy", "Copy a prompt that adds this skill"],
    ].filter(Boolean);
    return items.map(([act, icon, label]) => `<button type="button" role="menuitem" data-pick="${act}" data-name="${esc(tool.name)}">${ICONS[icon]}<span>${label}</span></button>`).join("");
  }

  const tools = (count) => `${count} ${count === 1 ? "tool" : "tools"}`;
  function addLabel(count) { return `Add ${count ? tools(count) : "tools"} to project`; }
  function addedLine(added, asked, project) {
    if (!added.length) return `Already in ${project}`;
    return `Added ${asked === 1 ? added[0] : tools(added.length)} to ${project}`;
  }

  root.picksView = { face, splitHtml, menuHtml, addLabel, addedLine };
}(typeof window === "undefined" ? globalThis : window));
