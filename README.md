# Tool Shelf

## [Download ToolShelf.exe for Windows](https://github.com/AndersonPhotoVideo/Github-Tool-Index/releases/latest/download/ToolShelf.exe)

Click the link, then double-click the file. Nothing to install. All downloads, including the optional router, are on the [Releases page](https://github.com/AndersonPhotoVideo/Github-Tool-Index/releases/latest).

Please don't use the green **Code > Download ZIP** button to get the app. That zip is only the source code.

---

Double-click ToolShelf.exe

On Windows, download ToolShelf.exe from the link at the top and double-click it. No install, and no command window.

`Tool Shelf.html` in this folder is the same list as a page, if you do not have the exe yet.

On Windows, open this folder and double-click **Tool Shelf.html**.
It opens in Chrome or Edge. Nothing to install, no command to type,
and no server to start. A folder name with spaces, such as
`C:\Users\Tyler Anderson\...`, is fine.

On a Mac or Linux, double-click the same file.

Tap a box to hide everything else. **3D**, **Animation**, **Video**,
**Voice**, **Memory**, **Coding**, and **Connectors** all work that way.
Tap a second box to add it. **Open all** and **Fold all** open or shut
the groups. Search works with the file closed off from the internet.
The address bar keeps the choice, so you can bookmark a view.

This folder is Tyler's index of AI tools, MCP servers, CLIs, skills,
frameworks, and repos — 278 tools, each with a researched description,
how it's used, and keywords.

`tools.jsonl` is still the list the page is built from.
Colors, type, and the card, chip, and section pieces are in `design/DESIGN.md`.
The fields are documented in `SCHEMA.md`.

## What's in here

- `Tool Shelf.html` — the page to double-click.
- `github-tools-inventory.md` — the earlier write-up: tools grouped by shelf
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
- `viewer/` — the same shelf split into files, for people changing the page.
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
a tool is tracked as installed. Rust Anything was added later from its README
at https://github.com/erkamyaman/rust-anything and https://rustanything.ai.

## The dashboard

`Tool Shelf.html` is the page for this repo. An older interactive dashboard,
the GitHub Tools Dashboard in Muse, is a separate place. This repo holds the
underlying data, and the shelf is built from that data.

## Router for other agents

Double-click **Tool Shelf Router.cmd** on Windows. That turns the router on. You do not type a port. It listens at `http://127.0.0.1:8792/mcp`. The same `ToolShelfRouter.exe` with no arguments is the stdio server desktop apps launch themselves.

Inside Tool Shelf, **Router: off** starts that program when `ToolShelfRouter.exe` is in the same folder. **Copy MCP config** copies the snippet below.

An agent should call `plan_stack` first for any new build or job, then `route_tool` for one tool. `read_skill` returns a skill's SKILL.md. `install_guide` returns the docs link and install steps and does not install anything. The router reads the same index that is built into the app. A `tools.jsonl` next to the exe, or `TOOLSHELF_JSONL`, replaces it. Otherwise it fetches `main` on GitHub, then the last cached copy, then the built-in list. A newer or older list does not crash search.

`call_tool` stays off. Set `TOOLSHELF_ROUTER_PROXY=1` for a read-only handoff of an MCP entry's connection details. Writes and deletes stay off unless `TOOLSHELF_ROUTER_PROXY_WRITE=1`. Learn how to run a tool with `install_guide` instead.

Inside the app, the menu next to **Copy MCP config** is Claude Code (the default), Claude Desktop, Codex, or Cursor.

**Add to Claude** sets up Claude for you, with no file to edit:

- **Claude Code**: runs `claude mcp add-json --scope user tool-shelf ...`, so every project has it. Start a new Claude Code session to use it.
- **Claude Desktop**: adds `tool-shelf` to `claude_desktop_config.json`, keeps every other server and setting, and saves the old file as `claude_desktop_config.json.bak-<time>` first. The Store version of Claude Desktop keeps that file in `%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude`, not `%APPDATA%\Claude`; the button finds both. Quit and reopen Claude Desktop to use it.

**Copy MCP config** still copies the snippet for any app: TOML for Codex, JSON for the others, with the full path. If only `ToolShelf.exe` is in the folder, the command is that exe and the args are `--router`.

### Claude Code by hand

```powershell
claude mcp add-json --scope user tool-shelf '{"type":"stdio","command":"C:\\Path\\To\\ToolShelfRouter.exe"}'
```

### Claude Desktop

```json
{
  "mcpServers": {
    "tool-shelf": {
      "command": "C:\\Path\\To\\ToolShelfRouter.exe"
    }
  }
}
```

### Codex

`~/.codex/config.toml`

```toml
[mcp_servers.tool-shelf]
command = 'C:\Path\To\ToolShelfRouter.exe'
```

### Cursor

```json
{
  "mcpServers": {
    "tool-shelf": {
      "command": "C:\\Path\\To\\ToolShelfRouter.exe"
    }
  }
}
```

### Open WebUI

Use the Streamable HTTP URL after the router is on:

`http://127.0.0.1:8792/mcp`

## For developers

People open `Tool Shelf.html`. This part is only for someone changing the page.

After you edit `tools.jsonl` or the shelf scripts, rebuild the file:

```bash
python3 scripts/build_shelf_html.py
```

A check fails when `Tool Shelf.html` is out of date:

```bash
python3 scripts/build_shelf_html.py --check
```

There is also an optional local server, if you want the split files in `viewer/`
instead of the single file. It uses port **8790**. Port 8765 belongs to Winston.

On Windows, double-click `open-shelf.cmd`.

On a Mac or Linux:

```bash
./open-shelf.sh
```

Then open http://localhost:8790/viewer/

If 8790 is already taken, the launcher stops and says so. Close whatever
is using that port, then start it again. Do not point it at 8765.
