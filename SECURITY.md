# Security

## What Tool Shelf touches on your computer

| It does | It does not |
|---|---|
| Reads the shared tool list and the daily trending lists from GitHub when you are online | Send your searches, files, or any usage data anywhere |
| Reads a tool's README or SKILL.md from GitHub when an agent asks for install steps or a skill | Install, download, or run any tool on the list |
| Saves the last list, the last trending lists, and the repos you add yourself (`my-tools.jsonl`) in `%LOCALAPPDATA%\ToolShelf`. Its window keeps its own browser data in `%LOCALAPPDATA%\com.andersonphotovideo.toolshelf` | Write anywhere else, except the one case below |
| Opens a local port, `127.0.0.1:8792`, only while the router is on. Other computers cannot reach it | Listen on your network |
| Changes your Claude settings **only** when you click **Add to Claude Code** or **Add to Claude Desktop**. Claude Desktop's file is backed up first as `claude_desktop_config.json.bak-<time>` | Touch any other app's settings |

There is no account, no sign-in, and no tracking.

## Check your download

Each release from v1.1 on lists a `SHA256SUMS.txt`. To check a file in PowerShell:

```powershell
Get-FileHash .\ToolShelf.exe -Algorithm SHA256
```

The value must match the line for `ToolShelf.exe` in `SHA256SUMS.txt`.

From v1.1 on, `ToolShelf.exe` and `ToolShelfRouter.exe` also carry a GitHub
build attestation: proof that each was built by this repo's own workflow from
a public commit. With the GitHub CLI:

```powershell
gh attestation verify .\ToolShelf.exe --repo AndersonPhotoVideo/Github-Tool-Index
```

## Why Windows warns you

The app is not code-signed yet, so Windows SmartScreen shows a blue box the
first time. Choose **More info**, then **Run anyway**. If you would rather not,
use the live shelf in your browser instead. It needs no download.

## Report a problem

Open an issue titled **Security report** and say only that you found a
problem. Please do not post the details or an exploit in public. The
maintainer will reply there with a private way to send them.
