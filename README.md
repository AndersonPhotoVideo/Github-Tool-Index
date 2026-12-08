# Github Tool Index

Tyler's index of AI tools, MCP servers, CLIs, skills, frameworks, and repos —
257 tools catalogued from his saved GitHub collection, each with a researched
description, how it's used, keywords, and tracking status.

## Open the shelf

People browse the index in a browser. The shelf uses port **8790**.
Port 8765 belongs to Winston, so this page does not use it.

On a Mac, from this folder:

```bash
./open-shelf.sh
```

On Windows, double-click `open-shelf.cmd` in this folder.

Then open http://localhost:8790/viewer/

If 8790 is already taken, the launcher stops and says so. Close whatever
is using that port, then start the shelf again. Do not point it at 8765.

Tap a colored box. Everything else hides. **3D**, **Animation**, **Video**,
**Voice**, **Memory**, **Coding**, and **Connectors** all work that way.
Tap **Animation** for only the motion tools.
The address bar keeps that choice (`viewer/?cat=3d`), so it can be bookmarked.
**Open all** and **Fold all** open or shut the groups.

`tools.jsonl` is still the list. The page only reads it.
Colors, type, and the card, chip, and section pieces are in `design/DESIGN.md`.
The new `kind` and `topics` fields are documented in `SCHEMA.md`.

## What's in here

- `github-tools-inventory.md` — the full index: 257 tools grouped by shelf
  (A–N), with descriptions, how-used notes, keywords, repo links, and
  installed/active tracking status.
- `tool-keywords.json` — the same data as structured JSON: repo, description,
  how_used, keywords, and source per tool. Built for semantic search over the
  index.
- `tools.jsonl` — **the agent-readable index.** One tool per line: name,
  repo, shelf, one-line summary, full description, full how-used, and
  keywords, plus `kind` and `topics` for the shelf page. Built for grep
  and for embedding — one line per tool, full text on every line, no
  entry missing a description, use case, or keywords. `AGENTS.md` tells
  any agent landing here how to search it. `SCHEMA.md` documents the fields.
- `viewer/` — the human shelf (search, boxes, folding groups).
- `design/` — color, type, spacing, and the card, chip, and section styles.
- `PROPOSALS.md` — later ideas, and repos that are not in the list yet.

## For agents

Fetch `tools.jsonl` raw and grep it:
`https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/main/tools.jsonl`
`AGENTS.md` in this repo has the search and recommendation rules. Short
version: recommend from the index, never install without Tyler's go, and
check here before building a new tool from scratch.

## Source

Built from Tyler's saved "github" Instagram collection on @andersonphotovideo,
verified repo-by-repo against GitHub on Nov 28, 2026, with a description and
keyword research pass the same day. Descriptions are what the repos and their
docs say — not endorsements, and install status is "none until used" unless
a tool is tracked as installed.

## The dashboard

The shelf in `viewer/` is the browser for this repo. An older interactive
dashboard, the GitHub Tools Dashboard in Muse, is a separate place. This
repo holds the underlying data, and the shelf reads that data directly.
