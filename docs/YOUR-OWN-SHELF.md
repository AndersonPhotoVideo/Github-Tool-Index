# Make the shelf yours

Tool Shelf ships with one list, but the list is just a file. You can mark what
you already have, add your own tools, or run a whole different list.

## Mark the tools you already have

In the app, open **On this PC** in the sidebar, under **Yours**.

- It looks at the names of your installed programs, commands, AI connectors and
  plugins. It runs nothing and sends nothing.
- Tools it is sure about start ticked. Untick any that are wrong.
- For the ones it is not sure about, it says what it found and asks you.
- **One list** shows everything. **One at a time** asks one question at a time.
- Nothing is saved until you press **Save my list**. The old list is kept beside
  it as `on-this-pc.txt.bak`.

Or write the list by hand:

1. Open the folder `%LOCALAPPDATA%\ToolShelf` (paste that into the File
   Explorer address bar). On a Mac or Linux it is `~/.cache/toolshelf`.
2. Make a text file there named `on-this-pc.txt`.
3. Write one tool name per line, spelled as it is on the shelf:

   ```
   # Tools on this PC
   Ollama
   FFmpeg
   Blender
   ```

4. Reopen Tool Shelf. Those tools now say **On your PC**, and the router tells
   your agent the same.

This file stays on your computer. It is never uploaded and never part of the
shared list.

## Add a repo from Trending

In the app, open **Trending on GitHub** and click **Add to shelf** on a repo.

- It joins your shelf right away, under **Not on a shelf**, tagged **Not checked**.
- It is saved in `my-tools.jsonl` in `%LOCALAPPDATA%\ToolShelf`. Nothing is uploaded.
- You keep getting the shared list's updates. Your additions are laid on top.
- Your agent can find it through the router, and is told it has not been checked.
- **Remove** on the same row takes it off again. A checked tool is never removed.

If the shared list later adds the same repo, the checked entry replaces yours.

## Add your own skills

A skill is a folder with a `SKILL.md` file in it. If you keep your own skills
in a folder, Tool Shelf can list them next to the shared ones.

In the app:

1. Open **My skills** in the sidebar, under **Yours**.
2. Click **Add folder** and pick the folder that holds your skills, for example
   `D:\my-skills`. If the usual places (`.claude\skills`, `.agents\skills`,
   `.codex\skills`, `.cursor\skills` in your user folder) hold skills, the
   view offers them. Nothing is added until you click.
3. Your skills now show on the shelf with a **Yours** tag, in search, and in
   **My skills**. **Rescan** reads the folder again after you add or edit a
   skill. **Remove** stops reading a folder. It never touches the folder or the
   skills in it.

What counts as a skill:

- A folder that holds `SKILL.md` is one skill. Tool Shelf does not look inside it
  for more.
- Folders that do not hold `SKILL.md` are searched for skills, two levels down.
- Folders that start with a dot, `node_modules` and `target` are skipped.
  Links to other folders are not followed.
- The name and description come from the top of `SKILL.md` (the lines between
  the two `---` marks). With none, the folder name and the first plain
  paragraph are used.

Your agent gets them too. The router reads the same folders each time a session
starts, so `search_tools`, `route_tool` and `plan_stack` can pick your skills, and
`read_skill` loads one from your own folder. The answer says `"yours": true`. The
router's `recommend_skills` tool lists the skills that fit a job, yours included.

If one of your skills has the same name as a skill on the shelf, the checked
entry stays and is marked **Yours**, and your folder is what gets loaded. If it
has the same name as an app, tool, connector, model or library (a skill folder
called `comfyui` next to the ComfyUI app, say), the app is left as it was and
your skill is added beside it as **comfyui (your skill)**.

Where it is saved: the folders you add are in `my-skills.json` in
`%LOCALAPPDATA%\ToolShelf`. To use a folder without the app, set the
`TOOLSHELF_SKILLS_DIR` environment variable to its full path. It is read first.

This stays on your computer. The folder choice and your skills are never
uploaded and never written to `tools.jsonl`. Without a folder set, Tool Shelf
looks and works as it did before.

## Add a skill to a project

Skills work from inside a project's own skills folder. Tool Shelf can copy one
there for you, or hand the job to Claude.

**Copy skill files into a project** (a skill with a copy on your computer: yours):

1. Open the menu (the small arrow) on the skill's row or detail page and click
   **Copy skill files into a project…**. **Add to project** itself only notes the
   pick, as it does for every other tool.
2. Pick the project (the last few are listed, or **Browse**) and who it is for:
   **Claude Code** (`.claude\skills`), **Codex** (`.agents\skills`) or **Cursor**
   (`.cursor\skills`). The panel shows where the copy will go, relative to the
   project.
3. Click **Add to project**. The whole skill folder is copied and the copy is
   checked against the original. You see "Added 3 files. Copy checked against
   your shelf."

If the project already has a different copy, Tool Shelf asks before replacing it.
The old copy is moved to a `.toolshelf-old\skills` folder next to the skills
folder (for Claude Code, `.claude\.toolshelf-old\skills`), not inside it, so no
agent can load it as a second skill. Nothing is deleted. A copy that is already identical is left alone.

Tool Shelf writes a small record, `.toolshelf.json`, in the project's skills
folder. It holds the skill's name, where it came from (`my-skills`, or
`github:owner/repo`), a hash and the date. It never holds a folder from your
computer, so it is safe in a public repo.

**Copy a prompt that adds this skill**, in the menu on a skill, copies a ready prompt. Paste it into Claude. It names the skill,
says where to read it (your folder, or `read_skill` through the router), asks
Claude to check with you before replacing anything, and asks for a list of what
was copied. A shelf skill with no copy on your computer has only this button.

**Project kit** (sidebar, under **Yours**) shows one project at a time:

- **In this project**: every skill in the project's skills folder. It says
  **Up to date**, **Shelf copy is newer** (with an **Update** button; the old copy
  is kept), **Changed in this project** (never overwritten), or **Not from your
  shelf**.
- **Suggested by Tool Shelf**: type what the project is. Tool Shelf ranks skills
  the same way the router's `recommend_skills` does, with a line on why. Tick the
  ones you want and click **Add N selected**.
- **Picked for this project**: what you added with **Add to project** and what your
  agent saved, from `.toolshelf/picks.json` in the project. **Remove** takes a pick
  out, and **Copy whole stack for agent** copies a prompt that names them all.
  A name that is not on your shelf is marked and cannot be ticked.
  The view reads the project again each time you open it. **Refresh**, next to
  the project, reads it again on demand.
- **Ask Claude** copies a prompt that has Claude recommend skills with the router,
  save them to that file, and add only the ones you approve.

Nothing is copied until you click an Add button.

Copy buttons (Copy for agent, Ask Claude, Copy MCP config and the others) first
try the window's clipboard, then Windows' clipboard from the app itself. If both
refuse, the text is shown in a box so you can select it and copy it by hand.

## Add your own tools, or use your own list

Put a file named `tools.jsonl` in the same folder as `ToolShelf.exe` (and
`ToolShelfRouter.exe`). The app and the router then use your file instead of
the shared list.

- Start from the shared list: download
  [tools.jsonl](https://raw.githubusercontent.com/AndersonPhotoVideo/Github-Tool-Index/main/tools.jsonl),
  then add lines.
- One tool per line. Each line is one JSON object. The fields are in
  [SCHEMA.md](../SCHEMA.md). The smallest line that works:

  ```json
  {"name": "My Tool", "repo": "me/my-tool", "summary": "What it does in one line.", "keywords": ["what", "it", "does"], "kind": "tool", "topics": ["coding"]}
  ```

- To point at a file somewhere else, set the `TOOLSHELF_JSONL` environment
  variable to its full path.

Which list wins, first match first:

| Order | List | When it is used |
|---|---|---|
| 1 | The file in `TOOLSHELF_JSONL` | You set that variable |
| 2 | `tools.jsonl` next to the exe | You put a file there |
| 3 | The shared list on GitHub | You are online |
| 4 | The last copy the app saved | You are offline |
| 5 | The list built into the app | Nothing else worked |

## Share a tool with everyone

Open a [Suggest a tool](https://github.com/AndersonPhotoVideo/Github-Tool-Index/issues/new?template=suggest-a-tool.yml)
issue. It asks for the link, what the tool does, and what it costs.
