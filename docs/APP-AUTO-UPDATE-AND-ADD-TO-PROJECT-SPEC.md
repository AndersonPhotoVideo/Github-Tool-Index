# Spec: auto-updating tool list + per-tool "add to project" buttons

For the Tool Shelf app (Rust/Tauri). Two features, one rebuild.
After this ships, adding a tool to `tools.jsonl` on GitHub reaches every
installed app on its own. No rebuild for list changes, ever again.

**The install gate stands.** Per `PROPOSALS.md`: "Keep the install gate.
The page should never grow an Install button." Nothing in this spec
installs, downloads, or runs a tool. Buttons record a pick and hand off
to the person or their agent. Installing stays a human yes, every time.

---

## 1. Auto-updating tool list

Data auto-updates. The exe does not. A tool list is data; the worst a bad
entry can do is show wrong text. An exe is code; updating it stays a
prompted, signed event. That split is the whole design.

**First: verify what exists.** The app already had a manual refresh that
pulled the branch copy (Tyler's Dec 10 workflow). Check the current
refresh behavior before writing anything. Automate and harden that path;
do not build a second one beside it.

### Behavior

1. **Check on launch, at most once a day after that.** Fetch
   `https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/main/tools.jsonl`
   with `If-None-Match` carrying the stored ETag. A 304 means unchanged;
   almost no data moves and nothing happens.
2. **Validate before trusting.** Parse every line as JSON. Check required
   fields per `SCHEMA.md` (`name`, `repo`, `shelf`, `category`,
   `summary`, `description`, `how_used`, `keywords`, `kind`, `topics`,
   `cost`). Sanity-check the entry count: a file that drops from hundreds
   of entries to a handful is a bad push, not an update. Any failure:
   reject the download, keep the current list, log why.
3. **Atomic swap with rollback.** Download to a temp file, validate, then
   replace the cached list in one move. Keep the previous version beside
   it. If the new list somehow breaks search, the app falls back to the
   previous one instead of showing an empty shelf.
4. **Bundled snapshot fallback.** The exe ships with a snapshot of the
   list so first launch and offline use work with zero network. The
   cache takes over from there.
5. **Quiet confirmation.** A small "List updated — 325 tools" note in a
   corner or status line. No popup, no forced restart. Rebuild the
   search index in the background; the shelf stays usable throughout.
6. **Schema guard.** Add a `schema_version` the app understands. If a
   future `tools.jsonl` declares a newer schema than the app supports,
   the app keeps its current list and shows "update the app for the
   newest list" instead of crashing or misreading fields. Old apps must
   fail soft, forever.
7. **Offline is normal.** No network, GitHub down, rate-limited: the app
   opens with the cached or bundled list and says nothing scary. A small
   "list as of <date>" line is enough.

### Guardrails

- The repo is the supply chain now. Write access to
  `Github-Tool-Index` changes what every app shows. Keep it locked down;
  validation above catches accidents, not malice.
- Never auto-update the exe through this path. Exe updates stay prompted
  and signed, separately.
- This feature itself is code, so shipping it needs **one app rebuild**.
  That is the last rebuild list changes will ever need.

---

## 2. Per-tool action buttons

Both actions make sense, with a clear hierarchy. "Add to project" is the
primary because it is the durable act: the pick lands in the project
where the agent will find it. "Copy for agent" is the fast, throwaway
act: paste into whatever chat is open right now.

### Primary: "Add to project"

- Filled button, bottom-right of each tool card.
- Click opens a small picker: recent projects first, then
  "Choose folder…". The last-used project is remembered and preselected,
  so repeat adds are effectively one click.
- Adding writes a picks manifest into the project (proposed:
  `.toolshelf/picks.json`). Each pick records: tool `name`, `repo` or
  `link`, a one-line `why`, and the date added. The manifest is the
  record of a human decision, not an install.
- For skills, after the pick is recorded, offer one explicit follow-up:
  "Also copy this skill into the project's skills folder?" Only on a
  clear yes does anything get copied, into the folder that project's
  agent reads (`.claude/skills`, `.agents/skills`, `.cursor/skills`),
  keeping the folder name, never overwriting an existing copy without
  asking. This mirrors the router rules in `AGENTS.md`.
- The button state flips to "In project ✓" for the remembered project,
  with remove/undo one click away. No dead-end states.
- The tool itself is never installed, downloaded, or run by this button.
  Install gate preserved.

### Secondary: "Copy for agent"

- Ghost button beside the primary, icon + label, quieter styling.
- Copies a ready-to-paste prompt block:

  ```text
  Use this tool from my Tool Shelf: <name> (<repo or link>)
  <one-line summary>
  How it's used: <how_used>
  Check its docs / install guide first, and ask me before installing anything.
  ```

- If install-guide data exists for the tool (router `install_guide`),
  the chevron menu also offers "Copy install guide".
- Toast confirms: "Copied for your agent" with Undo not needed (nothing
  changed) but a clear done state on the button for a beat.

### Split-button pattern

- Main face performs the last-used action; the chevron opens the rest:
  the other action, "Open repo", "Copy repo link".
- Remember the preference per user, not per tool. Someone who always
  copies for their agent should stop seeing "Add to project" as the face.
- Keyboard: a shortcut for the primary action on the focused card
  (proposed `A` for add, `C` for copy), shown in the tooltip.

### Stack building

- Multi-select mode: tick several cards, one "Add N tools to project"
  bar appears. This is how a stack gets built in one pass instead of
  twelve picker round-trips.
- Project view: list the current project's picks with remove buttons
  and one "Copy whole stack for agent" action that emits every pick as
  a single prompt block.
- Toast on every add, with Undo. Mistakes are one click to reverse.

### Agent-side mirror

- The router/MCP picks file and the human button write **the same
  manifest format**. An agent recommendation the person approves and a
  button the person clicks land in the same place, in the same shape,
  so each side can read the other's picks. One source of truth per
  project.

### Empty and error states

- **No project chosen yet:** picker leads with "Choose folder…", explains
  in one line what adding does ("records the pick in your project;
  installs nothing").
- **Folder not writable:** plain error naming the folder, pick not
  recorded, offer "Copy for agent" as the fallback so the intent is
  not lost.
- **Tool already in project:** button shows "In project ✓"; clicking
  offers remove, not a duplicate entry.
- **Offline:** adding and copying work fully offline against the cached
  list. Only list refresh needs the network.

---

## 3. Acceptance criteria

A builder should be able to verify each line:

- [ ] Fresh install, no network: shelf opens with the bundled list.
- [ ] Launch with network and a changed `tools.jsonl` on GitHub: list
      updates quietly, count note shows, no restart, search finds a
      newly added tool by name and keyword.
- [ ] Launch with an unchanged list: ETag check returns 304, nothing
      downloads, no note.
- [ ] Corrupt or truncated `tools.jsonl` served: update rejected,
      previous list still served, reason logged.
- [ ] List with a newer `schema_version` than the app supports: app
      keeps its list and says to update the app; no crash.
- [ ] Adding a tool to `tools.jsonl` on GitHub requires no app rebuild
      for installed apps to see it.
- [ ] "Add to project" writes `.toolshelf/picks.json` (or the agreed
      path) with name, repo/link, why, date; installs nothing.
- [ ] Repeat add to the remembered project is one click; button shows
      "In project ✓"; undo/remove works; no duplicate entries.
- [ ] Skill copy happens only after explicit confirmation, never
      overwrites silently.
- [ ] "Copy for agent" pastes the full prompt block including the
      ask-before-installing line.
- [ ] Split-button remembers last-used action across restarts.
- [ ] Multi-select adds N tools in one action; project view lists picks
      and copies the whole stack.
- [ ] Human-added and agent-added picks share one manifest format,
      readable by both.
- [ ] No Install button anywhere. Nothing downloads or runs a tool
      without a human yes.

## 4. Open questions for Tyler

1. Default project behavior: always preselect last-used, or ask every
   time until a project is pinned?
2. Manifest filename and location: `.toolshelf/picks.json`, or align
   with the router's existing picks path if one is already settled?
3. Is skill-copy in v1, or does v1 stop at recording picks and copying
   prompts?
4. Should the "list updated" note name new tools ("+2: UniRig, Mixamo")
   or just the count?
