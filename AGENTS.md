# AGENTS.md — How to use this index

Tool Shelf is a checked index of AI tools, MCP servers, CLIs, skills,
frameworks, models, and repos. `tools.jsonl` is the list. Each entry has a
researched description, how it is used, keywords, and a cost tag. It exists so
an agent can find the right tool for a job instead of building one from
scratch.

## Fastest way: the router

If the Tool Shelf router is connected (MCP server `tool-shelf`), use it:

1. `plan_stack` first for any new build or job. It returns a stack made only
   of shelf tools, a build order, and what is missing.
2. `route_tool` for one tool for one need, in plain words, such as
   "remove the background from a photo". When search is unsure, the answer also
   has `also_consider`: the next tools with their summaries. Read them before
   you settle on a pick or report a gap.
3. `read_skill` to load a skill's SKILL.md before following it.
4. `recommend_skills` with the job (and the project folder, when you know it)
   returns the skills that fit, including the person's own skills (marked
   `yours: true`, with a `local_path`, and `read_skill` loads those from their
   own folder). With a project folder, each pick says if the project already has
   it: `no`, `current`, `out_of_date` or `changed_in_project`. It only reads:
   show the list, wait for a yes on each skill, then copy the approved skill
   folders into the project's skills folder yourself (`.claude/skills` for Claude
   Code, `.agents/skills` for Codex, `.cursor/skills` for Cursor), keeping the
   folder name. Ask before replacing a copy that is already there, and keep the
   old one: move it to `.claude/.toolshelf-old/skills/` (`.agents/...` for
   Codex, `.cursor/...` for Cursor), beside the skills folder and never inside
   it, so no agent loads it as a second skill. You may save your picks to `.toolshelf/picks.json` in
   the project, as `{"goal": "...", "picks": [{"name": "...", "why": "..."}]}`,
   so the person can review them in the Tool Shelf app. The app's Add to project
   button writes the same file: keep the picks and fields already in it. Never write a folder path
   from the person's computer into the project.
5. `install_guide` for the docs link and install steps. It installs nothing.

A person's own skills are never in `tools.jsonl`. They come from the folders the
person added in the app, or `TOOLSHELF_SKILLS_DIR`, and only the router and the
app read them. A skill with the same name as an app on the shelf is listed as
`<name> (your skill)`; `read_skill` with the bare folder name still loads it.

## Without the router: the file

- `tools.jsonl` — **search this first.** One tool per line, one JSON object
  per line: `name`, `repo`, `shelf`, `category`, `summary` (one line),
  `description` (full), `how_used` (full), `keywords`, `use_when` (what a
  person would say when they need it), `pairs_with` (tools really used together
  with it), `note` when there is one, `kind` (`skill`, `tool`, `app`, `model`, `mcp`, `library`), `topics`
  (plain-language ids; the first is the home group), and `cost` (`free`,
  `freemium`, `paid`, `unknown`). Schema: `SCHEMA.md`. Grep the file; do not
  load the whole thing into context unless you need to.
- `Tool Shelf.html` — the shelf for people, as one file.
- `tool-keywords.json` — the source data behind `tools.jsonl`, plus identity
  verdicts for ambiguous names.

How to find tools for a job:

1. Fetch `tools.jsonl` raw:
   `https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/main/tools.jsonl`
2. `grep -i` it for the job's keywords (task words, not just tool names).
3. Score matches by hits across `use_when`, `keywords`, `description`, and
   `how_used`.
   Return the top 3 with name, repo, one-line summary, and one line on why
   each fits the job.
4. Read the full line before recommending anything with a caveat. Check
   `note` for dead, dormant, or identity warnings first. Example:
   `instagram-scraper`'s repo was deleted; do not recommend it as usable.

## Rules

- **Recommend, never install on your own.** Nothing gets downloaded,
  installed, or wired into a live session until the person you are working
  for says yes.
- **Check this index before building a new tool from scratch.** If a shelf
  tool already does the job, recommend it instead.
- **Never invent a tool that is not in the index.** If nothing fits, say so
  plainly and say what you searched.
- Descriptions are what the repos and their docs say. They are not
  endorsements. Check a tool's own license and pricing page before relying
  on it.
