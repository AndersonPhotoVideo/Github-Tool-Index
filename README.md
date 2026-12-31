# Tool Shelf

**A shelf of 290+ checked AI tools that your agent asks before it builds something from scratch.**

Skills, MCP servers, CLIs, models, apps, and libraries. Each one has a plain description, what it is used for, and a free / freemium / paid tag. People browse it. Agents search it.

![Tool Shelf showing every tool, with boxes for 3D, Animation, Video and more](docs/img/tool-shelf-app.png)

## Try it now, with nothing to download

### [Open the live shelf](https://andersonphotovideo.github.io/Github-Tool-Index/)

It works on any computer or phone. Tap a box such as **3D** or **Video** to see only those tools. Type what you want to make in the search bar.

## Three ways in

| I want to | Do this | Time |
|---|---|---|
| **Look around** | Open the [live shelf](https://andersonphotovideo.github.io/Github-Tool-Index/) | 10 seconds |
| **Use it on Windows, offline too** | Download [ToolShelf.exe](https://github.com/AndersonPhotoVideo/Github-Tool-Index/releases/latest/download/ToolShelf.exe) and double-click it. Nothing to install | 1 minute |
| **Give it to my AI agent** | In the app, click **MCP**, then **Add to Claude Code** (or pick your agent and click **Copy MCP config**) | 2 minutes |

Please don't use the green **Code > Download ZIP** button to get the app. That zip is only the source code.

Windows shows a blue SmartScreen box the first time, because the app is not code-signed yet. Choose **More info**, then **Run anyway**. [SECURITY.md](SECURITY.md) shows how to check your download first.

## Your first job

1. Open **ToolShelf.exe**, click **MCP** at the top, then **Add to Claude Code**.
2. Start a new Claude Code session.
3. Ask for something you want to build:

   > Plan a stack for a web scraper that saves to a database.

Your agent calls the shelf, gets a stack made only of tools that exist, the order to build in, and what is still missing. Then ask it how to install any tool it picked.

No agent yet? Type the same sentence into the search bar on the shelf.

## What your agent gets

The router is a small MCP server (the standard way agents plug in tools). It gives an agent these main tools:

| Tool | What it does |
|---|---|
| `plan_stack` | Plans a full stack for a job, with a build order and the gaps |
| `route_tool` | Picks one tool for one need, in plain words |
| `read_skill` | Loads a skill's instructions. A skill in your own skills folder is read from there |
| `recommend_skills` | Lists the skills that fit a job or a project, yours included. It only reads. Your agent shows you the list and copies a skill into the project only after you say yes |
| `install_guide` | Returns the docs link and install steps. It installs nothing |

Add `cost: free` to any request to get only tools you can use at no cost.

## How well it picks

Checked on jobs the router was never tuned on (Dec 10, 2026):

| Test | Score |
|---|---|
| Right tool is the first pick | **65 of 72** jobs |
| Right tool is in the top three | 71 of 72 jobs |
| Stack plan names a tool that fits | **13 of 13** jobs |

Run it yourself: `cargo test -p shelf-core --test held_out_jobs --manifest-path apps/toolshelf/Cargo.toml -- --nocapture`. It prints every miss.

## Trending on GitHub

The Windows app has a **Trending on GitHub** view, at the top of the left side.

| List | What it ranks |
|---|---|
| **This week**, **This month** | Stars gained in that time |
| **New this year** | Repos created this year, by stars |
| **Most starred ever** | All-time stars |

A switch shows **AI tools** only or **All of GitHub**. Each repo says whether it is already on the shelf. **Add to shelf** puts a repo on your own shelf right away, marked **Not checked**, and your agent is told it has not been checked. The lists are rebuilt once a day.

## What it touches on your computer

- It reads the tool list, the daily trending lists, and a tool's README when an agent asks for install steps, from GitHub. Nothing else goes over the internet.
- It sends no searches, files, or usage data anywhere. There is no account and no tracking.
- It never installs or runs a tool from the list.
- It changes your Claude settings only when you click **Add to Claude Code** or **Add to Claude Desktop**, and backs up Claude Desktop's file first.
- The router listens on `127.0.0.1` only. Other computers cannot reach it.

The full list, and how to check a download, is in [SECURITY.md](SECURITY.md).

## Make it yours

- **Mark what you already have.** A small text file makes those tools say **On your PC**.
- **Add a repo from Trending.** One click in the app. It stays on your computer.
- **Add your own tools, or use your own list.** Put a `tools.jsonl` next to the exe.
- **Suggest a tool for everyone.** Open a [Suggest a tool](https://github.com/AndersonPhotoVideo/Github-Tool-Index/issues/new?template=suggest-a-tool.yml) issue.

The steps are in [docs/YOUR-OWN-SHELF.md](docs/YOUR-OWN-SHELF.md).

## Mac and Linux

The [live shelf](https://andersonphotovideo.github.io/Github-Tool-Index/) and `Tool Shelf.html` work everywhere. The app and the router are Windows only for now. An agent on a Mac or Linux can still use the list by reading [`tools.jsonl`](https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/main/tools.jsonl) the way [AGENTS.md](AGENTS.md) describes.

<details>
<summary><b>Set up the router by hand</b> (Claude Code, Claude Desktop, Codex, Cursor, Open WebUI)</summary>

Download **ToolShelfRouter.exe** from the [Releases page](https://github.com/AndersonPhotoVideo/Github-Tool-Index/releases/latest) and keep it in the same folder as ToolShelf.exe.

On the app's **MCP** page, the menu next to **Copy MCP config** is Claude Code (the default), Claude Desktop, Codex, or Cursor. **Copy MCP config** copies the right snippet with the full path filled in. If only `ToolShelf.exe` is in the folder, the command is that exe and the args are `--router`.

The **Add to Claude** button there sets up Claude for you, with no file to edit:

- **Claude Code**: runs `claude mcp add-json --scope user tool-shelf ...`, so every project has it. Start a new Claude Code session to use it.
- **Claude Desktop**: adds `tool-shelf` to `claude_desktop_config.json`, keeps every other server and setting, and saves the old file as `claude_desktop_config.json.bak-<time>` first. The Store version of Claude Desktop keeps that file in `%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude`, not `%APPDATA%\Claude`; the button finds both. Quit and reopen Claude Desktop to use it.

### Claude Code

```powershell
claude mcp add-json --scope user tool-shelf '{"type":"stdio","command":"C:\\Path\\To\\ToolShelfRouter.exe"}'
```

### Claude Desktop and Cursor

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

### Open WebUI and other HTTP agents

Double-click **Tool Shelf Router.cmd**, or click **Router: off** on the app's **MCP** page. That turns the router on at:

`http://127.0.0.1:8792/mcp`

### How the router behaves

An agent should call `plan_stack` first for any new build or job, then `route_tool` for one tool. The router reads the same list that is built into the app. A `tools.jsonl` next to the exe, or `TOOLSHELF_JSONL`, replaces it. Otherwise it checks `main` on GitHub for a newer list, then reads the last saved copy, then the built-in list. The app does the same when it opens and once a day. A new list is checked before it replaces the old one, and the one before it is kept. Only the list updates this way, never the app.

Your own skills. Add a skills folder in the app (**My skills**), or set `TOOLSHELF_SKILLS_DIR`, and the router reads it at the start of each session. Your skills show up in `search_tools`, `route_tool` and `recommend_skills` with `"yours": true`, and `read_skill` loads them from your folder. The folder and the skills stay on your computer and are never added to `tools.jsonl`. With no folder set, nothing changes. The router never writes to a project or a skills folder, and never copies or installs anything. The only files it saves are its own cached copies of the list and of skill files, in its own folder. See [Make the shelf yours](docs/YOUR-OWN-SHELF.md).

`call_tool` stays off. Set `TOOLSHELF_ROUTER_PROXY=1` for a read-only handoff of an MCP entry's connection details. Writes and deletes stay off unless `TOOLSHELF_ROUTER_PROXY_WRITE=1`.

</details>

<details>
<summary><b>What's in this repo</b></summary>

- `Tool Shelf.html` — the whole shelf as one page. Double-click it. It opens in any browser with no server, also from a folder name with spaces.
- `tools.jsonl` — **the list.** One tool per line: name, repo, summary, full description, how it is used, keywords, kind, topics, and cost. Built for grep and for search. [SCHEMA.md](SCHEMA.md) documents the fields.
- `AGENTS.md` — how an agent should search the list and what it must not do.
- `apps/toolshelf/` — the Windows app and the router (Rust and Tauri).
- `viewer/` — the same shelf split into files, for people changing the page.
- `design/` — color, type, spacing, and the card, chip, and section styles.
- `tool-keywords.json` — the first research pass the list was built from.
- `PROPOSALS.md` — later ideas, and repos that are not in the list yet.

</details>

<details>
<summary><b>For developers</b></summary>

After you edit `tools.jsonl` or the shelf scripts, rebuild the page:

```bash
python3 scripts/build_shelf_html.py
```

A check fails when `Tool Shelf.html` is out of date:

```bash
python3 scripts/build_shelf_html.py --check
```

Run the list checks and the app tests:

```bash
python3 tests/check_index.py
cargo test --manifest-path apps/toolshelf/Cargo.toml
```

Build the app and the router:

```bash
cargo build --release --manifest-path apps/toolshelf/Cargo.toml -p toolshelf -p toolshelf-router
```

There is also an optional local server, if you want the split files in `viewer/` instead of the single file. It uses port **8790**. On Windows, double-click `open-shelf.cmd`. On a Mac or Linux, run `./open-shelf.sh`. Then open http://localhost:8790/viewer/

If 8790 is already taken, the launcher stops and says so. Close whatever is using that port, then start it again.

</details>

## Where the list came from

The list started as a saved collection of GitHub tools on Instagram ([@andersonphotovideo](https://www.instagram.com/andersonphotovideo/)). Every repo was checked against GitHub on Nov 28, 2026, with a description and keyword pass the same day, and tools have been added since. Cost tags come from each maker's own pricing page.

Descriptions are what the repos and their docs say. They are not endorsements. Check a tool's own license and pricing before you rely on it.

## License

[Apache 2.0](LICENSE). Use it, change it, and share it. Keep the license notice.

Made by Tyler Anderson.
