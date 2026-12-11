# Make the shelf yours

Tool Shelf ships with one list, but the list is just a file. You can mark what
you already have, add your own tools, or run a whole different list.

## Mark the tools you already have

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
