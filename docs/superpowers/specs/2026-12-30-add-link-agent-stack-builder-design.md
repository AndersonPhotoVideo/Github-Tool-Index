# Tool Shelf: Add by Link, Local Agent Linking & Stack Builder Side Window

Date: 2026-12-30
Base branch: `claude/my-skills-shelf` in `Github-Tool-Index-size`
Working branch: `feat/add-link-agent-stack-builder`

## Goal

Extend Tool Shelf so a user can:
1. **Add tools directly inside the app** from a GitHub repo URL, `owner/repo`, Hugging Face URL, website URL, or pasted saved post (Instagram/X/blog), with auto-fetch + optional local AI auto-fill + editable preview saved to personal `my-tools.jsonl`.
2. **Link and launch a local AI agent** (pre-configured to detect `C:\Users\Tyler\Desktop\Qwen4\*.cmd` launchers like `Heretic Basalt + Hermes.cmd`, passing `-Folder`, plus Claude Code, Codex, Cursor, and custom launchers), automatically wiring the read-only `tool-shelf` MCP server with backup-first config updates.
3. **Build a project tool stack interactively in a pop-out side window** (`440x860`, matching Darkroom / Contact Sheet theme) synced live via `<project>/.toolshelf/stack.json`, and export clean project instructions (`TOOL_STACK.md`, `AGENTS.md`, `CLAUDE.md`, `.cursor/rules/toolshelf.mdc`, `.claude/skills/.toolshelf-picks.json`, optional `UserPromptSubmit` hook, and `.toolshelf/hermes-brief.md`) so any agent remembers the index and active stack on every turn.

## Decisions & Constraints

- **Router remains read-only.** `ToolShelfRouter` (`127.0.0.1:8792/mcp`) never writes files or modifies `tools.jsonl`.
- **Sync mechanism:** File-watched `<project>/.toolshelf/stack.json` (750ms polling of mtime + size while the Stack window is open) — works uniformly across Hermes/Qwen4, Claude Code, Codex, and Cursor.
- **Add-by-link behavior:** Auto-fetch metadata + optional **Auto-fill with AI** button targeting `http://127.0.0.1:8080/v1/chat/completions` (user-configurable endpoint). Always previewed and saved as `unchecked: true` in `my-tools.jsonl`.
- **URL safety:** Remote metadata fetches allow `http`/`https` only and reject private, loopback, link-local, multicast, unspecified, and metadata IP literals/hosts. Only the explicit AI auto-fill action talks to the user-configured local endpoint.
- **No silent destructive edits:** Every overwritten config or project file is backed up first (`*.bak-<timestamp>` or `.toolshelf/backups/<timestamp>/`). Replaced skills use existing `project::copy_skill` (old copies moved aside into `.toolshelf-old/skills/`).
- **No absolute local PC paths in shared project markdown:** `TOOL_STACK.md`, `AGENTS.md`, `CLAUDE.md`, and `.cursor/rules/toolshelf.mdc` never embed local filesystem paths (only local-only hook/brief scripts inside `.toolshelf/` may reference local tools when explicitly needed).
- **Test isolation:** All unit tests use temporary directories and `TOOLSHELF_CACHE`, never touching real `%LOCALAPPDATA%\ToolShelf` or `%LOCALAPPDATA%\hermes`.

## Architecture

### Part 1: `shelf_core::ingest` + `shelf_core::own`
- `classify_input(raw: &str) -> ParsedInput`: detects GitHub repo URL, `owner/repo`, Hugging Face URL, website URL, or pasted saved-post text (extracting URLs and caption snippet).
- `validate_public_url(url: &str) -> Result<String, String>`: allows `http`/`https` only; rejects `localhost`, `.local`, loopback/private/link-local/unspecified/metadata IP addresses and credentials in URLs.
- `parse_github_repo(json: &str, url: &str) -> ToolDraft`: maps `full_name`, `description`, `topics`, `language`, `license`, `homepage`, `html_url` to an editable draft.
- `parse_html_meta(html: &str, url: &str) -> ToolDraft`: extracts `<title>`, `og:title`, `description`/`og:description`, and `keywords` safely without a heavy HTML crate.
- `build_manual_entry(draft: &ToolDraft, today: &str, shelf: &[Tool]) -> String`: produces a `my-tools.jsonl` line with unique name resolution, `unchecked: true`, safe cost tag (`free`, `freemium`, `paid`, `unknown`), and topic normalization.
- `autofill_prompt(draft: &ToolDraft, raw_input: &str) -> serde_json::Value` and `parse_autofill_response(text: &str, base: &ToolDraft) -> Result<ToolDraft, String>`: builds OpenAI-compatible chat request and parses JSON output safely.
- `own::add_own` and `own::remove_own`: extended so entries with an empty `repo` are deduplicated and removable by normalized `link`.

### Part 2: `shelf_core::agents`
- `AgentProfile` saved in `cache_dir().join("agents.json")`: `id`, `label`, `kind` (`hermes-qwen`, `claude-code`, `codex`, `cursor`, `custom`), `launcher_path`, `args`, `is_default`, `ai_endpoint`, and `reminders` (`instructions`, `cursor_rule`, `claude_hook`, `hermes_brief`).
- `parse_qwen_cmd(cmd_text: &str, cmd_path: &Path) -> Option<QwenLauncher>`: parses `open-hermes-qwen.ps1`, `-Engine`, and `-BasaltConfig` from `.cmd` files in `Desktop\Qwen4` (skipping `Stop Qwen` and `Engine only` helpers).
- `detect_agents(desktop_dir: &Path, home_dir: &Path) -> Vec<AgentProfile>`: returns discovered Qwen4/Hermes `.cmd` launchers plus Claude Code, Codex, and Cursor profiles.
- `upsert_hermes_mcp_yaml(yaml: &str, launch: &McpLaunch) -> String`: non-destructively adds or updates `mcp_servers.tool-shelf` inside a Hermes YAML config while preserving all other sections and comments.
- `build_launch_spec(profile: &AgentProfile, project_dir: &Path) -> LaunchSpec`: builds safe process execution args (`pwsh`/`powershell.exe -EncodedCommand` or direct executable + args) with zero shell interpolation bugs, passing `-Folder <project_dir>` for Qwen4/Hermes launchers.

### Part 3: `shelf_core::stack`
- `ProjectStack` stored at `<project>/.toolshelf/stack.json`:
  - `version`, `goal`, `project_name`, `updated_at`, `status` (`brainstorming` | `ready` | `active`)
  - `routes`: `Vec<RouteDecision>` (`area`, `choice`, `why`)
  - `stages`: `Vec<StackStage>` (`name`, `tools: Vec<StackTool>`, `gaps: Vec<String>`)
  - `skills`: `Vec<StackSkill>` (`name`, `yours`, `why`)
  - `reminders`: `ReminderOptions`
- `starter_stack(goal: &str, project_name: &str, today: &str, tools: &[Tool]) -> ProjectStack`: seeds stages from `plan_stack` + `recommend_skills` + always ensures `brainstorming` and `find-skills` appear when available on shelf or in user's skills.
- `export_project_files(stack: &ProjectStack, project_dir: &Path, tools: &[Tool], opts: &ReminderOptions, stamp: u64) -> Result<ExportSummary, String>`:
  - Creates `.toolshelf/backups/<stamp>/` before overwriting existing target files.
  - Writes `TOOL_STACK.md`, `AGENTS.md`, `CLAUDE.md`, `.cursor/rules/toolshelf.mdc`, `.claude/skills/.toolshelf-picks.json`, `.toolshelf/hermes-brief.md`, and optionally `.toolshelf/remind.ps1` + `.claude/settings.local.json` (`UserPromptSubmit` hook merging safely with existing settings).
  - Copies approved skills that have a `local_path` into `.claude/skills` / `.agents/skills` / `.cursor/skills` via `project::copy_skill` when requested.
  - Guarantees no absolute local PC paths appear in `TOOL_STACK.md`, `AGENTS.md`, `CLAUDE.md`, or `.cursor/rules/toolshelf.mdc`.

### Tauri Backend (`apps/toolshelf/src-tauri/src/`)
- `commands_extra.rs`: thin Tauri commands bridging `ingest`, `agents`, and `stack` to the UI, plus spawning the `stack` pop-out `WebviewWindow` (`440x860`, frameless, synced dark/light theme, positioned right side of primary monitor) and a background watcher thread emitting `stack-updated` when `.toolshelf/stack.json` changes.
- Re-uses `current_tools()`, `rescan_tools()`, `remember()`, `current_launch()`, and `router_start()` from `lib.rs`.
- Adds `add-tool-saved` / `stack-updated` events so main and side windows stay in sync.

### UI (`apps/toolshelf/ui/`)
- Top bar in `index.html`: adds **`+ Add tool`**, **`Link agent`**, and **`Start stack`** beside `Router`.
- `app-add.js`: **`+ Add tool`** modal (link/post input → Fetch info → optional AI auto-fill → editable preview → Save to shelf).
- `app-agents.js`: **`Link agent`** modal (detected launchers, custom launcher picker, default selector, anti-forget reminder toggles, Link MCP & Save).
- `stack.html` + `stack.js` + `stack.css`: pop-out **Stack Builder** window matching Darkroom / Contact Sheet styles with live sync dot, route decisions strip, stage cards (`On PC` / cost / `Mine` / `Gap` badges), quick shelf search to add tools manually, **Copy agent brief**, **Build Folder & Instructions**, and **Start Agent**.

## Verification
1. `cargo test --workspace` inside `apps/toolshelf`.
2. Verify no changes outside `Github-Tool-Index-size` and branch `feat/add-link-agent-stack-builder`.
3. `cargo build --release` check for `toolshelf` and `toolshelf-router` to confirm compilation succeeds cleanly.
