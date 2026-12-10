# AGENTS.md — How to use this index

This repo is Tyler's index of AI tools, MCP servers, CLIs, skills,
frameworks, and repos. `tools.jsonl` is the list (278 entries as of the
Dec 9, 2026 additions). Trust the file if this sentence and the file ever
disagree. Each entry has a researched description, how it's used, and
keywords. It exists so any of Tyler's agents can find the right tool for
a job instead of building one from scratch.

## Files

- `tools.jsonl` — **search this first.** One tool per line, one JSON object
  per line: `name`, `repo`, `shelf`, `category`, `summary` (one line),
  `description` (full), `how_used` (full), `keywords`, and `note` when
  there is one. Two browse fields were added later: `kind`
  (`skill`, `tool`, `app`, `model`, `mcp`, `library`) and `topics`
  (plain-language ids; the first is the home group). They do not replace
  keyword search. Schema: `SCHEMA.md`. Grep the file, don't load the whole
  thing into context unless you need to.
- `Tool Shelf.html` — the human shelf as one file. People double-click it.
  Agents still grep `tools.jsonl`.
- `viewer/` — the same shelf split into files. The single file is built
  from these with `scripts/build_shelf_html.py`.
- `tool-keywords.json` — the full source data behind `tools.jsonl`,
  plus identity verdicts for ambiguous names.
- `github-tools-inventory.md` — the human-readable inventory with
  shelves A–N, verification history, and dead/dormant flags.
- `README.md` — what the index is and where it came from.

## How to find tools for a job

1. Fetch `tools.jsonl` raw:
   `https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/main/tools.jsonl`
2. `grep -i` it for the job's keywords (task words, not just tool names).
3. Score matches by hits across `keywords`, `description`, and
   `how_used`. Return the top 3 with name, repo, one-line summary, and
   one line on why each fits the job.
4. Read the full line (or the matching `tool-keywords.json` entry) before
   recommending anything with a caveat — check `note` and the inventory
   MD for dead, dormant, or identity warnings first. Example:
   `instagram-scraper`'s repo was deleted; don't recommend it as usable.

## Rules

- **Recommend, never install.** Nothing gets downloaded, installed, or
  wired into a live session on your own. Installs go through Tyler's
  install gate — his explicit go, every time.
- **Check this index before building a new tool from scratch.** If a
  saved tool already does the job, recommend it instead.
- **Never invent a tool that isn't in the index.** If nothing fits, say
  so plainly and say what you searched.
- 4 entries have no shelf (`21st.dev`, `Google Stitch`, `React Bits`,
  `Tremor`) — the inventory never assigned them one. Keyword search
  still finds them.
- Descriptions are what the repos and their docs say, researched
  Nov 28, 2026 — not endorsements, and install status is "none until
  used" unless a tool is tracked as installed.
