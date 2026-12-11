# Proposals

Ideas for later, and repos that are not in the shelf yet.
Nothing in this file was added to `tools.jsonl`. The maintainer decides what joins. To suggest a tool, open a **Suggest a tool** issue.

Checked against GitHub on Dec 8, 2026. "Active" here means the repo is not
archived and had a commit in the last few months. Stars are the count that day.

## Enhancements

**Ask in plain words.** A box at the top: "What are you trying to do?"
It searches `keywords`, `description`, and `how_used` the way `AGENTS.md`
tells an agent to, and shows three cards. The rest stay folded.

**Agent view.** A switch, `?for=agent`, that shows name, one line, repo,
and kind, plus a "Copy this for an agent" button. Hide the long description
until it is opened. Same file underneath.

**Refresh from GitHub, with a person in the loop.** A script checks each
`repo` for a rename, an archive flag, or a deleted repo, and writes a report.
It should not edit `tools.jsonl` by itself. The shelf already surfaces notes
that say deleted, archived, or dormant. A refresh would keep those notes true.

**Recently added.** When an entry joins the file, mark it "New" for a while,
using the date on the git commit that added the line. A "New" box would sit
next to the others.

**Health on the card.** Stars and the last commit, fetched when someone asks,
not on every page load. A quiet dot is enough: green for a commit this season,
amber for quiet, red for archived. Do not block the page on GitHub.

**Installed, per machine.** The inventory already wanted this, and it was
never guessed. A local file, not committed, could say Mac yes / PC no.
The card would read "On this Mac" or "Not checked". Empty means not checked.

**Needs a look.** One box that shows only entries with a warning note
(deleted, archived, dormant, duplicate, experimental). Open Higgsfield AI
and Open Generative AI are the same repo. The card can say "Same as …".

**Pinned views.** The address bar already saves a view. A few named links
would help: 3D, Pictures & video, Skills. They are bookmarks, not a second filter.

**Keep the install gate.** The page should never grow an Install button.
`AGENTS.md` still stands: recommend, and wait for the person's yes.

**AutoGen's successor.** `microsoft/autogen` is archived (last commit Nov 12, 2026,
about 62k stars). Microsoft now pushes
[microsoft/agent-framework](https://github.com/microsoft/agent-framework)
(active Dec 8, 2026, about 235 stars). It is real and new. It is not on the
add list below until it has been used, because the star count is still small.

## Repos worth adding

Each line is a repo that was not in the index on Dec 8, 2026, was not
archived, and had a recent commit. Categories use the shelf's plain words.
Connectors means MCP. Sandboxes and Memory would be new boxes if these join.

1. [pydantic/pydantic-ai](https://github.com/pydantic/pydantic-ai) — Agents. Typed Python agents across models, with voice and images. Active Dec 8, 2026. About 22k stars.
2. [huggingface/smolagents](https://github.com/huggingface/smolagents) — Agents. Small library where the agent writes code to take the next step. Active Dec 8, 2026. About 31k stars.
3. [google/adk-python](https://github.com/google/adk-python) — Agents. Google's toolkit to build, test, and ship agents. Active Dec 8, 2026. About 23k stars.
4. [mastra-ai/mastra](https://github.com/mastra-ai/mastra) — Agents. TypeScript framework for agents and AI apps. Active Dec 8, 2026. About 30k stars.
5. [aaif-goose/goose](https://github.com/aaif-goose/goose) — Agents. Local agent that installs, edits, and runs commands with any model. Active Dec 8, 2026. About 57k stars.
6. [anthropics/claude-code](https://github.com/anthropics/claude-code) — Agents. The terminal coding agent itself. The shelf has many Claude skills and not this repo. Active Dec 8, 2026. About 159k stars.
7. [anthropics/skills](https://github.com/anthropics/skills) — Skills. Anthropic's public Agent Skills collection. Active Dec 4, 2026. About 206k stars.
8. [SWE-agent/SWE-agent](https://github.com/SWE-agent/SWE-agent) — Agents. Takes a GitHub issue and tries to fix it with a model of your choice. Active Dec 8, 2026. About 21k stars.
9. [continuedev/continue](https://github.com/continuedev/continue) — Agents. Open-source coding agent in the editor. Active Dec 8, 2026. About 37k stars.
10. [PrefectHQ/fastmcp](https://github.com/PrefectHQ/fastmcp) — Connectors. The usual way to build an MCP server in Python. Active Dec 8, 2026. About 29k stars.
11. [modelcontextprotocol/servers](https://github.com/modelcontextprotocol/servers) — Connectors. The reference list of MCP servers. Active Dec 8, 2026. About 93k stars.
12. [mem0ai/mem0](https://github.com/mem0ai/mem0) — Memory. Drop-in memory so an agent keeps context between runs. Active Dec 8, 2026. About 70k stars.
13. [getzep/graphiti](https://github.com/getzep/graphiti) — Memory. A knowledge graph that updates as the agent works. Active Dec 8, 2026. About 33k stars.
14. [langfuse/langfuse](https://github.com/langfuse/langfuse) — Watching the work. Traces, evals, and prompts for agents. Self-host or cloud. Active Dec 8, 2026. About 38k stars.
15. [e2b-dev/E2B](https://github.com/e2b-dev/E2B) — Sandboxes. A locked-down computer where an agent can run real tools. Active Dec 8, 2026. About 15k stars.
16. [browserbase/stagehand](https://github.com/browserbase/stagehand) — The web. A browser SDK agents use to read and click sites. Active Dec 8, 2026. About 26k stars.
17. [vercel/ai](https://github.com/vercel/ai) — Agents. The TypeScript AI SDK for models, tools, and streaming UI. Active Dec 8, 2026. About 28k stars.
18. [unslothai/unsloth](https://github.com/unslothai/unsloth) — Models. Run and train local models, including image models such as FLUX. Active Dec 8, 2026. About 83k stars.
19. [sakalond/StableGen](https://github.com/sakalond/StableGen) — 3D. Generative texturing inside Blender. Not the same repo as TRELLIS.2. Last commit Nov 4, 2026. About 1.8k stars.
20. [mrdoob/three.js](https://github.com/mrdoob/three.js) — 3D. The JavaScript 3D library. lemo-opuscar and Pascal Editor use it; the library itself is not on the shelf. Active Dec 8, 2026. About 121k stars.

Skipped on purpose: Hunyuan3D-2 and Stable Fast 3D had no commit in 2026 after the spring or earlier, and Flowise is archived. ComfyUI-3D-Pack's last commit was Dec 29, 2025, so it is not listed as active.
