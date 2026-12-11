# GitHub Tools Inventory — Source Data
Prepared for Tyler Anderson / Anderson Photo Video
Source: Tyler's saved "github" Instagram collection on @andersonphotovideo (35 saves, scraped Nov 3, 2026; refreshed Nov 9, 2026 — 42 saves, 7 new, 0 removed; refreshed Nov 15, 2026 — 47 saves, 5 new, 0 removed). 141 distinct tools after duplicates merged. Descriptions are what the reels claimed — not independently verified or endorsed. **Refreshed Nov 28, 2026: every entry verified repo-by-repo against GitHub (connector + web fallback), 6 tools added from Tyler's recent work — 147 tools total. See the "Nov 28, 2026 refresh" section below. **Cross-checked Nov 28, 2026 against his saved Instagram videos (github + Ai + LEARN AI collections): 106 more tools added — 253 total — and the security shelf split three ways (defensive / offensive / OSINT). See the "Nov 28, 2026 update — Instagram video cross-check" section below.** **Description + keyword pass (Nov 28, 2026): every entry was deep-researched against its repo/product and now carries a researched description, a how-it's-used line, and a keyword set for semantic search — see the "Nov 28, 2026 — description + keyword research pass" section and `tool-keywords.json`.** **Category N added Nov 28, 2026 (Tyler's order, from his UGC LoRA research for ComfyUI): 4 LoRAs — 257 tools total. See the "Category N — LoRAs: UGC & ComfyUI" section and the "Nov 28, 2026 — Category N added" changelog below.**

## The plain-English key (this is the part that explains his confusion)

Tools come in different kinds, and ONLY some of them can change what an AI says:

1. **Skill / Plugin / Hook (Claude Code)** — a folder of instructions Claude loads in a session.
   - Effect on output: DIRECT. While it's loaded/active, it changes style, workflow, or rules.
   - Active when: the session/project where it's installed, or when you invoke it.
   - Examples in his list: superpowers, I Have ADHD, Headroom, Claude-Mem, tdd-guard.
2. **MCP server / context tool** — a bridge that gives an AI a new ability (drive a browser, query a memory graph of code).
   - Effect on output: DIRECT capability effect. The words don't change, the AI can suddenly DO more.
   - Active when: the MCP is connected in that app/session.
   - Examples: Playwright MCP, Codebase Memory MCP.
3. **Gateway / router / local runner** — decides WHICH model answers, or runs a model on his own machine.
   - Effect on output: DIRECT but invisible. Same prompt, different brain = different answer, different cost/tokens.
   - Active when: the app is pointed at that endpoint.
   - Examples: OmniRoute, FreeLLMAPI, LiteLLM, Switchyard, Ollama.
4. **Standalone app / platform** — a program he opens and uses on its own (a trading terminal, a meeting transcriber, a chat hub).
   - Effect on AI output: NONE by itself. It only matters if he opens it, or pastes/feeds its results into an AI.
   - Examples: Fincept Terminal, meetily, LibreChat, Invidious.
5. **Framework / library** — building blocks for someone writing code. Not a finished thing you "use."
   - Effect on output: NONE until it's built into an app/agent.
   - Examples: LangChain, CrewAI, Browser Use.
6. **Project / tutorial / reference collection** — reading material and build-alongs.
   - Effect on output: NONE. Knowledge only.
   - Examples: build-your-own-x, 33-js-concepts, System Design 101, h4cker.

Rule of thumb for the whole list: if it isn't a Skill, Plugin, Hook, MCP, or Gateway connected to the AI session he's in, it is NOT secretly changing his AI's answers.

## Dashboard / tracker design for the document

The document must let Tyler VISUALIZE his stack:
- A summary dashboard at the front: total tools, count by kind, count by category, count by effect level (Direct / Capability / None until used).
- One master tracker table per category with columns: Tool — Short description — Kind — Effect on output — Where it lives — Installed? — Active when — Last checked.
- Installed column starts as: "Yes — verified" (only where evidence exists), "Likely — check" (strong indirect evidence), or "To verify" (everything else). DO NOT guess installed status. Tyler estimates he already has 30–40% of these; the tracker + the scan prompt in the appendix are how that gets confirmed.
- A 15-minute verification checklist (see below).
- Traffic-light style effect labels in plain language: DIRECT / CAPABILITY / NONE UNTIL USED.

## Known / likely status from Winston's own records (evidence-based only)

- Heretic — YES, cloned. (Nov 28, 2026: the upstream repo p-e-w/heretic has since been ARCHIVED by its owner on GitHub.) Winston cloned p-e-w/heretic to his workspace on Oct 19, 2026 at Tyler's request. It's a standalone Python project for stripping refusals from open models. It is NOT a Claude skill and does not affect Muse/Winston output. Winston explained it but declined to run it to produce a decensored model.
- superpowers (obra/superpowers) — LIKELY ACTIVE in the Claude-on-PC workflow. Tyler instructed on Oct 23, 2026 that Superpowers skills be the working method in Claude Prompt #2 (brainstorm, spec, plan, test, review). Verify on the PC.
- claude-subconscious (letta-ai) — EVALUATED, not confirmed installed. It informed the ESP32 "subconscious layer" analysis (Prompt #4, Oct 23, 2026).
- Ollama — PLANNED, install not confirmed. Recommended as the MacBook (M2, 16GB) local brain for the ESP32 project; Tyler said he'd set it up himself.
- ESP32 iPhone Agent — NOT installed as far as Winston knows; flagged as directly relevant to Tyler's ESP32 companion project.
- Everything else — TO VERIFY using the checklist / scan prompt.

## Category A — Claude Code skills, plugins & session extensions
These are the ones that can directly change Claude's output while a session is running.
- andrej-karpathy-skills — Skill (one CLAUDE.md, four principles) — stops Claude overbuilding; affects every session in a project using it
  - Researched description (Nov 28, 2026): A single CLAUDE.md file derived from Andrej Karpathy's observations on LLM coding pitfalls. Its four principles — think before coding, simplicity first, surgical changes, and goal-driven execution — address wrong assumptions, overcomplicated code, and unrelated edits.
  - How it's used: A person adds the CLAUDE.md file to a project so Claude Code follows the four principles while coding.
  - Keywords: CLAUDE.md, coding guidelines, simplicity, overengineering prevention, surgical edits, goal-driven execution, assumptions, test-first verification, LLM coding pitfalls, prompt instructions
- awesome-claude-code — Reference index of skills, hooks, commands, orchestrators — no direct effect, it's a catalogue
  - Researched description (Nov 28, 2026): A hand-picked collection of resources for Claude Code, Anthropic's coding agent. It showcases skills, agents, status lines, developer tooling, and plugins, with an emphasis on code quality, security, and originality.
  - How it's used: A person browses the curated list to discover and choose Claude Code skills, plugins, and tools.
  - Keywords: curated list, awesome list, resource catalogue, directory, skills discovery, plugins, status lines, developer tooling, Claude Code ecosystem, recommendations
- Book to Skill — Tool that turns books into Claude Code skills — creates skills that then affect output
  - Researched description (Nov 28, 2026): Turns a technical book, document folder, or collection of sources into a unified agent skill usable in tools including Claude Code, Codex, and Copilot CLI. It supports formats such as PDF, EPUB, DOCX, Markdown, HTML, RTF, and MOBI and uses far fewer tokens than putting the whole book in context.
  - How it's used: A person feeds a book or documents in and gets a structured skill they can study, reference, and use while working.
  - Keywords: book conversion, PDF to skill, EPUB, document ingestion, knowledge extraction, study reference, agent skills standard, token reduction, technical books, MCP search
- brag — Skill — turns a side project into a 20-second launch video when invoked
  - Researched description (Nov 28, 2026): A Claude Code agent skill that turns the project you just created into a short, shareable launch video with one command. Its repo topics include HyperFrames and video generation, and web documentation describes a roughly 20-second output with plan, share copy, and rendered video.
  - How it's used: A person runs the brag command inside a finished project to generate its launch video.
  - Keywords: launch video, product demo video, HyperFrames, video generation, showcase, marketing video, share copy, project promotion, mp4 render, agent skill
- Claude Code Setup — Official Anthropic plugin — recommends hooks, skills, subagents, MCP servers for a project
  - Researched description (Nov 28, 2026): An official Anthropic plugin, in the claude-code-setup folder of the official plugins directory, that analyzes a codebase and recommends tailored Claude Code automations. It recommends the top 1-2 options in each category — MCP servers, skills, hooks, subagents, and slash commands — and is read-only.
  - How it's used: A person asks it to recommend automations or help set up Claude Code for a specific project.
  - Note: Plugin lives at plugins/claude-code-setup inside anthropics/claude-plugins-official
  - Keywords: setup recommender, automation recommendations, codebase analysis, hooks, MCP servers, subagents, slash commands, project configuration, Anthropic official plugin, read-only
- Claude-Mem — Plugin — gives Claude memory across sessions; affects continuity of future answers
  - Researched description (Nov 28, 2026): A persistent context system that captures everything an agent does during sessions, compresses it with AI, and injects relevant context back into future sessions. It works with Claude Code, OpenClaw, Codex, Gemini, Hermes, Copilot, OpenCode, and more, using SQLite and Chroma in its stack.
  - How it's used: A person installs it once and later coding sessions automatically start with relevant memory from earlier sessions.
  - Keywords: persistent memory, cross-session context, session capture, AI compression, context injection, SQLite, Chroma vector search, TypeScript plugin, long-term memory, continuity
- claude-squad — Orchestrator app — runs multiple Claude agents in parallel; affects workflow, not tone
  - Researched description (Nov 28, 2026): A terminal app, written in Go, that manages multiple AI terminal agents such as Claude Code, Codex, OpenCode, and Amp. Each task runs in its own tmux session and isolated git worktree so agents can work on multiple tasks simultaneously without conflicts.
  - How it's used: A person runs the cs command and creates, watches, and reviews parallel agent sessions from one terminal window.
  - Keywords: parallel agents, multi-agent terminal, tmux, git worktrees, TUI, Go CLI, task isolation, background tasks, Codex Gemini Aider, orchestration
- claude-subconscious — Background plugin — a subagent watches sessions and builds memory; can affect future prompts silently
  - Researched description (Nov 28, 2026): A Letta-based background agent that gives Claude Code a subconscious: it watches session transcripts, reads codebase files, and builds persistent memory over time. It then whispers guidance, patterns, and reminders back into Claude Code before prompts, without writing to CLAUDE.md.
  - How it's used: A person installs the plugin and sets a Letta API key, then works normally while the background agent learns and injects guidance.
  - Keywords: background agent, Letta, persistent memory, session transcripts, whisper guidance, context engineering, TypeScript, cross-session learning, memory blocks, subagent observer
- Clawd Actor — Novelty plugin — makes Claude act out what it's doing; visual only, no quality effect
  - Researched description (Nov 28, 2026): A Claude Code mod in which Clawd, the Claude Code mascot, acts out what Claude is doing on a small stage above the prompt, in animated scenes matched to the spinner word and running tool. It also keeps notes, todos, and reminders and provides a notebook pane.
  - How it's used: A person installs the plugin and watches the mascot animation while Claude works, using its notes and reminder features alongside.
  - Keywords: mascot animation, spinner scenes, terminal fun, Claude Code mod, pixel art, notes todos reminders, notebook pane, TypeScript plugin, visual companion, TUI
- Craft Anything — Plugin/tool — reads an app's compiled code so Claude Code can rebuild your own version
  - Researched description (Nov 28, 2026): An open-source clean-room engine in Rust for understanding how any website, app, or game works and crafting your own version. Pointed at a target, it studies the original with inspection tools, has a coding agent build a new project, then checks and refines the result against the original.
  - How it's used: A person points it at software they want to understand and describes what to build, and it produces a new version.
  - Keywords: reverse engineering, clean-room rebuild, clone an app, software inspection, Rust engine, website app game, reimplementation, coding agent build, comparison refinement, early alpha
- Diagram Design — Skill — renders editorial diagrams / technical illustrations in Claude workflows when invoked
  - Researched description (Nov 28, 2026): Editorial diagram design for Claude Code, Codex, GitHub Copilot, Cursor, and other agents, covering 52 diagram types. It produces self-contained HTML and SVG diagrams, positioned as an alternative to Mermaid output.
  - How it's used: A person asks their coding agent to render a technical or editorial diagram as HTML and SVG.
  - Keywords: diagrams, technical illustration, SVG, HTML rendering, data visualization, editorial design, 52 diagram types, Mermaid alternative, drawio, agent skill
- Fabric — Prompt framework — applies reusable AI prompt patterns to everyday tasks
  - Researched description (Nov 28, 2026): An open-source framework, written in Go, for augmenting humans using AI. It provides a modular system for solving specific problems using a crowdsourced set of reusable AI prompts, called patterns, that can be used anywhere.
  - How it's used: A person runs a Fabric pattern for a task such as summarizing or extracting ideas from content, via the CLI or a prompt.
  - Keywords: prompt patterns, reusable prompts, AI framework, Go, summarization, content extraction, crowdsourced prompts, CLI tool, human augmentation, modular system
- Flightdeck — Dashboard app — live dashboard of every AI agent you have running (closest thing in this list to the dashboard Tyler wants, but only for agents)
  - Researched description (Nov 28, 2026): A self-hosted observability and control plane for AI agents, run from one binary with a dashboard. It shows every LLM, tool, and MCP call as it happens, with token budgets, MCP policy controls, and a kill switch.
  - How it's used: A person starts Flightdeck and opens its local dashboard to see and control every agent running on the machine.
  - Note: Identity RESOLVED Nov 28, 2026: flightdeckhq/flightdeck is canonical (its pitch matches the inventory meaning verbatim); scasella/claude-flightdeck is a narrower Claude-Code-only terminal mod.
  - Keywords: agent observability, control plane, dashboard, agent monitoring, token budgets, MCP policy, kill switch, self-hosted, Python, LLM tool calls
- Hallmark — Skill — replaces generic AI-generated designs
  - Researched description (Nov 28, 2026): An anti-AI-slop design skill for Claude Code, Cursor, and Codex that refuses to look AI-generated. It builds pages from a catalog of fifty themes, lints the result in a real browser against machine-made design tells, and offers redesign and audit modes.
  - How it's used: A person asks it to build, redesign, or audit a page and gets a themed design checked against generic AI design patterns.
  - Keywords: web design, anti AI slop, design themes, landing page, CSS, design audit, redesign, browser linting, generic design replacement, UI craft
- hcom — Plugin — lets two Claude Code sessions message each other and wake each other up
  - Researched description (Nov 28, 2026): A Rust tool that lets AI agents message, watch, and spawn each other across terminals. It supports Claude Code, Codex, Antigravity CLI, Cursor CLI, OpenCode, Kilo, Pi, and Kimi, enabling inter-session communication and wake-up.
  - How it's used: A person runs agents in separate terminals and uses hcom so one session can message or wake another.
  - Keywords: agent messaging, inter-agent communication, multi-agent, cross-terminal, session wake, Rust CLI, orchestration, Claude Code hooks, agent spawning, watch sessions
- Headroom — Plugin/proxy — compresses context so fewer tokens are burned; can slightly change what the model sees **[Nov 28, 2026: repo moved chopratejas/headroom → headroomlabs-ai/headroom; old URL redirects]**
  - Researched description (Nov 28, 2026): A Python tool that compresses tool outputs, logs, files, and RAG chunks before they reach the LLM, claiming 20% fewer tokens for coding agents and 60-95% fewer for JSON with the same answers. It works as a library, a proxy, and an MCP server.
  - How it's used: A person puts Headroom in front of their agent as a proxy, library, or MCP server to cut token use.
  - Keywords: context compression, token optimization, context window, tool output compression, RAG chunks, MCP server, proxy, Python library, context engineering, cost reduction
- Humanizer — Skill/tool — makes AI content sound human
  - Researched description (Nov 28, 2026): An agent skill that removes signs of AI-generated writing from text. It works with agents including Claude Code, Codex, and Cursor as a humanize-AI-text writing tool.
  - How it's used: A person runs the skill on AI-written text to make it read more like human writing.
  - Note: Identity RESOLVED Nov 28, 2026: blader/humanizer is canonical (~74.7k stars; an agent skill that removes signs of AI-generated writing).
  - Keywords: humanize AI text, AI writing cleanup, natural writing, editing skill, ChatGPT Claude text, writing tools, prompt engineering, Python, agent skill, prose revision
- I Have ADHD — Skill/prompt style — forces AI to give the action first, in numbered steps, while loaded
  - Researched description (Nov 28, 2026): A skill for a coding assistant that stops it from burying the answer, producing ADHD-friendly output. Its README summarizes the change as: action first, steps numbered, and no filler closing lines.
  - How it's used: A person installs the skill so agent replies lead with the action in numbered steps instead of preamble.
  - Keywords: ADHD-friendly output, action first, numbered steps, concise answers, no preamble, readability, Claude Code plugin, productivity, output formatting, Python
- Impeccable — Skill — polishes AI-generated interfaces
  - Researched description (Nov 28, 2026): A design skill that gives a coding agent a design vocabulary for steering interface work. Its description frames it as steering with polish and bolder options, reviewing with critique and audit, and catching AI slop in interfaces before it ships.
  - How it's used: A person uses its commands while building a UI to polish, critique, and audit the interface design.
  - Keywords: UI polish, interface design, design critique, design audit, anti-slop, frontend design, agent skills, Rust, design vocabulary, ship quality
- Last 30 Days — Research skill/tool — discovers trends from the last month and feeds them into output
  - Researched description (Nov 28, 2026): An AI agent skill, written in Python, that researches any topic across Reddit, X, YouTube, Hacker News, Polymarket, and the web. It then synthesizes the findings into a grounded summary of the last month's activity.
  - How it's used: A person gives it a topic and gets a synthesized brief on what has been said about that topic in the last 30 days.
  - Keywords: trend research, last 30 days, Reddit X YouTube, Hacker News, Polymarket, social listening, topic synthesis, OSINT, Python agent skill, recent trends
- lemo-opuscar — Skill pack — gives Claude Code 59 film styles to draw, score, and narrate videos
  - Researched description (Nov 28, 2026): A toolbox of film styles made in code for Claude Code, with 99 ready-to-use styles plus the ability to make your own, according to the current repo description. Each style is a style prompt plus a demo film made entirely in code, with no video model, using tools such as Canvas, Three.js, and FFmpeg.
  - How it's used: A person picks a film style and has Claude draw, score, and narrate a video in that style entirely in code.
  - Note: Repo description currently says 99 ready-to-use styles, not 59
  - Keywords: film styles, AI short film, code-generated video, animation, motion graphics, Three.js WebGL, FFmpeg, text-to-speech narration, creative coding, JavaScript
- No AI Slop — Writing filter — removes 20+ AI writing clichés from text
  - Researched description (Nov 28, 2026): A tool that removes more than 20 patterns of AI slop from any piece of writing. It targets recognizable AI writing patterns and clichés in text.
  - How it's used: A person runs it on a draft to strip out AI-sounding phrases and patterns before publishing.
  - Keywords: AI writing clichés, text cleanup, editing, writing patterns, de-slop writing, prose revision, Python, AI-generated text, style fixing, draft polishing
- Ponytail — Skill/persona — makes Claude act like a senior developer assistant
  - Researched description (Nov 28, 2026): An agent skill that makes an AI agent think like the laziest senior developer in the room, on the premise that the best code is the code you never wrote. Its topics include YAGNI, prompt engineering, and Claude Code and Cursor rules.
  - How it's used: A person installs it so their coding agent defaults to the smallest, simplest solution instead of overbuilding.
  - Keywords: senior developer mindset, YAGNI, minimal code, simplicity, lazy engineering, overengineering prevention, JavaScript, agent skills, Cursor rules, prompt engineering
- REA — Agent skill — reverse engineering with agents
  - Researched description (Nov 28, 2026): A tool for reverse engineering anything with agents, from app behavior down to native binaries. Its topics span Android, security, MCP, and languages and runtimes including Python, Rust, Java, JavaScript, and C++.
  - How it's used: A person points REA's agents at an app or binary to work out how it behaves and how it is built.
  - Keywords: reverse engineering, binary analysis, app behavior, security research, agents, TypeScript, MCP, Android, decompilation, native binaries
- Scientific Agent Skills — Skill pack — 160+ skills that turn a general agent into a research assistant
  - Researched description (Nov 28, 2026): A library of 177 ready-to-use validated agent skills plus over 100 scientific databases, intended to turn any AI agent into an AI scientist. It covers biology, chemistry, medicine, and drug discovery and is compatible with Cursor, Claude Code, Codex, and the open Agent Skills standard.
  - How it's used: A person installs the skills their agent needs for a research task in areas such as genomics, bioinformatics, or drug discovery.
  - Note: Repo description currently says 177 skills, updated from 160+
  - Keywords: scientific research, AI scientist, bioinformatics, chemoinformatics, drug discovery, genomics, clinical research, scientific databases, Python skills library, data analysis
- superpowers — Skill pack / workflow — brainstorm, spec, plan, test, review; see Known Status (likely in Claude PC workflow)
  - Researched description (Nov 28, 2026): A complete software development methodology for coding agents, built on composable skills and instructions that make the agent use them. Its workflow teases out a spec through brainstorming, produces an implementation plan emphasizing red/green TDD, YAGNI, and DRY, then runs subagent-driven development with review.
  - How it's used: A person installs it and their coding agent automatically follows the brainstorm, spec, plan, test, and review workflow when building.
  - Keywords: software development methodology, brainstorming, specification, implementation planning, TDD, code review, subagent-driven development, skills framework, SDLC, Shell
- Task Observer — Plugin — learns your style in the background and improves your other skills over time
  - Researched description (Nov 28, 2026): A meta-skill, named task-observer in the repo, that builds and improves all your other skills, including itself. It turns the corrections, judgement calls, and repeated workflows of sessions into small skill updates and new skill candidates, each with evidence and a reason, and nothing changes a skill until you approve it.
  - How it's used: A person installs and activates it, then reviews and approves the skill improvements it proposes from watching their sessions.
  - Note: Skill lives inside rebelytics/one-skill-to-rule-them-all as task-observer
  - Keywords: meta-skill, skill improvement, skill creation, session observation, learning your style, augmented expertise, approval workflow, Markdown, Claude Code skill, self-improving skills
- tdd-guard — Hook/guard — blocks a commit if the tests didn't run; a workflow gate, not a style change
  - Researched description (Nov 28, 2026): Automated test-driven development enforcement for Claude Code, written in TypeScript. It blocks implementation without a failing test first, prevents code beyond current test requirements, and integrates lint rules for refactoring; the README notes it has grown into a successor tool called Probity.
  - How it's used: A person installs the plugin and sets up its test reporter so Claude Code is blocked when it tries to skip the test-first step.
  - Note: Enforces test-first before implementation, not specifically a commit block
  - Keywords: TDD enforcement, test-first, Claude Code hook, blocking validation, code quality, TypeScript, test frameworks, minimal implementation, lint integration, agentic coding
- UI/UX Pro Max — Skill — generates UI designs
  - Researched description (Nov 28, 2026): An AI skill, written in Python, that provides design intelligence for building professional UI/UX across multiple platforms. Its topics include React, Tailwind CSS, HTML5, landing pages, and mobile UI, and it works with agents including Claude Code, Codex, Copilot, and Cursor.
  - How it's used: A person invokes the skill while building an interface to generate a professional UI/UX design.
  - Keywords: UI design generation, UX design, design intelligence, React, Tailwind CSS, landing page, mobile UI, frontend, Python skill, multi-platform design

## Category B — Model gateways, local runners & AI platforms
These decide which brain answers, what it costs, or are standalone AI brains of their own.
- FreeLLMAPI — Gateway — one OpenAI-compatible endpoint routing across free LLM tiers; claims ~7 billion free tokens/month
  - Researched description (Nov 28, 2026): A service that puts many free LLM providers and model endpoints behind one OpenAI-compatible /v1 endpoint, with smart routing, automatic failover, and encrypted keys. The repo states it is for personal experimentation only.
  - How it's used: A person points their app at its single endpoint and lets it route requests across free model tiers.
  - Note: Repo states personal experimentation only.
  - Keywords: free llm api, openai compatible endpoint, model routing failover, free tier aggregation, api gateway, llm proxy, rate limit workaround, model endpoints
- Invidious — Standalone app — YouTube with zero ads, zero tracking, no account; no AI output effect
  - Researched description (Nov 28, 2026): An alternative front-end to YouTube. It lets users watch YouTube videos through a lighter interface without needing the standard YouTube site.
  - How it's used: A person opens an Invidious instance in their browser and searches for and watches YouTube videos there.
  - Keywords: youtube alternative frontend, privacy viewing, no ads tracking, self hosted video, youtube proxy, lightweight interface, open source video
- LibreChat — Self-hosted app — one chat hub that runs every major AI model, your data stays yours **[Nov 28, 2026: repo moved danny-avila/LibreChat → LibreChat-AI/LibreChat]**
  - Researched description (Nov 28, 2026): An open-source, self-hostable enhanced ChatGPT-style chat app with agents, MCP, skills, artifacts, code interpreter, multi-user auth, and model switching across many providers including OpenAI, Anthropic, Azure, Groq, Mistral, and Gemini. It is an active project.
  - How it's used: A person self-hosts LibreChat and uses it as one chat interface for many different AI models and providers.
  - Keywords: self hosted chat, multi model chat ui, chatgpt clone, agents mcp skills, model switching, openai anthropic gemini, code interpreter, multi user auth
- LiteLLM — Gateway/library — one Python SDK to call 100+ LLM providers in OpenAI format
  - Researched description (Nov 28, 2026): An AI gateway with a Rust core and Python SDK that calls 100+ LLM APIs in OpenAI or native format, with cost tracking, guardrails, load balancing, and logging. It supports providers such as Bedrock, Azure, OpenAI, Anthropic, Vertex AI, and vLLM.
  - How it's used: A developer imports the Python SDK or runs the gateway proxy and calls any supported provider through one OpenAI-style interface.
  - Keywords: llm gateway, python sdk, openai format unified api, 100+ providers, cost tracking, load balancing, guardrails logging, model proxy, bedrock azure vertex
- Locally Uncensored — Standalone local app — AI chat, coding agents, image and video generation on your own computer
  - Researched description (Nov 28, 2026): An all-in-one local AI studio desktop app for Windows and Linux combining chat, image and video generation, and a coding agent. It is free and open source and needs no Docker, terminal, or cloud.
  - How it's used: A person installs the desktop app and runs chat, image/video generation, and coding agents locally on their own computer.
  - Keywords: local ai app, desktop ai studio, offline chat, image video generation local, coding agent local, no cloud, windows linux app, uncensored local models
- Ollama — Local runner app — runs LLMs locally on your own machine; see Known Status (planned for MacBook)
  - Researched description (Nov 28, 2026): A tool to get up and running with large language models locally, supporting models such as Kimi, GLM, MiniMax, DeepSeek, gpt-oss, Qwen, and Gemma. It downloads and runs models on your own machine.
  - How it's used: A person installs Ollama, pulls a model, and runs or serves it locally from the command line or its API.
  - Keywords: run llm locally, local models, offline inference, model download runner, qwen deepseek gemma, local ai server, self hosted llm, mac windows linux
- OmniRoute — Gateway — connects Claude Code to 200+ AI providers and auto-switches when a limit is hit
  - Researched description (Nov 28, 2026): A free, MIT-licensed AI gateway with one endpoint connecting to many providers and models (the repo cites 375 providers and 1,400+ models), with quota-aware auto-fallback when limits are hit. It works with Claude Code, Codex, Cursor, OpenCode, Cline, and Copilot.
  - How it's used: A person points their coding tool at OmniRoute's endpoint and lets it switch providers automatically when a quota or limit is reached.
  - Keywords: ai gateway, provider routing, quota auto fallback, claude code providers, multi model endpoint, free models access, token compression, mcp a2a, coding tool proxy
- Onyx — Self-hosted platform — agentic RAG, deep research, custom agents, web search, code execution, 50+ connectors
  - Researched description (Nov 28, 2026): An open-source, self-hosted AI platform — described as a context layer powered by all your apps — offering AI chat that works with every LLM, plus agentic search and connectors to workplace tools. It brings team and app data into LLM answers.
  - How it's used: A team self-hosts Onyx, connects its apps and documents, and employees chat and search across that connected knowledge.
  - Keywords: self hosted ai platform, enterprise search, agentic rag, deep research, custom agents, workplace connectors, team knowledge chat, context layer
- Open Notebook — Standalone app — private local research assistant built from your own PDFs, videos, and notes
  - Researched description (Nov 28, 2026): An open-source, privacy-focused alternative to Google's NotebookLM, described as an open implementation with more flexibility and features. It is a research assistant built from your own sources such as PDFs, videos, and notes.
  - How it's used: A person adds their documents and media to a notebook and chats with, summarizes, and generates content from those sources locally.
  - Keywords: notebooklm alternative, research assistant, pdf chat, private local research, source grounded notes, document summarization, podcast generation, self hosted
- Open WebUI — App — chat interface for local models
  - Researched description (Nov 28, 2026): A user-friendly AI interface that supports Ollama and OpenAI-compatible APIs. It provides a self-hosted web chat front-end for local and remote models.
  - How it's used: A person runs Open WebUI, connects it to Ollama or an API, and chats with models through its web interface.
  - Keywords: chat interface, ollama frontend, self hosted chat ui, openai api frontend, local model webui, ai chat web app, rag chat
- OpenClaude — Coding agent app — Claude Code experience that runs on any model, including free local ones
  - Researched description (Nov 28, 2026): An open-source coding-agent CLI for cloud and local model providers, keeping one terminal-first workflow — prompts, tools, agents, MCP, slash commands, and streaming output — across backends. It supports OpenAI-compatible APIs, Gemini, GitHub Models, Codex, and Ollama.
  - How it's used: A person runs OpenClaude in the terminal as a Claude Code-style coding agent powered by whichever model provider they choose, including free local ones.
  - Keywords: claude code alternative, coding agent cli, any model backend, terminal agent, ollama coding, openai compatible agent, mcp slash commands, open source agent
- opencode — Coding agent app — open-source AI coding agent, pitched as a Cursor killer **[Nov 28, 2026: repo moved sst/opencode → anomalyco/opencode. Caution: the separate opencode-ai/opencode repo is archived — that is NOT this project]**
  - Researched description (Nov 28, 2026): The open-source AI coding agent. It is a terminal-based agent for writing and editing code with LLM providers.
  - How it's used: A developer runs opencode in their project terminal and directs it to build, edit, and explain code.
  - Note: This is anomalyco/opencode; opencode-ai/opencode is a different, archived repo.
  - Keywords: open source coding agent, terminal ai coder, ai pair programmer, cli agent, code generation editing, developer tool, llm coding assistant
- RAGFlow — Platform/engine — RAG system for document question-answering
  - Researched description (Nov 28, 2026): A Retrieval-Augmented Generation engine that the repo describes as having grown into an agent-native database and context infrastructure. It focuses on document understanding and question-answering over your own files.
  - How it's used: A person ingests documents into RAGFlow and builds RAG chatbots or agents that answer questions grounded in those documents.
  - Keywords: rag engine, document question answering, retrieval augmented generation, context infrastructure, knowledge base chat, document parsing, vector search, enterprise rag
- Switchyard — Router (NVIDIA) — sends easy agent calls to cheap models; claims big cost cuts in its own eval
  - Researched description (Nov 28, 2026): An NVIDIA NeMo router that lets LLM applications route traffic across models and providers while preserving native OpenAI and Anthropic API compatibility. It enables flexible model selection, benchmarking, and cost/performance optimization.
  - How it's used: A developer puts Switchyard in front of their model calls so easy or cheap-suitable requests go to cheaper models and harder ones to stronger models.
  - Keywords: model router, nvidia nemo, cost optimization routing, openai anthropic compatible, llm traffic routing, cheap model selection, benchmarking providers, inference gateway
- Vane — Self-hosted app — AI search engine, pitched as a Perplexity killer
  - Researched description (Nov 28, 2026): A privacy-focused AI answering engine that runs entirely on your own hardware, combining web knowledge with local LLMs via Ollama and cloud providers such as OpenAI, Claude, and Groq, and delivering answers with cited sources. It was formerly called Perplexica.
  - How it's used: A person self-hosts Vane and uses it as a private AI search engine that answers questions with citations.
  - Keywords: self hosted ai search, perplexica successor, ai answering engine, cited sources search, privacy search, ollama web search, perplexity alternative, local llm search
- Dify — Platform — full-stack platform for building AI apps
  - Researched description (Nov 28, 2026): A platform for building agentic workflows and RAG pipelines with broad AI model and tool support on one collaborative workspace. It deploys on cloud, VPC, or self-hosted, so teams can move from prototype to production without rebuilding the stack.
  - How it's used: A person uses Dify's visual builder to assemble an AI app or workflow, connect models and knowledge, and deploy it.
  - Keywords: ai app builder, agentic workflow platform, rag pipeline, llm app development, visual workflow builder, self hosted ai platform, prototype to production, chatbot builder

## Category C — Agents, multi-agent frameworks, MCP & context tools
- Agency Agents — Agent pack — 232 specialist agents across 16 domains, callable by name
  - Researched description (Nov 28, 2026): Agency Agents is a collection of specialized AI agent personas — each a crafted Markdown file with identity, workflows, deliverables, and success metrics — organized into divisions such as engineering, design, marketing, sales, product, security, and finance. A companion desktop app and installers place the roster into tools like Claude Code, Cursor, Codex, and Gemini CLI.
  - How it's used: A person installs the roster into their coding tool and calls a named specialist agent, such as a frontend developer or outbound strategist, for a task.
  - Keywords: agent personas, specialist agents, prompt library, Markdown agent files, Claude Code, roster, divisions, system prompts, expert roles, agent catalog
- Agent Reach — Tool — gives AI agents internet access across 13 platforms without paid APIs
  - Researched description (Nov 28, 2026): Agent Reach gives AI agents access to parts of the internet they cannot reach on their own, across platforms such as X, Reddit, YouTube, Bilibili, XiaoHongShu, LinkedIn, and GitHub. It installs, configures, and health-checks the upstream CLI tools behind each platform so an agent can search and read them, largely without paid APIs.
  - How it's used: A person installs it once, then their agent uses its channels to search and read those platforms through one command set.
  - Keywords: internet access for agents, web scraping, social platforms, Reddit, YouTube transcripts, X Twitter, login-walled content, CLI tools, structured data, agent tooling
- Agent Zero — Framework — autonomous AI agent framework
  - Researched description (Nov 28, 2026): Agent Zero is an open-source AI agent framework that gives an agent its own sandboxed Linux workspace with a terminal, browser, and desktop apps. It is a general-purpose, customizable personal assistant framework in which agents can spawn subordinate agents to break down and solve subtasks.
  - How it's used: A person installs it via the A0 Launcher or Docker, opens the web UI, and gives the agent tasks to research, code, and produce documents.
  - Keywords: autonomous agent, agent framework, Linux sandbox, Docker, personal assistant, multi-agent cooperation, browser automation, code execution, web UI, self-hosted
- agenticSeek — Agent app — fully local autonomous agent, pitched as a Manus killer
  - Researched description (Nov 28, 2026): AgenticSeek is a fully local, open-source autonomous agent presented as a private alternative to Manus AI. It runs on your own hardware with local models (via providers such as Ollama or LM Studio) and can browse the web, write and run code, and plan tasks, with voice interaction in progress.
  - How it's used: A person clones the repo, starts its Docker services, and talks or types tasks to it through its CLI while everything runs on their machine.
  - Keywords: local agent, autonomous assistant, Manus alternative, privacy, offline, web browsing, coding agent, Ollama, voice enabled, Python, self-hosted
- Codebase Memory MCP — MCP server — loads your repo into a knowledge graph your agent can query instantly
  - Researched description (Nov 28, 2026): Codebase Memory MCP is a local MCP server that indexes a codebase into a persistent knowledge graph of functions, classes, call chains, routes, and cross-service links, using tree-sitter parsing across many languages. Coding agents query the graph through its MCP tools for structural search, tracing, and architecture questions instead of re-reading files.
  - How it's used: A person installs the binary, runs its install step to wire it into their coding agent, and the agent queries the graph while working in the repo.
  - Keywords: MCP server, knowledge graph, code intelligence, tree-sitter, codebase indexing, call graph, structural search, agent context, local, C
- CrewAI — Framework — building multi-agent AI crews
  - Researched description (Nov 28, 2026): CrewAI is an open-source Python framework for building production-ready multi-agent workflows. It offers Crews — teams of role-based AI agents with goals and tools that collaborate autonomously — and Flows, event-driven automations that give precise control and can call Crews.
  - How it's used: A person installs the Python package, scaffolds a project with the crewai CLI, defines agents and tasks in YAML and Python, and runs the crew.
  - Keywords: multi-agent framework, Python, agent crews, role-based agents, orchestration, event-driven flows, automation, task delegation, LLM agents, workflow
- Graft — Context tool — maps your codebase so agents stop re-exploring it every task
  - Researched description (Nov 28, 2026): Graft, now renamed Trail-Code, is a context layer for coding agents: its graft map parses a repo with tree-sitter into an index of every file, function, and caller so agents see what a change can break. It also stores team learnings — decisions and lessons from past sessions — and wires into Claude Code, Cursor, Codex, and other agents.
  - How it's used: A person installs the CLI with npm, runs trail init in a repo, and their coding agents pick up the code map and learnings automatically.
  - Note: renamed from Graft to Trail-Code; graft commands still work per repo README
  - Keywords: codebase map, agent context, tree-sitter, call graph, shared memory, coding agents, CLI, repo index, learnings, impact analysis
- LangChain — Framework — the big LLM application framework
  - Researched description (Nov 28, 2026): LangChain is a framework for building agents and LLM-powered applications, chaining together interoperable components and third-party integrations behind standard interfaces for models, embeddings, and vector stores. Its ecosystem includes LangGraph for controllable agent workflows and LangSmith for observability and deployment tooling.
  - How it's used: A person installs the Python (or JS/TS) package and composes models, tools, and retrievers in code to build an LLM app or agent.
  - Keywords: LLM framework, agent engineering, Python, chains, RAG, integrations, LangGraph, embeddings, vector stores, application development
- OpenHands — Agent — autonomous AI software developer **[Nov 28, 2026: repo moved All-Hands-AI/OpenHands → OpenHands/OpenHands]**
  - Researched description (Nov 28, 2026): OpenHands (formerly OpenDevin) is an open-source platform for AI software developer agents that interact with the world like a human developer: writing code, using a command line, and browsing the web. Agents run in sandboxed Docker runtimes, are model-agnostic, and can be driven from its web UI (Agent Canvas), CLI, or automations triggered from tools like GitHub and Slack.
  - How it's used: A person runs it locally with Docker or in the cloud, picks a model, and assigns it software tasks such as fixing issues or building features.
  - Keywords: autonomous software developer, coding agent, agent platform, sandbox, Docker, SWE-bench, model-agnostic, web UI, software engineering, open source
- Ruflow — Multi-agent orchestrator — coordinates 60+ agents across research, coding, testing, review, with model routing
  - Researched description (Nov 28, 2026): Ruflow (repo spelled ruflo) is an agent meta-harness for Claude Code and Codex that deploys multi-agent swarms and coordinates autonomous workflows. Installing it adds its agents, hooks, memory, and MCP server to a project, with features the repo lists as adaptive memory, self-learning, federation, and vector RAG integration.
  - How it's used: A person runs npx ruflo init in a project, then asks Claude Code or Codex to run a task as a coordinated swarm.
  - Keywords: multi-agent orchestration, swarms, agent harness, Claude Code, Codex, MCP server, agent memory, federation, workflow coordination, TypeScript

## Category D — Browser, scraping & web data
- Browser Use — Framework/tool — lets AI agents drive a web browser (119k stars per the reel)
  - Researched description (Nov 28, 2026): An open-source Python library that lets AI agents control a web browser to complete tasks on websites. It also offers a cloud service with stealth browsers and a hosted agent API.
  - How it's used: A developer installs the Python library and gives an LLM agent a task in plain language, and the agent navigates and interacts with websites to do it.
  - Keywords: browser automation, AI agent, web automation, headless browser, Playwright, Python, LLM, web scraping, computer use, stealth browser, CDP, agent API
- Camofox Browser — Browser for agents — stealth headless browser that makes AI agents hard to detect, claims ~90% cost cut
  - Researched description (Nov 28, 2026): A stealth headless browser server for AI agents, built on Camoufox, a Firefox fork that spoofs browser fingerprints at the C++ level to bypass Cloudflare and bot detection. It wraps that engine in a REST API with accessibility snapshots and stable element references, as a drop-in Puppeteer/Playwright replacement.
  - How it's used: You run the server (npm start, port 9377) and point your AI agent or scraper at its REST or MCP tools to browse sites that normally block bots.
  - Keywords: stealth browser, anti-detection, bot detection bypass, fingerprint spoofing, headless Firefox, Camoufox, AI agent browsing, web scraping, Cloudflare, REST API, MCP, Playwright alternative
- changedetection.io — Standalone app — watches websites and alerts you when they change
  - Researched description (Nov 28, 2026): A self-hosted tool that monitors web pages, PDFs, and JSON APIs on a schedule and sends alerts when their content changes. It is used for price-drop and restock alerts, content-change tracking, and website defacement monitoring, with notifications via email, Discord, Slack, Telegram, and webhooks.
  - How it's used: You add the URLs you want watched, optionally target a specific part of the page, and get a notification with a diff when something changes.
  - Keywords: website change detection, page monitoring, price drop alerts, restock alerts, web page watcher, diff alerts, self-hosted, Python, notifications, defacement monitoring, JSON API monitoring, Playwright fetcher
- Crawl4AI — Crawler framework — web crawler built for AI and RAG pipelines
  - Researched description (Nov 28, 2026): An open-source Python web crawler and scraper that turns websites into clean, LLM-ready Markdown and structured JSON for RAG, AI agents, and data pipelines. It supports deep and adaptive crawling, LLM-based extraction, and an MCP server, and is also offered as a hosted cloud API.
  - How it's used: A developer installs it with pip or Docker and calls its Python API or CLI to crawl pages and feed the cleaned output to an LLM or RAG system.
  - Keywords: web crawler, web scraping, LLM-ready Markdown, RAG, structured extraction, AI agents, data pipelines, Python, deep crawl, MCP, Playwright, Apache-2.0
- Playwright MCP — MCP server (Microsoft) — lets Claude drive a real browser: click, fill, scrape
  - Researched description (Nov 28, 2026): Microsoft's Model Context Protocol server that gives LLMs browser automation capabilities through Playwright. It lets models interact with web pages using structured accessibility snapshots instead of screenshots or vision models.
  - How it's used: You add it to an MCP client such as VS Code, Cursor, or Claude with npx @playwright/mcp, then ask the model to navigate, click, and fill pages.
  - Keywords: MCP server, Model Context Protocol, browser automation, Playwright, LLM tools, accessibility snapshot, web testing, click and fill, Node.js, Microsoft, agent browsing, scraping
- Scrapling — Scraping framework — adaptive web scraping (also pitched as a sellable "lead machine")
  - Researched description (Nov 28, 2026): A Python web scraping framework covering everything from a single request to full-scale concurrent crawls, with stealth fetchers that handle JavaScript rendering and anti-bot systems. Its parser is adaptive: it learns element locations and relocates them when a website's structure changes, and it ships spiders, proxy rotation, a CLI, and an MCP server.
  - How it's used: A developer imports its fetchers or spider classes in Python, or uses its CLI or MCP server, to extract data from websites.
  - Keywords: web scraping, adaptive parsing, Python framework, stealth fetcher, anti-bot bypass, Cloudflare, crawler spiders, proxy rotation, data extraction, Playwright, MCP server, CSS XPath selectors

## Category E — Video, image & creative
- ArtCraft — Standalone app/tools — open-source creative tools for photo, video, vector design
  - Researched description (Nov 28, 2026): An open-source desktop app described by its repo as an IDE for interactive AI image and video creation, for artists, designers, and filmmakers. It lets users compose in 2D, stage scenes in 3D, pose characters, and generate with many image, video, music, and 3D models from multiple providers.
  - How it's used: An artist opens the app, prompts or stages a scene with its canvas and 3D tools, picks a model, and generates and refines images or video.
  - Keywords: AI image generation, AI video creation, creative studio, 3D scene staging, character posing, compositing, filmmaking, design tools, text to image, image to video, desktop app, open source
- AutoClip_mvp — Tool — auto-clips video highlights to sell to creators
  - Researched description (Nov 28, 2026): AutoClip is an AI-powered video clipping and highlight generation tool: it downloads or takes in long videos (including from Bilibili and YouTube), analyzes them with an LLM, scores segments, and cuts highlight clips with generated titles and compilations. This MVP repo is the earlier version; the author continues the project as zhouxiaoka/autoclip.
  - How it's used: A creator feeds it a long video or video link and gets automatically cut, titled highlight clips and suggested collections out.
  - Note: dormant MVP; author's successor repo is zhouxiaoka/autoclip
  - Keywords: video highlights, auto clipping, AI video editing, short clips, content repurposing, Qwen, transcription, Python, Bilibili, YouTube, highlight scoring, compilations
- HeyGem (Duix-Avatar) — App — talking-avatar video generator, pitched as a HeyGen killer
  - Researched description (Nov 28, 2026): Duix.Avatar (formerly HeyGem) is a free, open-source AI avatar project from Duix.com: a fully offline video synthesis tool that clones a person's appearance and voice from a short training video. The cloned avatar is then driven by text or voice to produce lip-synced talking videos, deployed locally with Docker on Windows or Ubuntu.
  - How it's used: You record a short video of yourself, train the avatar locally, then type text or supply audio and it generates a video of your avatar speaking it.
  - Note: HeyGem renamed to Duix.Avatar
  - Keywords: digital human, AI avatar, talking head, voice cloning, lip sync, video synthesis, offline, text to speech, Docker, virtual presenter, HeyGen alternative, avatar video
- Hyperframes — Tool (HeyGen) — turns plain HTML into an MP4 video
  - Researched description (Nov 28, 2026): HeyGen's open-source framework that renders plain HTML, CSS, and animation into deterministic MP4 video, with the tagline 'Write HTML. Render video. Built for agents.' A headless browser seeks each composition frame by frame and FFmpeg encodes the result, with no build step and no React required.
  - How it's used: You or an AI agent write an HTML composition with timing attributes, preview it in a browser, then run the HyperFrames CLI to render an MP4.
  - Keywords: HTML to video, programmatic video, MP4 rendering, deterministic render, AI agents, HeyGen, FFmpeg, headless Chrome, GSAP animation, TypeScript, no build step, Remotion alternative
- MuMuAINovel — App — AI assistant for mass-writing novels and plots
  - Researched description (Nov 28, 2026): An AI-powered novel writing assistant: a self-hosted web app (FastAPI backend, React frontend) that helps authors generate outlines, characters, and world settings and write chapters using OpenAI, Gemini, or Claude models. It manages chapters, foreshadowing, and character relationships, storing projects in PostgreSQL with multi-user support.
  - How it's used: A writer runs it with Docker, connects an AI provider API key, sets up a story's outline and characters, then generates, edits, and polishes chapters in the app.
  - Keywords: novel writing, AI fiction, story generation, outlines, character management, world building, chapter writing, FastAPI, React, self-hosted, creative writing, GPL-3.0
- Open Generative AI — Studio app — one studio with 200–400+ image and video models **[Nov 28, 2026: repo is Anil-matcha/Open-Generative-AI, now advertising 800+ models]**
  - Researched description (Nov 28, 2026): A free, open-source, self-hosted studio app for AI image and video generation, powered by the Muapi.ai API, offering hundreds of models across studios for image, video, audio, lip sync, and cinema. It supports text-to-image, image-to-image, text-to-video, and image-to-video with models such as Flux, Kling, Sora, and Veo, as a web app or desktop download.
  - How it's used: You open the hosted version or install the app, enter a Muapi API key, pick a studio and model, and generate images or videos from prompts or reference media.
  - Keywords: AI image generation, AI video generation, multi-model studio, text to image, text to video, lip sync, Flux, Kling, Sora, Veo, Next.js, Muapi
- Open Higgsfield AI — Studio app — self-hosted video/image studio with 200+ models **[Nov 28, 2026: RENAMED / DUPLICATE — Anil-matcha/Open-Higgsfield-AI was renamed to Anil-matcha/Open-Generative-AI, so this entry and Open Generative AI above are the SAME repo. Both entries kept for the record]**
  - Researched description (Nov 28, 2026): A free, open-source, self-hosted studio app for AI image and video generation, powered by the Muapi.ai API, offering hundreds of models across studios for image, video, audio, lip sync, and cinema. It supports text-to-image, image-to-image, text-to-video, and image-to-video with models such as Flux, Kling, Sora, and Veo, as a web app or desktop download.
  - How it's used: You open the hosted version or install the app, enter a Muapi API key, pick a studio and model, and generate images or videos from prompts or reference media.
  - Note: duplicate of Open Generative AI — same repo
  - Keywords: AI image generation, AI video generation, multi-model studio, text to image, text to video, lip sync, Flux, Kling, Sora, Veo, Next.js, Muapi
- OpenMontage — Workflow — turns your coding agent into a full video production workflow
  - Researched description (Nov 28, 2026): An open-source agentic video production system that turns an AI coding assistant into a full video production studio, with multiple named production pipelines, dozens of tools, and hundreds of agent skills. The agent runs a staged workflow — research, proposal, script, scene plan, assets, edit, compose — with human approval gates, rendering via Remotion or HyperFrames.
  - How it's used: You clone it, open it in Claude Code, Cursor, or another coding agent, describe the video you want in plain language, and approve each production stage.
  - Keywords: agentic video production, AI coding assistant, video pipelines, script to video, Remotion, HyperFrames, stock footage montage, narration, subtitles, Python, FFmpeg, faceless video
- PersonaLive — Tool — real-time portrait generation for AI livestream influencers (note: a commenter flagged academic-only licensing — check before commercial use)
  - Researched description (Nov 28, 2026): PersonaLive is a research framework (CVPR 2026 paper) for expressive portrait image animation for live streaming: a real-time, streamable diffusion model that animates a single portrait image into long, talking-head video driven by a reference performance. It runs on a consumer GPU (about 12 GB VRAM) and offers offline generation and an online WebUI streaming mode.
  - How it's used: You clone the repo, load a portrait image plus a driving video or live input, and run the offline script or the WebUI to animate the portrait in real time.
  - Note: academic research project (CVPR 2026 paper code); check model-weight licensing before commercial use
  - Keywords: portrait animation, talking head, live streaming avatar, diffusion model, real-time generation, face animation, driving video, Python, research code, CVPR, virtual influencer, WebUI
- ppt-master — Tool — turns content into presentation decks
  - Researched description (Nov 28, 2026): An AI workflow that turns documents or topics into real, native PowerPoint decks: editable .pptx files with native shapes, transitions and animations, data-backed charts and tables, and audio narration from speaker notes. It runs locally inside an agent-capable AI tool and can also fill or restyle an existing .pptx template.
  - How it's used: You give an AI agent such as Claude Code a PDF, document, or topic and ask for a deck, and it generates an editable .pptx on your machine.
  - Keywords: PowerPoint generation, presentation decks, PPTX, documents to slides, native shapes, charts and tables, speaker notes narration, agent skill, Python, slide templates, editable slides, Claude Code
- Presenton — App — open-source presentation maker, pitched as a Gamma killer
  - Researched description (Nov 28, 2026): An open-source AI presentation generator and presentation API that creates editable presentations from prompts, documents, and data, exporting to PowerPoint, PDF, and PNG. It can be self-hosted with Docker, run as a desktop app, or called over its API and built-in MCP server, using your own model provider keys or local models via Ollama.
  - How it's used: You run it locally or in Docker, type a prompt or upload a document, edit the generated deck in the browser, and export it as PPTX or PDF.
  - Keywords: AI presentations, slide generator, pitch decks, PPTX export, presentation API, self-hosted, Gamma alternative, MCP server, Ollama, Docker, Next.js, FastAPI
- Redink — Tool — text/image generation tuned for RedNote e-commerce
  - Researched description (Nov 28, 2026): Red Ink is a one-stop Xiaohongshu (RedNote) image-and-text generator built on Google's Nano Banana Pro image model, summed up by the repo as 'one sentence, one image.' It generates matching social-media copy and images for RedNote posts from a single prompt.
  - How it's used: You enter one sentence describing the post you want, and it produces the Xiaohongshu-style text and image together, ready to publish.
  - Keywords: Xiaohongshu, RedNote, social media content, text and image generation, e-commerce posts, Nano Banana Pro, Gemini, Python, Flask, Vue, content generator, AIGC
- Remotion — Framework/tool — programmatic, repetitive video creation with code, sellable to media companies
  - Researched description (Nov 28, 2026): A framework for making videos programmatically with React: each video is a React project whose components are rendered frame by frame (via headless Chrome and FFmpeg) into MP4 and other formats. Because videos are code, they can be parameterized with data and batch-rendered locally, on a server, or in the cloud.
  - How it's used: A developer writes React components for scenes, previews them in the Remotion studio, then renders an MP4 from the command line or a Node script.
  - Keywords: programmatic video, React, TypeScript, video rendering, data-driven video, batch rendering, MP4, FFmpeg, animation in code, personalized video, Lambda rendering, motion graphics

## Category F — Finance & trading
Note: descriptions are reel claims. Nothing here is financial advice, and backtest/demo profits in reels are not evidence.
- AutoHedge — App/framework — AI hedge fund that runs locally with four agents (research, validation, risk, execution)
  - Researched description (Nov 28, 2026): AutoHedge is an autonomous AI hedge fund framework that uses swarm intelligence and specialized AI agents to automate market analysis, risk management, and trade execution. Its pipeline runs a Director agent for strategy and thesis generation, a Quant agent for analysis, a Risk Management agent for sizing, and an Execution agent for orders, with full autonomous trading currently supported on Solana.
  - How it's used: A person installs it with pip, sets API keys and wallet configuration, and runs the agent pipeline to analyze markets and execute trades.
  - Keywords: autonomous trading, AI hedge fund, multi-agent, swarm intelligence, market analysis, risk management, trade execution, quantitative trading, Solana, Python
- Fincept Terminal — App — free Bloomberg Terminal alternative with 20+ AI agents and 100+ data sources
  - Researched description (Nov 28, 2026): Fincept Terminal is a free, open-source finance application offering market analytics, investment research, and economic data tools, positioned as an alternative to paid finance terminals. The open build includes dozens of AI agents, 100+ data connectors such as FRED, IMF, World Bank, and Yahoo Finance, backtesting, and paper and live trading via broker integrations.
  - How it's used: A person installs the desktop terminal and uses its dashboards to research stocks, run analytics, and track portfolios and markets.
  - Keywords: finance terminal, Bloomberg alternative, market analytics, investment research, AI agents, stock market, backtesting, quantitative finance, economic data, C++, Qt, desktop app
- OpenTerminal — App — free trading desk on public market data, no paid API keys; a data tool, not a trading bot
  - Researched description (Nov 28, 2026): OpenTerminal is a terminal-style trading dashboard built entirely on free public market data, with no API keys and no subscriptions. It offers a widget-based workspace with charting, quotes, a screener, sector heatmap, options chain, crypto board, macro dashboard, portfolio tracker, and an optional Claude-powered AI assistant.
  - How it's used: A person clones the repo, runs npm install and npm run dev, and uses the local web dashboard to watch markets and track a portfolio.
  - Keywords: trading dashboard, market data, free data, no API keys, charting, stock screener, options chain, crypto, portfolio tracker, Next.js, TypeScript
- TradingAgents — Framework (Tauric Research) — multi-agent LLM financial trading framework; analyst agents debate bullish/bearish
  - Researched description (Nov 28, 2026): TradingAgents is a multi-agent LLM financial trading framework, described in the repo as work towards agentic financial research. Multiple analyst and trader agents, including bullish and bearish perspectives, collaborate to produce trading decisions.
  - How it's used: A researcher configures the framework with an LLM and market data, then runs the agent team to analyze a ticker and debate a trade.
  - Keywords: multi-agent, LLM, financial trading, agentic finance, analyst agents, bullish bearish debate, stock analysis, research framework, finance AI
- Vibe Trading — Agent — AI trading agent with 64 finance skills
  - Researched description (Nov 28, 2026): Vibe Trading is a personal AI trading agent that gives an agent comprehensive trading capabilities, including market and quant research, backtesting, options analysis, and portfolio risk tools. It runs from a CLI, an API server, or as an MCP plugin, with multi-agent swarm support.
  - How it's used: A person installs it with pip and prompts the agent in plain language to research markets, backtest strategies, or analyze a portfolio.
  - Keywords: AI trading agent, algorithmic trading, backtesting, quantitative finance, LLM, MCP, multi-agent, market research, options, Python, personal trading

## Category G — Security, defensive & inspection
Legitimate uses: his own systems, authorized testing, learning. Some of these are dual-use — the tracker should note that plainly.
- TruffleHog — CLI scanner — scans repos and code for leaked secrets
  - Researched description (Nov 28, 2026): TruffleHog finds, verifies, and analyzes leaked credentials. It scans repositories and other code and data sources for secrets, and checks whether found credentials are still valid.
  - How it's used: A security engineer or developer runs TruffleHog against a git repo or filesystem, often as a pre-commit or CI check, to catch leaked secrets.
  - Keywords: secret scanning, leaked credentials, DevSecOps, repository scanning, API keys, security tool, pre-commit, verification, Go, code security
- Zero Breach Toolkit — Scanner app — scans devices for 12,100+ spyware traces (Windows/Linux/Mac/Android/iPhone)
  - Researched description (Nov 28, 2026): Zero Breach Toolkit provides free, offline checks for known mercenary spyware on Windows, Mac, Linux, iPhone, and Android, covering 12,100+ spyware traces per the inventory record. It also checks doors left open, suspicious links, emails, files and QR codes, accounts, home network, and nearby trackers, with windowed apps in 27 languages and nothing leaving the computer.
  - How it's used: A person runs the app on their own device and lets it scan offline for spyware traces and other exposure checks.
  - Note: identity resolved Nov 28, 2026: interplains/Zero-Breach-Toolkit is canonical
  - Keywords: spyware detection, device scanner, offline security check, mercenary spyware, privacy, Windows, Linux, macOS, Android, iPhone, Python, personal security
- mitmproxy — CLI/proxy tool — interactive proxy for inspecting HTTPS traffic
  - Researched description (Nov 28, 2026): mitmproxy is an interactive, TLS-capable intercepting HTTP proxy for penetration testers and software developers. It lets the user inspect, intercept, and modify HTTP, HTTPS, and WebSocket traffic passing through it.
  - How it's used: A developer or tester routes an app's traffic through mitmproxy and inspects or edits the requests and responses in its interactive console or web UI.
  - Keywords: intercepting proxy, HTTPS inspection, man-in-the-middle, penetration testing, debugging, HTTP, TLS, WebSocket, traffic analysis, Python
- Nuclei — CLI scanner — template-based vulnerability scanner
  - Researched description (Nov 28, 2026): Nuclei is a fast, customizable vulnerability scanner powered by the global security community and built on a simple YAML-based template DSL. It finds vulnerabilities in applications, APIs, networks, DNS, and cloud configurations.
  - How it's used: A security tester runs Nuclei against a target with community templates to scan for known vulnerabilities and misconfigurations.
  - Keywords: vulnerability scanner, security scanning, YAML templates, CVE scanner, attack surface, DAST, penetration testing, Go, ProjectDiscovery, vulnerability assessment

## Category H — Business, marketing, automation & productivity
- Agentic Inbox — App (Cloudflare) — AI email inbox that reads and drafts replies
  - Researched description (Nov 28, 2026): Agentic Inbox is a self-hosted email client with an AI agent, running entirely on Cloudflare Workers. Incoming mail arrives via Cloudflare Email Routing, mailboxes are stored in Durable Objects with SQLite and attachments in R2, and the built-in agent can read the inbox, search conversations and draft replies.
  - How it's used: A person deploys it to their own Cloudflare account and domain, then sends, receives and manages email in its web interface with AI draft help.
  - Keywords: self-hosted email client, ai email agent, cloudflare workers, email routing, durable objects, workers ai, draft replies, inbox management, agents sdk, webmail
- AI Job Search — Skill/tool setup — turns Claude Code into a job-search assistant (listings, CVs, interviews)
  - Researched description (Nov 28, 2026): AI Job Search is an AI job application framework built on Claude Code that runs on your own machine. You fork it and fill in your profile, and it evaluates job postings, tailors CVs, writes cover letters and prepares you for interviews through commands such as scrape, apply and interview.
  - How it's used: A job seeker forks the repo, sets up their profile in Claude Code, then runs its commands to find postings, tailor applications and prep for interviews.
  - Keywords: job search, claude code, job applications, cv tailoring, resume, cover letters, interview prep, fit evaluation, career, slash commands, latex cv
- ai-website-cloner-template — Template/tool — rebuilds an existing website using AI
  - Researched description (Nov 28, 2026): A template for cloning any website with one command using AI coding agents. Giving an agent a URL recreates the site as a clean Next.js app, using Next.js, React, TypeScript, shadcn/ui and Tailwind CSS, with support for Claude Code, Codex, Cursor and OpenCode.
  - How it's used: A person creates a project from the template, opens it in an AI coding agent, and runs /clone-website with the URL they want recreated.
  - Keywords: website cloning, ai coding agent, next.js, template, claude code, react, typescript, tailwind css, shadcn ui, site rebuild, one command
- Claude Ads — Tool — free ad-audit across Google, Meta, YouTube, LinkedIn, TikTok; 190 checks and an Ads Health Score
  - Researched description (Nov 28, 2026): Claude Ads is a paid advertising audit and optimization skill for Claude Code covering Google, Meta, YouTube, LinkedIn, TikTok and Microsoft Ads. It runs about 190 audit checks with parallel subagents and produces a weighted Ads Health Score from 0 to 100 with a prioritized action plan.
  - How it's used: A marketer installs it in Claude Code and runs /ads audit to get a multi-platform ad account audit, health score and fix list.
  - Keywords: paid ads audit, ppc, google ads, meta ads, youtube ads, linkedin ads, tiktok ads, claude code skill, ads health score, marketing, campaign optimization
- harper — App/CLI — grammar checker, pitched as a Grammarly killer
  - Researched description (Nov 28, 2026): Harper is an offline, privacy-first English grammar checker that is fast, open-source and Rust-powered. It lints documents in milliseconds with a small memory footprint, runs locally or via WebAssembly, and is available as a language server, browser extension and editor integrations.
  - How it's used: A person installs Harper in their editor or browser, or runs harper-ls or the CLI, to check grammar and spelling without sending text to a server.
  - Keywords: grammar checker, spell checker, offline, privacy-first, rust, language server, lsp, webassembly, english, proofreading, editor extension
- meetily — App — local meeting transcription and notes, pitched as an Otter.ai killer
  - Researched description (Nov 28, 2026): Meetily is a privacy-first, open-source AI meeting note taker for Windows, macOS and Linux. It captures meetings and transcribes them on-device with Whisper or Parakeet, with speaker diarization and AI summaries, without using a meeting bot.
  - How it's used: A person runs the desktop app during meetings to record, transcribe and summarize them locally on their own machine.
  - Keywords: meeting transcription, meeting notes, privacy-first, local ai, whisper, parakeet, speaker diarization, speech to text, summaries, rust tauri, on-device
- n8n — Automation platform — workflow automation connecting apps and services
  - Researched description (Nov 28, 2026): n8n is a workflow automation platform that connects apps and services through node-based workflows. It can be self-hosted or used as a hosted service and combines visual building with code when needed.
  - How it's used: A person builds workflows by connecting trigger and action nodes to move data and automate tasks between their apps and APIs.
  - Keywords: workflow automation, integration platform, node-based, self-hosted, api automation, no-code low-code, triggers actions, connect apps, typescript, business automation
- OpenSEO — App/tool — open-source alternative to Semrush/Ahrefs; also pitched as a sellable SEO audit
  - Researched description (Nov 28, 2026): OpenSEO is an open-source SEO tool positioned as an alternative to Semrush and Ahrefs, covering keyword research, rank tracking, competitor insights, backlinks, site audits and AI visibility. It uses your own DataForSEO API key on a pay-as-you-go basis and exposes an MCP server so AI agents can use its SEO data.
  - How it's used: A person self-hosts it or uses the hosted version, adds a DataForSEO key, and runs keyword, ranking, backlink and audit workflows for their sites.
  - Note: Identity RESOLVED Nov 28, 2026: every-app/open-seo is canonical (~29.2k stars; "Open source alternative to Semrush and Ahrefs").
  - Keywords: seo tool, keyword research, rank tracking, backlinks, site audit, competitor insights, semrush alternative, ahrefs alternative, dataforseo, mcp server, typescript, self-hosted
- PaddleOCR — Library/tool (PaddlePaddle) — OCR that turns paperwork into structured data
  - Researched description (Nov 28, 2026): PaddleOCR is an OCR library from the PaddlePaddle ecosystem that extracts text from images and documents and can turn documents into structured data. It supports document parsing and recognition pipelines for many languages and layouts.
  - How it's used: A developer calls PaddleOCR from Python to run OCR or document parsing on images, scans and PDFs and get structured text back.
  - Keywords: ocr, text recognition, document parsing, structured data, image to text, paddlepaddle, python, computer vision, document ai, multilingual
- trycompai/crm — App — open-source CRM, pitched as a sellable agency build
  - Researched description (Nov 28, 2026): Comp AI CRM is an open-source CRM designed for AI agents, described as an agentic-first CRM. A durable research agent runs as its own deployment, works on its own schedule, and researches and enriches contacts and companies, keeping its notes in the CRM database.
  - How it's used: A team self-hosts or deploys it to manage contacts, companies and deals while its agent researches and fills in record details.
  - Keywords: crm, customer relationship management, ai agents, agentic, contact enrichment, sales pipeline, contacts companies deals, open source, typescript, self-hosted, research agent

## Category I — Instagram & social growth tools (handle with care)
Several of these automate follows/likes/comments or use private APIs. That can violate Instagram's rules and risk account restrictions or bans — including for @andersonphotovideo, his business account. The document must flag this plainly.
- Claudegram — Analytics tool — local Instagram analytics dashboard via the official Graph API (the compliant one in this group)
  - Researched description (Nov 28, 2026): A set of steps for having a Claude environment recreate a personalized Instagram analytics dashboard. The repo description credits @elijahaifl on Instagram and is primarily HTML.
  - How it's used: A person follows the steps in a Claude environment to build their own local Instagram analytics dashboard.
  - Keywords: instagram analytics, dashboard, graph api, claude, social media metrics, creator analytics, html, personalized reporting
- GramAddict — Automation bot (Android) — auto follow/like/comment; ban risk
  - Researched description (Nov 28, 2026): A free, open-source Instagram automation bot that runs on Android devices 5.0+ or emulators using UIAutomator2. It performs human-like interactions such as following and liking through the Instagram app.
  - How it's used: A person configures and runs it on an Android device or emulator to automate Instagram interactions.
  - Note: effectively unmaintained
  - Keywords: instagram automation, android bot, uiautomator2, follow, like, comment, python, adb, emulator, engagement automation
- InstaLooter — Downloader tool — downloads public Instagram posts by user or hashtag
  - Researched description (Nov 28, 2026): A Python command-line downloader for Instagram pictures and videos that works without using the official API. The repo itself marks it as defunct.
  - How it's used: A person runs it from the command line to download public posts by user or hashtag.
  - Note: repo description marks it defunct
  - Keywords: instagram downloader, media download, command line, python, hashtag, profile scraping, photos videos, api-less
- InstaPy — Automation framework — browser automation for Instagram; violates platform rules
  - Researched description (Nov 28, 2026): A Python tool for automated Instagram interactions, built with Selenium browser automation. Its topics include automation, bot, Instagram, and Selenium.
  - How it's used: A person writes and runs Python scripts to automate likes, follows, and comments in a browser session.
  - Note: inactive since 2022 per brief
  - Keywords: instagram automation, browser automation, selenium, python bot, follow like comment, engagement, scripting framework
- instagram-scraper — Scraping tool — collects public Instagram data without login **[Nov 28, 2026: REPO GONE — arc298/instagram-scraper returns 404; the owner's GitHub account was deleted in 2023. Entry kept for the record; do not confuse with the unrelated stale drawrowfly/instagram-scraper]**
  - Researched description (Nov 28, 2026): Scraping tool that collected public Instagram data without login; the GitHub repo was deleted in 2023.
  - How it's used: A person ran it to collect public Instagram media and profile data without logging in.
  - Note: repo deleted from GitHub
  - Keywords: instagram scraping, public data collection, no login, media scraping, profile data, competitor tracking, data extraction
- instagrapi — Python library — client for Instagram's private API; account risk if misused
  - Researched description (Nov 28, 2026): A fast, unofficial Python wrapper for Instagram's private and public APIs, obtained by reverse-engineering the mobile app. It supports login, session persistence, challenge handling, and operations for users, media, stories, direct messages, comments, and uploads.
  - How it's used: A developer imports the Client in Python, logs in, and calls methods to fetch or post Instagram content programmatically.
  - Keywords: instagram private api, python library, unofficial api, reverse engineered, client wrapper, stories uploads, direct messages, automation

## Category J — Learning, research & knowledge
- 33-js-concepts — Reference repo — 33 JavaScript concepts every developer should know, with code examples
  - Researched description (Nov 28, 2026): A learning repository covering 33 core JavaScript concepts every developer should know. Each concept includes explanations, practical code examples, and curated resources, organized from fundamentals to advanced topics.
  - How it's used: A developer reads through the concepts and linked resources to study JavaScript fundamentals and interview topics.
  - Keywords: javascript learning, closures, event loop, promises async await, prototypes, interview prep, code examples, es6, fundamentals
- Academic Research Skills — Skill/tool — hunts references, formats citations, checks logic (~45k stars per reel)
  - Researched description (Nov 28, 2026): A suite of Claude Code skills for academic research covering the full pipeline from research to publication: research, write, review, revise, and finalize. It includes deep research, academic paper writing, paper reviewing, and pipeline orchestration skills.
  - How it's used: A researcher installs the plugin in Claude Code and uses its skills to search references, draft papers, check citations, and review work.
  - Keywords: academic research, claude code skills, paper writing, citation formatting, peer review, deep research, literature review, human in the loop
- build-your-own-x — Tutorial collection — step-by-step builds of games, emulators, languages, an OS, and more (~506k stars per reel)
  - Researched description (Nov 28, 2026): A compilation of well-written, step-by-step guides for recreating technologies from scratch. Categories include 3D renderers, databases, Docker, emulators, games, Git, programming languages, and operating systems.
  - How it's used: A developer picks a tutorial for a technology and follows it to build that system from scratch in a chosen language.
  - Keywords: learn by building, tutorials, from scratch, emulator, database, operating system, programming language, git docker, project based learning
- MiniMind — Training project — train your own LLM from scratch in ~2 hours for under 50 cents
  - Researched description (Nov 28, 2026): An open-source project to train a very small language model of about 64M parameters entirely from scratch in about 2 hours for about RMB 3. It provides the full pipeline in native PyTorch, covering pretraining, SFT, LoRA, DPO, PPO/GRPO, distillation, and MoE variants.
  - How it's used: A learner clones the repo and runs its PyTorch training scripts on a personal GPU to train a tiny LLM end to end.
  - Keywords: train llm from scratch, tiny language model, pytorch, pretraining, fine-tuning lora, rlhf dpo, moe, llm tutorial, low cost training
- MiroFish — Simulation platform — builds a knowledge graph from one document, generates thousands of AI agents on a fake social network, predicts real crowd behavior (80k+ stars per reel)
  - Researched description (Nov 28, 2026): A multi-agent swarm intelligence engine that builds a knowledge graph from seed material such as news, reports, or fiction using GraphRAG, then generates thousands of AI agents with personalities and memory. The agents interact on simulated social platforms, powered by the OASIS engine, and a report agent produces a prediction report.
  - How it's used: A person uploads a document and a prediction question, runs the simulation, and reads the generated prediction report or chats with agents in the simulated world.
  - Keywords: multi-agent simulation, swarm intelligence, prediction, knowledge graph, graphrag, oasis camel-ai, social simulation, forecasting, agent personas
- OpenMAIC — App (Tsinghua researchers) — one-click classroom of AI teachers for any topic
  - Researched description (Nov 28, 2026): OpenMAIC (Open Multi-Agent Interactive Classroom) is an open-source AI platform from Tsinghua researchers that turns any topic or document into an interactive classroom. It generates slides, quizzes, simulations, and project-based activities delivered by AI teachers and classmates who speak, use a whiteboard, and discuss in real time.
  - How it's used: A learner enters a topic or uploads materials and joins the generated one-click classroom lesson.
  - Keywords: ai classroom, multi-agent learning, ai teachers, interactive lessons, tsinghua, nextjs langgraph, quizzes simulations, education ai, project based learning
- OpenViking — Context database (ByteDance) — agents browse memory like a filesystem; claims Claude Code recall jump in its own framing
  - Researched description (Nov 28, 2026): An open-source context database for AI agents from ByteDance's Volcengine that unifies knowledge, memory, and skills in one virtual filesystem under viking:// URIs. Agents navigate it with file-like operations such as ls, tree, read, write, and grep, with a generated summary on each directory.
  - How it's used: A developer runs the OpenViking server or hosted service and connects a coding agent to it for persistent cross-session memory and retrieval.
  - Keywords: context database, agent memory, knowledge rag, virtual filesystem, bytedance volcengine, mcp, skills storage, retrieval, python
- System Design 101 — Reference repo — system design interview prep with visuals and simple terms
  - Researched description (Nov 28, 2026): An educational repository that explains complex systems using visuals and simple terms, intended to help prepare for system design interviews. It covers communication protocols, APIs, databases, architecture patterns, cloud services, and real-world case studies.
  - How it's used: A developer reads the visual guides in the repo to learn system design concepts and prepare for interviews.
  - Keywords: system design, interview prep, distributed systems, api design, databases caching, architecture diagrams, bytebytego, scalability, visual learning

## Category K — System, OS & virtual devices
- Cactus Compute — Edge model project — tool-calling model squeezed into 14MB, runs agents on a Raspberry Pi
  - Researched description (Nov 28, 2026): Needle is Cactus Compute's tiny on-device model for tool calling, device use and structured extraction, not general chat. Needle 2 is a 45M-parameter model shipped as a single 14MB binary that runs a session in about 28MB of RAM, fully offline.
  - How it's used: You install the Python package, decorate your own functions as tools, and the model turns plain-language requests into the right function call with filled-in arguments on hardware like a Raspberry Pi 5.
  - Note: Cactus Needle moved to cactus-compute/cactus. The shelf entry points at cactus-compute/cactus.
  - Keywords: tool calling, function calling, on-device AI, edge AI, tiny LLM, structured extraction, offline inference, quantization, Raspberry Pi, embedded agents, low RAM, Python
- ESP32 iPhone Agent — Hardware project — a ~$7 ESP32 board plugs into an iPhone, acts as USB keyboard/mouse while an AI vision model drives it; no jailbreak. Directly relevant to Tyler's ESP32 companion build.
  - Researched description (Nov 28, 2026): Manina AI lets an AI model operate a real iPhone using a roughly $7 ESP32 board: AirPlay provides screen mirroring as eyes and USB HID provides keyboard/mouse input as hands. It works with any OpenAI-compatible vision model, with no Mac, developer account or jailbreak required.
  - How it's used: You plug the ESP32 into the iPhone, mirror the screen over AirPlay, and a vision model watches the screen and sends taps, swipes and typing through the board.
  - Keywords: iPhone automation, phone agent, computer use, USB HID, AirPlay screen mirroring, vision model, ESP32-S3, iOS automation, no jailbreak, MCP server, mobile agent, Swift
- omarchy — OS setup (DHH) — opinionated Linux desktop setup, now with an $8M foundation per the reel; ships a Claude Code widget in the menu bar **[Nov 28, 2026: repo moved basecamp/omarchy → omacom/omarchy (Omacom Foundation, Aug 2026); old URL redirects]**
  - Researched description (Nov 28, 2026): Omarchy is DHH's opinionated Linux distribution that turns a bare Arch Linux install into a polished tiling desktop built on the Hyprland Wayland compositor. It ships a curated, preconfigured set of developer tools, themes and keybindings, and in recent versions pre-wires AI coding agents as first-class citizens.
  - How it's used: You install it from its ISO onto a PC (or Apple Silicon Mac) and use the finished desktop as-is, learning its keyboard-driven workflow instead of configuring your own.
  - Note: Moved from basecamp/omarchy to omacom/omarchy; README is mostly a table of contents pointing to the manual at omarchy.org.
  - Keywords: Linux distribution, Arch Linux, Hyprland, Wayland, tiling window manager, developer desktop, dotfiles, opinionated setup, DHH, shell scripts, coding agents, workstation
- Open LLM VTuber — App — offline desktop AI companion with voice, screen awareness, and memory
  - Researched description (Nov 28, 2026): Open-LLM-VTuber is a voice-interactive AI companion with a Live2D animated avatar, real-time voice conversation, visual perception and long-term memory. All functionality can run completely offline on your own computer using local LLM, speech recognition and text-to-speech backends.
  - How it's used: You run the server and web or desktop client (including a transparent desktop-pet mode), pick a character and local or cloud model backends, and talk to the avatar hands-free by voice.
  - Note: v1 is feature-frozen with bug fixes only while a v2.0 rewrite is planned; frontend is under the project's own license while the Python backend is MIT.
  - Keywords: AI companion, VTuber, Live2D avatar, voice conversation, speech recognition, text to speech, offline LLM, desktop pet, Ollama, Python, FastAPI, virtual character
- vphone-cli — CLI tool — boots a virtual iPhone on Apple Silicon from the command line (SSH/VNC); one reel showed a jailbroken variant. Research/testing framing.
  - Researched description (Nov 28, 2026): vphone-cli is a Swift command-line tool that boots a real virtual iPhone on Apple Silicon using Apple's Virtualization.framework and Private Cloud Compute research VM infrastructure. It patches iOS firmware and provides SSH root and VNC access, intended for security research, reverse engineering and debugging.
  - How it's used: On an Apple Silicon Mac with macOS 15+ (and SIP/AMFI relaxed) you run its make/CLI commands to download and patch firmware, create the VM and launch it, then connect over SSH or VNC.
  - Keywords: virtual iPhone, iOS virtualization, Apple Silicon, Virtualization.framework, security research, reverse engineering, jailbroken VM, SSH, VNC, Swift, command line, IPSW

## Category L — Offensive security / red team
Note on Kali Linux (Tyler, Nov 28, 2026): Kali is the hacking/pentest Linux distro — it already bundles many of the tools below (plus a long tail of standard gear), and it's the environment the agent-orchestrated pentest reels run their fleets inside. Its home is here, with the offensive shelf.
Legitimate uses: his own systems, authorized testing, labs like GOAD, learning.
- hashcat — CLI tool — password recovery/cracking
  - Researched description (Nov 28, 2026): Hashcat is a password recovery utility written in C that the repo describes as the world's fastest and most advanced of its kind. It attempts to recover plaintext passwords from hashes using GPU acceleration via CUDA and OpenCL.
  - How it's used: A user feeds it a hash file, a hash mode, and a wordlist, rule set, or mask, and runs it from the command line to attempt recovery.
  - Keywords: password recovery, hash cracking, GPU acceleration, CUDA, OpenCL, wordlist attack, mask attack, credential audit, C
- sqlmap — CLI tool — automated SQL injection testing
  - Researched description (Nov 28, 2026): Sqlmap is an automatic SQL injection and database takeover tool written in Python. It detects and exploits SQL injection flaws in web applications and can enumerate and extract data from supported databases.
  - How it's used: A tester points it at a URL or request from the command line and it probes the parameters for injection and reports or extracts database contents.
  - Keywords: SQL injection, database takeover, web application testing, automated exploitation, pentesting, Python, database enumeration, appsec
- Gophish — Framework — phishing simulation (for authorized awareness testing)
  - Researched description (Nov 28, 2026): Gophish is an open-source phishing toolkit written in Go for running authorized phishing simulations and security awareness training. It builds campaigns from email templates, landing pages, sending profiles, and target groups, and tracks opens, clicks, and submitted data.
  - How it's used: An operator runs the binary, logs into its web admin panel, builds a campaign with a template and landing page, and sends it to a defined target group.
  - Note: Project reported dormant since 2024-09; latest release listed as v0.12.1 in secondary sources checked.
  - Keywords: phishing simulation, security awareness training, social engineering test, campaign tracking, landing page, Go, email template
- Ghidra — App/tool (NSA) — reverse-engineering toolkit
  - Researched description (Nov 28, 2026): Ghidra is a software reverse engineering (SRE) framework developed by the NSA and written in Java. It provides disassembly and decompilation tools for analyzing compiled binaries.
  - How it's used: An analyst imports a binary into a project and uses its disassembler, decompiler, and graphing views to understand what the program does.
  - Keywords: reverse engineering, disassembler, decompiler, binary analysis, malware analysis, Java, NSA, software analysis
- Shannon — Agent/scanner — autonomous vulnerability scanner built for Claude Code
  - Researched description (Nov 28, 2026): Shannon is an AI pentester for web applications and APIs, written in TypeScript. Per its repo, it analyzes source code, identifies attack vectors, and executes real exploits to prove vulnerabilities before they reach production.
  - How it's used: A user runs it against an application's codebase and target so its agents audit the code and attempt exploits, producing a vulnerability report.
  - Keywords: AI penetration testing, autonomous vulnerability scanner, web application security, API security, source code analysis, appsec, TypeScript, DevSecOps
- Strix — Agent system — autonomous AI agents for hacker-style security testing of your apps
  - Researched description (Nov 28, 2026): Strix is an open-source AI penetration testing tool written in Python that uses autonomous agents to find and help fix an application's vulnerabilities. Its topics include AI hacking, bug bounty, and red teaming use.
  - How it's used: A user points its agents at their own application and reviews the vulnerabilities and fixes the run reports.
  - Keywords: AI penetration testing, autonomous agents, vulnerability scanning, bug bounty, red teaming, Python, app security, LLM security testing
- h4cker — Reference collection — thousands of resources on ethical hacking, bug bounties, forensics
  - Researched description (Nov 28, 2026): h4cker is a reference repository maintained by Omar Santos containing thousands of resources on ethical hacking, bug bounties, digital forensics and incident response (DFIR), AI security, vulnerability research, exploit development, and reverse engineering.
  - How it's used: A reader browses or searches its curated lists, cheat sheets, and links as a study and reference library rather than running it as a tool.
  - Keywords: ethical hacking resources, bug bounty reference, DFIR, exploit development, reverse engineering, cybersecurity training, awesome list, vulnerability research
- Heretic — Standalone Python project — strips refusal behavior from open models; see Known Status (cloned, not run by Winston) **[Nov 28, 2026: upstream repo p-e-w/heretic is ARCHIVED on GitHub]**
  - Researched description (Nov 28, 2026): Heretic is a Python project for training-free language model modification using abliteration, described in its repo as removing censorship and reducing refusal behavior, sycophancy, and similar traits in open transformer models.
  - How it's used: A user runs it against a local open model to produce a modified set of weights with reduced refusal behavior.
  - Note: Repo is archived upstream (confirmed via GitHub search: archived=true). Per task context, Tyler has a local clone that has not been run.
  - Keywords: abliteration, LLM modification, uncensored model, refusal removal, transformer, Python, open weights, model editing

## Category M — OSINT & intel
Open-source intelligence: finding what's already public. Legitimate uses: researching his own footprint, leads and clients; never for stalking or harassment.
- God's Eye View — Project — open-source intel fusion: public data on a 3D globe, worked by AI agents, with 4D event reconstruction ideas
  - Researched description (Nov 28, 2026): A browser-based spy-satellite simulator using real live open-source spatial intelligence data on a photorealistic 3D globe. It layers public data such as flight and satellite tracking onto a Cesium/WebGL globe, originally under the name WorldView.
  - How it's used: A person opens it in a browser and explores live flights, satellites and other public geospatial data on the 3D globe.
  - Keywords: osint, geospatial intelligence, 3d globe, cesium, webgl, flight tracking, satellite tracking, spatial intelligence, gis, live public data, photorealistic globe
- KIPI — Tool — turns documents into investigations, linking domains, crypto wallets, and other entities
  - Researched description (Nov 28, 2026): An open-source, self-hosted OSINT investigation platform that turns documents into a live, investigated entity graph. It adds an autonomous agent and graph analytics such as centrality, communities and pathfinding, linking entities like domains and crypto wallets.
  - How it's used: An investigator feeds in documents and explores the resulting entity graph to follow links between people, domains, wallets and other entities.
  - Keywords: osint investigation, entity graph, link analysis, document intelligence, graph analytics, fraud investigation, threat intelligence, self-hosted, python, ai agent, maltego alternative

## Category N — LoRAs: UGC & ComfyUI
LoRA add-ons for ComfyUI that make AI images and video look like real user-generated content — selfies, phone photos, influencer posts. Added Nov 28, 2026 at Tyler's order after he found them while researching AI UGC for marketing (the desk-pets videos question) and a reel claiming "I trained a LoRA." None of the four is downloaded or installed — all are NONE UNTIL USED, and the download-comb rule applies before any of them is grabbed. A LoRA only works with the base model it was trained for, so the base (Flux / Krea 2 / Z-Image / Wan 2.2 / Minimax) is part of each entry.
- InstaPic: Ultrareal — LoRA (style) — by The Midnight Lab (Civitai model 2168120) — the "authentic social media" style layer for IG/TikTok-looking images; one build per base model
  - Researched description (Nov 28, 2026): A style LoRA family that kills the polished "AI look," adding hard flash, imperfect selfie angles and gritty smartphone-camera texture so generated images read as authentic Instagram/TikTok posts. It ships as one build per base model — Flux (the original), Z-Image (ZIT), Flux 2 Klein, Krea 2 (Krea2_V1) and a Minimax build — and is designed to stack on top of character LoRAs as the skin-and-lighting layer. License: images generated with it may be sold commercially, but the LoRA file itself may not be resold or hosted on generation services.
  - How it's used: A person loads the build matching their base model in ComfyUI and prompts with the trigger `instapic` (plus words like hard flash, candid, shot on iphone) at strength 0.8–1.2 and CFG 1.
  - Note: Whether the Minimax build targets MiniMax H3 video or stills is UNCONFIRMED — check the version list before downloading. Relevance for Tyler: the family covers both bases he runs (Minimax + Flux); the newest retrain targets Z-Image and Flux 2 Klein, so a Flux.1 setup wants the older Flux build.
  - Keywords: ugc, social media look, instagram tiktok style, selfie, candid, smartphone photo, hard flash, photorealism, anti ai look, comfyui lora, flux, krea 2, minimax, z-image
- UltraInsta (CuteCaption) — LoRA (character / identity) — Civitai model 2410789 (listed on civitai.red) — one consistent AI influencer, face and vibe locked in
  - Researched description (Nov 28, 2026): A character/identity LoRA for creating one consistent AI influencer whose face and vibe stay the same across generations. The Krea 2 version is V1.1, in a lineage originally written for Z-Image; it was trained on roughly 500 curated images, pruned down from about 2,000 over some 3 years of training iterations.
  - How it's used: A person generates with the trigger `INST4GR4M` in the prompt — at a very low weight to add flavor to an existing face, or at higher weight for full generations of the character.
  - Keywords: ai influencer, character consistency, identity lora, consistent face, virtual influencer, ugc, comfyui lora, krea 2, z-image, instagram persona, influencer character
- AmateurPhoto — LoRA (style) — Flux.1 — Hugging Face t666moriginal/fluxamat and OthmaneNAHYL/FLUX-Amateur-Photography-LoRA (v6 file amateurphoto-v6-forcu.safetensors, 306 MB) — the messy-real amateur snapshot look
  - Researched description (Nov 28, 2026): A Flux.1 style LoRA that makes generated images look like genuine amateur snapshots — the "shot on iPhone, posted to WhatsApp" aesthetic of unposed, imperfect, everyday phone photos instead of polished AI renders. It is driven by a long trigger phrase beginning "Shot on iPhone photo of".
  - How it's used: A person loads it into a Flux.1 workflow in ComfyUI and opens the prompt with the trigger phrase to get candid, lo-fi UGC-style photos.
  - Keywords: amateur photography, ugc, shot on iphone, candid snapshot, lo-fi photo, realistic phone photo, flux.1, comfyui lora, everyday photo, unposed, social media realism
- Instagirl WAN 2.2 — LoRA (style, video) — Wan 2.2 — Hugging Face nathanielthomas/instagirl-wan-2.2 (primary page on Civitai) — the social-media-native look for AI video
  - Researched description (Nov 28, 2026): A style LoRA for the Wan 2.2 video model, trained to produce hyper-realistic, social-media-native footage that reads like real influencer clips. The repo ships a comfyui_workflows folder with a ready-made ComfyUI workflow.
  - How it's used: A person loads it in a Wan 2.2 ComfyUI workflow at strength 1.0 with the trigger word `Instagirl` to generate UGC-style video clips.
  - Keywords: ugc video, wan 2.2, video lora, social media native, ai influencer video, hyper realistic video, comfyui workflow, selfie video, tiktok style, text to video, image to video

## Nov 9, 2026 update — 7 new saves, 11 new tools
Re-checked the collection Nov 9, 2026: 42 saves (was 35). Nothing removed. The 7 new saves yielded 11 new tools (one reel was a 5-site list; two saves covered the same Keepa workflow, counted once). Category assignments match the sections above. Effect labels follow the same rule of thumb: none of the new ones are Skills/Plugins/Hooks connected to a live session, so all are NONE UNTIL USED except Keepa MCP (an MCP data bridge = CAPABILITY).

- Raea (Render Anything Engine) — Category E — Standalone creative engine (open source, by shinyobjectz) — an AI agent can build, edit, animate and render video, motion graphics and 3D programmatically instead of using a browser renderer — Effect: NONE UNTIL USED (becomes a real capability when wired into a workflow). Reel claims ~714 GitHub stars.
  - Researched description (Nov 28, 2026): Raea (Render Anything Engine) is a local engine and desktop app where you tell your AI what to make: videos, motion graphics, 3D scenes, and games written as React and TypeScript, rendered on your own GPU by a Rust and Bevy engine rather than by screenshotting a browser. It installs agent skills so coding agents like Claude Code can write, render, and check the work.
  - How it's used: You install the raea app or CLI, ask your AI agent for a video, 3D scene, or game in chat, review the result in the app's feed, and render or export it locally.
  - Keywords: render engine, programmatic video, motion graphics, 3D scenes, games, React, TypeScript, Rust, Bevy, GPU rendering, AI agent skills, local rendering
- GSAP — Category J-adjacent build resource (filed here from the design reel) — Animation library for the web, now free — paste-in motion for sites Claude builds — Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): GSAP (GreenSock Animation Platform) is a framework-agnostic JavaScript animation library for the modern web that animates CSS, SVG, canvas, React, Vue, WebGL, and generic objects. Its README states GSAP is now 100% free, including formerly paid plugins such as SplitText and MorphSVG, following Webflow's acquisition.
  - How it's used: A developer installs it via npm or CDN and writes JavaScript tweens and timelines, often with ScrollTrigger for scroll-based animation.
  - Keywords: javascript animation, web animation, scrolltrigger, tween timeline, svg animation, react vue animation, greensock, motion design, free library
- React Bits — Build resource — 200+ copy-paste animated components and backgrounds for React — Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): An open-source library of over 215 animated, interactive, and customizable React and Next.js components and backgrounds. Components cover text animations, cursor and hover effects, cards, carousels, and shader backgrounds, each in JavaScript or TypeScript with CSS or Tailwind variants.
  - How it's used: A developer adds individual components to a project with the shadcn or jsrepo CLI and customizes the copied source.
  - Keywords: react components, animated ui, copy paste components, nextjs, tailwind, text animation, backgrounds, shadcn, interactive effects
- 21st.dev — Build resource — 12,000+ UI components; hands you a prompt to paste into Claude — Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): An open-source community registry and marketplace for React UI components built with Tailwind CSS and Radix UI, described as an npm for design engineers. Components are shadcn/ui-compatible and installable with a single npx shadcn command.
  - How it's used: A developer browses 21st.dev, picks a component, and installs it into their project with the provided npx shadcn command or prompt.
  - Keywords: ui component registry, react components, shadcn ui, tailwind css, radix ui, component marketplace, nextjs, landing page blocks, design engineers
- Tremor — Build resource — 300+ free dashboard blocks with charts prebuilt — Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): A React component library for charts and dashboards built on Tailwind CSS, Radix UI, and Recharts, with more than 35 accessible components. A separate blocks collection offers 300+ free dashboard blocks and full templates, distributed as copy-paste source.
  - How it's used: A developer copies Tremor components or blocks into a React project to build analytics dashboards with charts, KPI cards, and tables.
  - Keywords: react dashboard, charts data visualization, dashboard blocks, tailwind css, radix ui, recharts, kpi cards, analytics ui, copy paste components
- Google Stitch — Build resource — Google tool: describe an app, it designs the screens — Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Google Stitch is a free Google Labs AI design tool that turns a text prompt, image, sketch, or website reference into high-fidelity UI screens for web and mobile apps. It lets users refine designs on a canvas and export to Figma or front-end code, and runs on Google's Gemini models.
  - How it's used: A person describes an app in Stitch, generates and refines the screens, then exports the design to Figma or code.
  - Note: proprietary Google Labs tool, no public repo
  - Keywords: ai ui design, prompt to ui, google labs, gemini, app screen generator, figma export, frontend code export, prototyping, design canvas
- Harness2 (Harness²) — Category C — Agent harness framework (Google, open source, Apache 2.0 per the reel) — proposes edits to an agent's prompts, tools, memory and skills, tests them on the same task, keeps what worked, saves lessons between rounds. Reel claims up to +11.5 benchmark points in one round with the same model (unverified). Effect: NONE UNTIL USED — but note this one's whole job, once run, is rewriting an agent's setup, so its effect when used is direct.
  - Researched description (Nov 28, 2026): Harness2 (Harness²) is a Google Research framework for recursive agent harnessing: optimizing the system around a model — prompts, tools, memory, skills, and orchestration — while the model's weights stay fixed. It exposes eight editable components (system prompt, guardrails, memory, tool guidance, subagents, skills, scripts, and plugins) and proposes, tests, and composes edits to them for unseen tasks.
  - How it's used: A researcher clones the repo on Linux with Python 3.12 and uv, runs its demo or a benchmark, and lets it iteratively refine an agent's harness files.
  - Note: research release; repo states it is not an officially supported Google product
  - Keywords: agent harness, self-improving agents, prompt optimization, recursive improvement, Google Research, Python, skills, memory, tool guidance, no retraining
- Keepa MCP — Category C — MCP server — connects Claude to Keepa's Amazon sales data (needs a Keepa API key). The saved workflow: find products that sold 300+ last month where Amazon just sold out and no featured offer exists, source them below Amazon price from wholesalers, relist at normal price. Same workflow saved twice (two @cracked.artificial posts), counted once. Reel income claims ($100k/mo, £72,718) are the creator's marketing — unverified. Effect: CAPABILITY.
  - Researched description (Nov 28, 2026): Keepa MCP is Keepa's official, fully hosted MCP server that connects AI assistants such as Claude and ChatGPT to Keepa's Amazon data — price history, sales rank, offers, Buy Box, sellers, and deals across billions of products. Clients connect to the hosted endpoint and sign in with a Keepa account or API key; there is nothing to install.
  - How it's used: A person adds the Keepa connector URL in their assistant's connector settings, approves sign-in on keepa.com, and asks questions about Amazon products in chat.
  - Note: Identity RESOLVED Nov 28, 2026: no canonical GitHub repo exists — Keepa's official MCP server is hosted-only at keepa.com/mcp; GitHub repos (purahmanian, cosjef) are unofficial wrappers.
  - Keywords: Amazon product data, price history, sales rank, Buy Box, MCP server, hosted connector, product research, seller data, deals, e-commerce analytics
- OpenChart — Category F — Standalone agentic charting platform — pitched as a free TradingView alternative built by ex-Google DeepMind engineers (reel claim): AI watchlists (e.g. a semiconductor supply-chain watch), abnormal-move alerts, chart-section analysis, and automated trades through a Robinhood agent account. Note: this reel's caption was mismatched — the caption text described the Keepa workflow while the video demoed OpenChart. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): OpenChart is an open-source, standalone agentic charting platform and trading workspace, pitched as a free alternative to TradingView-style charting with no software quotas on charts, indicators, or alerts. Users bring their own AI agents (Claude, Codex, Gemini) and market data from providers such as TradingView, Yahoo Finance, or Binance, and can write custom market logic in its Tea language.
  - How it's used: A trader installs the desktop app, opens charts, adds indicators, and asks their own AI agent to research moves or set up alerts.
  - Keywords: charting platform, trading workspace, TradingView alternative, technical analysis, indicators, price alerts, AI agents, Pine Script style, quantitative, desktop app
- awesome (sindresorhus/awesome) — Category J — Reference collection — the famous curated-lists repo (~527K stars claimed, #2 most-starred on GitHub): lists of tools/resources for every topic, no code of its own. A discovery index for future saves. Effect: NONE.
  - Researched description (Nov 28, 2026): A curated list of awesome lists, indexing curated resource lists for platforms, programming languages, front-end and back-end development, computer science, databases, security, and many other topics. It is the root index of the awesome-list ecosystem.
  - How it's used: A person browses its contents by category to find a curated list of tools and resources for a specific topic.
  - Keywords: curated lists, awesome lists, resource index, developer resources, list of lists, discovery, open source resources, markdown
- G0DM0D3 (elder-plinius) — Category B — Standalone single-file HTML multi-model chat interface — claims free local access to ChatGPT, Claude, Gemini, Grok and 50+ tools with no login. CAUTION: "free top models" from a random HTML file is exactly the shape of thing to not run blind — treat as unverified and inspect before any use. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Per its repo, G0DM0D3 is an open-source, multi-model chat interface whose core UI is a single index.html file with no build step, connecting to OpenRouter models, Venice models, or local OpenAI-compatible servers. The repo frames it as a tool for red teaming and cognition research, with a multi-model evaluation mode that runs models in parallel and scores responses.
  - How it's used: A person opens the hosted page or self-hosts the single HTML file, adds an API key, and chats with or compares many models in the browser.
  - Note: repo's red-teaming/jailbreak framing reported as-is; claims not independently verified
  - Keywords: multi-model chat, single-file HTML, OpenRouter, browser UI, model comparison, parallel evaluation, red teaming, self-hosted, no build step, local models

## Nov 15, 2026 update — 5 new saves, 8 new tools
Re-checked the collection Nov 15, 2026: 47 saves (was 42). Nothing removed. The 5 new saves yielded 8 new tools (one save was a 10-tool list post; five of its tools — OpenHands, Open WebUI, Browser Use, Crawl4AI, Dify — were already in the catalog). One more save (an unnamed "agent browser" reel, @prompts_backlog) could not be turned into a tool: the reel never names the repo — excluded, same as the Nov 3 unnamed saves.

- jev-kit — Category C — Claude Code kit (open source, MIT, by jonathanavis96) — wires TypeSafe's Jev into Claude Code: an "Airlock" PreToolUse guard (free rules pre-filter passes ~93% of calls, Jev judges the ambiguous rest; shadow/log-only by default, fails open on any error), a sub-agent tier guard (Jev sizes each spawn's model tier; the reel's framing is Claude builds while Jev stops easy jobs going to an expensive model), plus file search, a Jev-driven browser agent, a "belay" done-check, and compaction. Needs a TYPESAFE_API_KEY. Independent vetting (jevwiki, 2026-09-25) found its own A/B produced no denies — hygiene, not security. Effect: DIRECT when wired in (it sits inside the session's tool-call path and picks sub-agent models) — not installed.
  - Researched description (Nov 28, 2026): jev-kit is a Claude Code kit for running TypeSafe's Jev decision models inside the harness: its Airlock guard pre-filters tool calls in code and sends only ambiguous ones to Jev to allow, warn, rewrite, or block, failing open on errors. The kit also includes a tier guard that checks whether a sub-agent's model tier fits its job, plus file search, a browser agent, review, and installers.
  - How it's used: A person clones the kit, runs its installer to wire the hooks into Claude Code, starts in shadow log-only mode, then switches to enforce when ready.
  - Keywords: Claude Code, tool-call guard, PreToolUse hook, decision model, model tier judge, sub-agent sizing, guardrails, shadow mode, fail open, Python
- API Anything — Category: Browser, scraping & web data — Tool (open source, by goodnight000) — turns any website into an API by reverse-engineering the site's network traffic, so agents call an API instead of driving a browser; creator claims ~50% faster tasks and ~47% lower cost per task (his README numbers, unverified). Commenters flag platform TOS / account-ban risk (LinkedIn especially). Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): A tool that turns any website into an API an agent can call, by learning operations from the site's own frontend network traffic. Learned reads are replayed as fast JSON calls over MCP, CLI, or code, and operations can be re-learned or repaired when a site changes.
  - How it's used: You run it via npx, teach it a site by capturing example page loads, then call the learned operations as JSON instead of driving a browser each time.
  - Keywords: website to API, reverse engineering, network traffic capture, agent tools, MCP, no public API, self-healing, TypeScript, Node.js, HTTP replay, structured data, browser fallback
- Coolify — Category K-adjacent (filed under System, OS & virtual devices) — Standalone platform — self-hosting platform: deploy and manage your own apps on your own server (open-source Heroku/Vercel alternative). Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Coolify is an open-source, self-hostable PaaS alternative to Vercel, Heroku and Netlify for deploying applications, databases and 360+ one-click services on your own servers. It manages servers over SSH, so workloads can run on a VPS, bare metal or a Raspberry Pi while you keep control of the infrastructure.
  - How it's used: You install Coolify with one command on a server, connect your other servers by SSH, and deploy apps from Git repos or Docker through its web dashboard.
  - Keywords: self-hosting, PaaS, deploy applications, Vercel alternative, Heroku alternative, Docker, VPS, DevOps, one-click services, databases, PHP Laravel, Apache-2.0
- Maxun — Category: Browser, scraping & web data — Standalone platform — no-code web data extraction: train robots that turn websites into structured data and APIs. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): An open-source, no-code web data extraction platform that turns websites into structured data and APIs. Users train reusable robots by recording their browsing actions or describing the data they want in natural language, and robots can extract, scrape pages to Markdown, crawl sites, and run web searches.
  - How it's used: You record clicks on the data you want in its built-in recorder (or describe it to the AI mode), then run or schedule the robot and get structured data or an API.
  - Keywords: no-code scraping, web data extraction, robots, recorder mode, structured data, website to API, data pipelines, TypeScript, Playwright, LLM extraction, crawl, lead generation
- Langflow — Category C — Framework / Library — visual builder for AI agents and workflows (drag-and-drop LangChain-style pipelines). Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Langflow is an open-source, Python-based visual framework for building and deploying AI-powered agents and workflows through a drag-and-drop interface. Flows are assembled from components such as models, prompts, tools, and vector stores, can use MCP integration, and can be deployed as APIs or MCP servers.
  - How it's used: A person launches Langflow locally or in Docker, drags components onto the canvas and connects them, tests the flow in its playground, and deploys it.
  - Keywords: visual builder, drag and drop, AI workflows, agents, low-code, Python, RAG, MCP, flow deployment, LangChain ecosystem
- Supabase — Category K-adjacent (filed under System, OS & virtual devices) — Standalone platform — open-source backend: Postgres database, auth, storage and APIs for apps. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Supabase is an open-source Firebase alternative and Postgres development platform that gives web, mobile and AI apps a dedicated Postgres database. It bundles hosted Postgres with auth, realtime subscriptions over websockets, storage and auto-generated REST APIs from open-source tools.
  - How it's used: You create a hosted Supabase project (or self-host it) and build your app against its Postgres database, auth and storage using its client libraries and dashboard.
  - Keywords: backend as a service, Postgres, Firebase alternative, database, authentication, storage, realtime, REST API, PostgREST, TypeScript, app backend, self-hostable
- Stirling PDF — Category: Business, marketing, automation & productivity — Standalone app — self-hosted PDF toolkit (merge, split, convert, edit) running on your own machine. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Stirling PDF is a self-hosted PDF toolkit for working with PDF files in a web interface. It provides tools to merge, split, convert, edit, compress, sign and otherwise process PDFs on your own server.
  - How it's used: A person self-hosts it, opens its web UI, and uploads PDFs to merge, split, convert or edit them without a third-party service.
  - Keywords: pdf toolkit, merge pdf, split pdf, convert pdf, edit pdf, self-hosted, document tools, compress pdf, java, web app
- TurboFieldfare — Category B — Local runner — runs Gemma 4 26B-A4B on an 8 GB MacBook Air in ~2 GB of RAM by streaming weights from the SSD (only ~3.9B params active per token); post claims 5–6 tok/s on an M2 Air, 31–35 on an M5 Pro (unverified). Effect: DIRECT when it's the runner answering (same class as Ollama) — not installed.
  - Researched description (Nov 28, 2026): TurboFieldfare is a custom Swift and Metal inference runtime that runs the instruction-tuned Gemma 4 26B-A4B model in about 2 GB of RAM on any Apple Silicon Mac, including 8 GB machines. It keeps a shared core and KV cache in memory and streams only the routed MoE experts each token needs from SSD.
  - How it's used: A person clones and builds it on an Apple Silicon Mac, installs the model with its streaming repack tool, and chats via the native Mac app or CLI.
  - Note: Identity RESOLVED Nov 28, 2026: drumih/turbo-fieldfare is canonical (created 2026-07-17); he-be/turbo-fieldfare is a later copy whose own README points back to drumih.
  - Keywords: local inference, Gemma, MoE, SSD streaming, Apple Silicon, Metal, Swift, low RAM, expert offloading, Mac, quantized

Updated headline counts: 141 tools total — 33 DIRECT / 8 CAPABILITY / 100 NONE UNTIL USED. The share that can touch AI output at all is 41 of 141. (Supersedes the Nov 9 headline below: 133 tools — 31 DIRECT / 8 CAPABILITY / 94 NONE UNTIL USED.)

Updated headline counts: 133 tools total — 31 DIRECT / 8 CAPABILITY / 94 NONE UNTIL USED. The share that can touch AI output at all is 39 of 133 (was 40 of 122 in the Nov 3 PDF). Correction (Nov 9, verified by recounting the per-row labels in `github-tools-names-133.txt` and the dashboard's own tallies, which agree at 31/8/94): the Nov 3 PDF counted 28 DIRECT / 12 CAPABILITY / 82 NONE. The dashboard rebuild relabeled 9 tools — Agency Agents, Clawd Actor, Craft Anything, tdd-guard to DIRECT; hcom to CAPABILITY; Camofox Browser, Fabric, Shannon, claude-squad to NONE UNTIL USED. The earlier 28/13/92 headline was the old PDF counts plus Keepa MCP, with those 9 relabels never applied. The PDF file itself still shows the Nov 3 counts (28/12/82) — regenerate it after the Prompt #7 scan lands, so it is only rebuilt once.

## Nov 28, 2026 refresh — repo-by-repo verification + 6 additions + Tyler's own repos

Ordered by Tyler Nov 28, 2026 ("i need the ai and github repo list updated"). Method: every one of the 141 entries was resolved against GitHub — the GitHub connector (API data: owner/repo, archived flag, pushed_at) first, web search against GitHub pages as fallback where the connector hit rate limits (HTTP 429). Web-fallback rows are marked in the table; their last-activity dates come from repo pages/release records and their archived status could not always be seen. Nothing was deleted: dead, renamed, and duplicate entries are flagged in place, here and inline in the category lists above.

**New headline counts: 147 tools total — 33 DIRECT / 8 CAPABILITY / 106 NONE UNTIL USED.** The share that can touch AI output at all is 41 of 147. (The 6 additions are all NONE UNTIL USED.)

### Changelog (Nov 28, 2026)
- Verified all 141 existing entries against GitHub: **139 resolved to a live repo, 2 not found** (instagram-scraper — repo deleted; Google Stitch — no public repo exists).
- **1 archived:** Heretic (p-e-w/heretic, archived by owner).
- **14 renames/moves found** and flagged inline (Headroom, LibreChat, OmniRoute, Onyx, OpenClaude, opencode, Vane, Graft, OpenHands, HeyGem→Duix-Avatar, God's Eye View, meetily, AI Job Search, omarchy).
- **1 duplicate pair found:** Open Generative AI and Open Higgsfield AI are the same repo (Anil-matcha/Open-Generative-AI). Both entries kept.
- **6 tools added** (below) from Tyler's work since Nov 15. Candidates jev-kit and Impeccable were checked and are already in the catalog — not re-added.
- **Tyler's own repos section added** (below) from the Nov 28, 2026 security audit.
- The Nov 3 PDF in the goal folder still shows the old 122-tool snapshot — per the standing note it gets rebuilt once, after the Prompt #7 scan lands. This markdown is the current inventory.

### Added Nov 28, 2026 (6 tools, all verified on GitHub)
- Orca — Category C — Standalone App / Platform — ADE (agent development environment): runs a fleet of CLI coding agents (Claude Code, Codex, Grok, etc.) from your own subscriptions, git worktree per task, Windows support, mobile companions — stablyai/orca — ACTIVE, pushed 2026-11-28 (~143.6k stars per connector). Researched Nov 26, 2026 as Winston's ADE pick for Tyler; not installed. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Orca is an open-source ADE (agent development environment) desktop app that runs many CLI coding agents side by side, each in its own real git worktree. It bundles no model of its own — agents such as Claude Code, Codex and OpenCode run on the user's existing subscriptions — and it tracks their work in one place with mobile companion apps.
  - How it's used: You import a Git repo, fan a task or prompt out to one or more agents in isolated worktrees, then review diffs, compare results and merge the winner.
  - Keywords: agent development environment, ADE, coding agents, parallel agents, git worktrees, Claude Code, Codex, orchestration, multi-agent, TypeScript, mobile companion, diff review
- muse-gadget-sdk — Category K — Framework / Library — Meta's official open-source SDK to build Muse gadgets: firmware pairing an ESP32 (incl. his Waveshare ESP32-S3-Touch-AMOLED-1.75C) with Muse via the Muse app + personal SDK token, Apache 2.0 — facebookincubator/muse-gadget-sdk — ACTIVE, pushed 2026-11-28. Directly relevant to the Winston companion build. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Meta's open-source SDK (Apache 2.0) for building Muse gadgets: DIY devices that connect Muse to displays, buttons, sensors and actuators. It includes an ESP32 device SDK, a Linux SDK that turns a Raspberry Pi or Linux box into a gadget, and a Zephyr push-to-talk SDK, all pairing with the Muse app using a personal SDK token.
  - How it's used: You flash the ESP32 firmware (built with ESP-IDF v6.0.1) or install the Linux SDK, set your SDK token, and pair the device in the Muse app under Settings > Devices.
  - Keywords: Muse gadgets, ESP32 firmware, ESP-IDF, DIY hardware, Raspberry Pi, sensors actuators, Meta, Apache-2.0, SDK token, pairing, C firmware, embedded AI device
- TRELLIS.2 — Category E — Framework / Library — Microsoft's structured-latent 3D generation model (image-to-3D) — microsoft/TRELLIS.2 — ACTIVE, pushed 2026-07-10 (~13.3k stars). This is the engine generating Tyler's desktop-pet models before Blender rigging. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): TRELLIS.2 is Microsoft's 4B-parameter large 3D generative model for high-fidelity image-to-3D generation, using native compact structured latents (O-Voxels) and a sparse 3D VAE. It generates fully textured meshes with PBR materials, including transparency, handling arbitrary and complex topologies at up to 1536-cubed resolution.
  - How it's used: You install the Python pipeline on a Linux machine with a large NVIDIA GPU, feed it a single image, and export a textured 3D mesh asset (e.g. GLB).
  - Note: README states Linux only and an NVIDIA GPU with at least 24GB memory, verified on A100/H100.
  - Keywords: image to 3D, 3D generation, generative model, textured mesh, PBR materials, structured latents, O-Voxel, 3D assets, Microsoft, Python PyTorch, diffusion transformer, single image reconstruction
- Depth Anything V2 — Category E — Framework / Library — monocular depth-estimation foundation model (NeurIPS 2024); the open engine underneath several paid Blender depth addons — DepthAnything/Depth-Anything-V2 — ACTIVE, pushed 2026-03-24 (~9.2k stars). License note: Small model is Apache-2.0; Base/Large are CC-BY-NC (non-commercial) — matters if output is ever sold. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Depth Anything V2 (NeurIPS 2024) is a foundation model for monocular depth estimation that produces finer, more robust depth predictions than V1 from a single image. It offers relative and metric depth models in several sizes, from the 24.8M-parameter Small model up to Large and Giant, trained with synthetic data and a scaled-up teacher model.
  - How it's used: You run its Python scripts or the Hugging Face Transformers pipeline on an image or video and get a per-pixel depth map out.
  - Note: License split per the task brief: Small model Apache-2.0, Base/Large under CC-BY-NC non-commercial — check the specific checkpoint before commercial use.
  - Keywords: monocular depth estimation, depth map, computer vision, foundation model, single image depth, metric depth, NeurIPS 2024, PyTorch, vision transformer, 3D perception, relative depth
- Instant Meshes — Category E — Standalone App / Platform — free interactive field-aligned remeshing (quad retopo) tool; the engine inside Smart Remesh's organic mode, which Tyler bought Nov 27, 2026 — wjakob/instant-meshes — exists, NOT archived, but dormant (last push 2022-01-03; a finished, stable tool). Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): Instant Meshes is a free, open-source interactive tool implementing the 'Instant Field-Aligned Meshes' algorithm (SIGGRAPH Asia 2015) for automatic remeshing. It converts triangle meshes or point clouds into field-aligned quad-dominant or triangular meshes, with both a GUI and a batch command-line mode.
  - How it's used: You load a mesh, set a target face count and orientation/crease options, and export a clean quad retopology in OBJ or PLY for use in a 3D pipeline.
  - Note: Research code from 2015; the task brief notes it has been dormant since about 2022 but is stable/finished — treat as unmaintained.
  - Keywords: remeshing, retopology, quad mesh, field-aligned, 3D modeling, mesh processing, point cloud, C++, SIGGRAPH, automatic retopo, OBJ PLY, geometry processing
- cmpunlocker — Category K — Standalone App / Platform — unlock tool for NVIDIA CMP mining cards (restores full compute on the CMP 170HX GA100, the card Tyler researched) — primary repo amoghmunikote/cmpunlocker — ACTIVE, pushed 2026-10-28 (~963 stars); d3dx9/cmpunlocker is a CMP 170HX-specific sibling repo. Not installed. Effect: NONE UNTIL USED.
  - Researched description (Nov 28, 2026): cmpunlocker is a Linux unlock tool for NVIDIA CMP mining cards, principally the CMP 170HX (GA100, the same die as the A100), that restores compute throughput and HBM2e memory geometry restricted by firmware/OTP configuration. It works by patching and installing NVIDIA open kernel modules rather than flashing the VBIOS, so the unlock re-applies at GSP boot.
  - How it's used: On a Linux x86-64 host with root and the matching nvidia-open driver, you run its install script, which auto-detects the card variant and builds the patched kernel modules.
  - Note: Many active forks/mirrors exist under other owners (e.g. Teaonly, pearlfortune, Icyoung) with the same README lineage; the exact amoghmunikote repo was not returned in web search results, and sibling repo d3dx9/cmpunlocker is 170HX-specific per the task brief. Driver version is tightly pinned (610.43.0x line in the forks' READMEs).
  - Keywords: NVIDIA CMP 170HX, GA100, GPU unlock, mining card, HBM2e memory, compute limiter, kernel module patch, nvidia-open driver, Linux root, A100 silicon, VRAM unlock, local LLM inference

### Renames, moves & corrections (Nov 28, 2026)
- Headroom: chopratejas/headroom → headroomlabs-ai/headroom
- LibreChat: danny-avila/LibreChat → LibreChat-AI/LibreChat
- OmniRoute: diegosouzapw/OmniRoute → cheaper-inference/OmniRoute
- Onyx: formerly Danswer → onyx-dot-app/onyx
- OpenClaude: gitlawb/openclaude → Twigpine/openclaude
- opencode: sst/opencode → anomalyco/opencode (the separate opencode-ai/opencode repo is archived — not this project)
- Vane: formerly Perplexica → ItzCrazyKns/Vane
- Graft: now trailhq/Trail-Code ("Graft is now Trail-Code" per its README)
- OpenHands: All-Hands-AI/OpenHands → OpenHands/OpenHands
- HeyGem (Duix-Avatar): officially renamed HeyGem → Duix.Avatar; repo duixcom/Duix-Avatar
- God's Eye View: bilawalsidhu/gods-eye-view — project was originally called WorldView
- meetily: Zackriya-Solutions/meeting-minutes → Zackriya-Solutions/meetily
- AI Job Search: MadsLorentzen/ai-job-search → ai-job-search-dev/ai-job-search (probable — from secondary sources; transfer not API-confirmed)
- omarchy: basecamp/omarchy → omacom/omarchy
- Ruflow: inventory spelling; the repo is ruvnet/ruflo
- GSAP: owner is greensock (single s) — greensock/GSAP
- Cactus Compute: the repo moved from cactus-compute/needle to cactus-compute/cactus
- Task Observer: the skill lives inside rebelytics/one-skill-to-rule-them-all (SquidyInk/task-observer looks like a copy)
- Claude Code Setup: not a standalone repo — a plugin inside anthropics/claude-plugins-official (plugins/claude-code-setup)
- build-your-own-x: the original danistefanovic/build-your-own-x is archived; codecrafters-io/build-your-own-x is the maintained successor and the entry's live repo
- 21st.dev: main registry repo is serafimcloud/21st (under the founder); the 21st-dev org hosts the separate Magic/MCP packages
- vphone-cli: canonical origin is Lakr233/vphone-cli amid many forks
- TurboFieldfare: owner conflict — README/coverage point to drumih/turbo-fieldfare; a same-name repo exists at he-be/turbo-fieldfare. Canonical owner UNVERIFIED.

### Flagged: dead, dormant, ambiguous (Nov 28, 2026)
- **instagram-scraper — REPO GONE.** arc298/instagram-scraper returns 404; owner deleted their GitHub account in 2023. Entry kept for the record.
- **Google Stitch — NO PUBLIC REPO.** It's a proprietary Google Labs product; only related skill/SDK repos exist (google-labs-code/stitch-skills, google-labs-code/stitch-sdk), which are not the product. Entry kept; there is nothing to clone.
- **Heretic — ARCHIVED** upstream (p-e-w/heretic). Tyler's local clone is unaffected.
- **Dormant but not archived:** AutoClip_mvp (zhouxiaoka/autoclip_mvp — no pushes since 2025-09-15; the author's successor zhouxiaoka/autoclip is active), Gophish (gophish/gophish — no pushes since 2024-09-23), GramAddict (GramAddict/bot — effectively unmaintained ~2 years; community continuation InstaAddict exists), InstaPy (InstaPy/InstaPy — inactive, latest release 2022-01-19), InstaLooter (althonos/InstaLooter — listed as dead/unmaintained in a 2026 ecosystem check), System Design 101 (ByteByteGoHq/system-design-101 — slow, last activity 2025-04-04).
- **Ambiguous identity (best match recorded, not certain):** Flightdeck (flightdeckhq/flightdeck vs scasella/claude-flightdeck), Humanizer (blader/humanizer is the plugin-marketplace one; HafidIdrissi/humanizer and harshaneel/humanize also exist), Zero Breach Toolkit (interplains/Zero-Breach-Toolkit vs gl00myb0y/Zero-Breach-Toolkit — two live repos, same project), OpenSEO (every-app/open-seo is the established match; duckduckdeploy/openseo uses the same pitch), Keepa MCP (no canonical repo — Keepa's official MCP is hosted at keepa.com/mcp; purahmanian/keepa-mcp is the clearest unofficial name match), TurboFieldfare (owner conflict, above). **[All six resolved Nov 28, 2026 — see the description + keyword research pass section.]**

### Verification table — all 147 (Nov 28, 2026)
Method key: API = GitHub connector data (archived flag + pushed_at seen). WEB = web-search fallback after connector rate limits (archived status sometimes not visible; dates from repo pages/releases).

| Tool | Repo | Status | Last activity |
|---|---|---|---|
| andrej-karpathy-skills | multica-ai/andrej-karpathy-skills | Active (API) | 2026-04-20 |
| awesome-claude-code | hesreallyhim/awesome-claude-code | Active (API) | 2026-11-28 |
| Book to Skill | virgiliojr94/book-to-skill | Active (API) | 2026-11-24 |
| brag | latent-spaces/brag | Active (API) | 2026-11-15 |
| Claude Code Setup | anthropics/claude-plugins-official (plugin) | Active (WEB) | unknown |
| Claude-Mem | thedotmack/claude-mem | Active (WEB) | 2026-11-02 |
| claude-squad | smtg-ai/claude-squad | Active (WEB) | 2026-11-13 |
| claude-subconscious | letta-ai/claude-subconscious | Active (API) | 2026-09-25 |
| Clawd Actor | BrianHuang813/clawd-actor | Active (WEB) | unknown |
| Craft Anything | storytold/craft-anything | Active (API) | 2026-11-28 |
| Diagram Design | cathrynlavery/diagram-design | Active (WEB) | unknown |
| Fabric | danielmiessler/fabric | Active (WEB) | unknown |
| Flightdeck | flightdeckhq/flightdeck | AMBIGUOUS (WEB) | unknown |
| Hallmark | Nutlope/hallmark | Active (WEB) | unknown |
| hcom | aannoo/hcom | Active (WEB) | unknown |
| Headroom | headroomlabs-ai/headroom | Active, renamed (WEB) | unknown |
| Humanizer | blader/humanizer | AMBIGUOUS (WEB) | unknown |
| I Have ADHD | ayghri/i-have-adhd | Active (WEB) | 2026-10-11 |
| Impeccable | pbakaus/impeccable | Active (WEB) | 2026-10-26 |
| Last 30 Days | mvanhorn/last30days-skill | Active (WEB) | 2026-11-22 |
| lemo-opuscar | lemomo-ai/lemo-opuscar | Active (WEB) | 2026-10-22 |
| No AI Slop | petergyang/no-ai-slop | Active (WEB) | unknown |
| Ponytail | DietrichGebert/ponytail | Active (WEB) | 2026-10-29 |
| REA | morluto/rea | Active (WEB) | unknown |
| Scientific Agent Skills | K-Dense-AI/scientific-agent-skills | Active (WEB) | 2026-09-29 |
| superpowers | obra/superpowers | Active (WEB) | 2026-11-03 |
| Task Observer | rebelytics/one-skill-to-rule-them-all | Active (WEB) | 2026-11-05 |
| tdd-guard | nizos/tdd-guard | Active (WEB) | 2026-11-03 |
| UI/UX Pro Max | nextlevelbuilder/ui-ux-pro-max-skill | Active (WEB) | 2026-11-27 |
| FreeLLMAPI | tashfeenahmed/freellmapi | Active (API) | 2026-11-28 |
| Invidious | iv-org/invidious | Active (API) | 2026-11-27 |
| LibreChat | LibreChat-AI/LibreChat | Active, renamed (API) | 2026-11-28 |
| LiteLLM | BerriAI/litellm | Active (API) | 2026-11-28 |
| Locally Uncensored | PurpleDoubleD/locally-uncensored | Active (API) | 2026-11-24 |
| Ollama | ollama/ollama | Active (API) | 2026-11-28 |
| OmniRoute | cheaper-inference/OmniRoute | Active, renamed (API) | 2026-11-28 |
| Onyx | onyx-dot-app/onyx | Active, renamed from Danswer (API) | 2026-11-28 |
| Open Notebook | lfnovo/open-notebook | Active (API) | 2026-11-18 |
| Open WebUI | open-webui/open-webui | Active (API) | 2026-11-27 |
| OpenClaude | Twigpine/openclaude | Active, renamed (API) | 2026-11-26 |
| opencode | anomalyco/opencode | Active, renamed (API) | 2026-11-28 |
| RAGFlow | infiniflow/ragflow | Active (API) | 2026-11-27 |
| Switchyard | NVIDIA-NeMo/Switchyard | Active (API) | 2026-11-28 |
| Vane | ItzCrazyKns/Vane | Active, renamed from Perplexica (API) | 2026-09-01 |
| Dify | langgenius/dify | Active (API) | 2026-11-28 |
| Agency Agents | msitarzewski/agency-agents | Active (API) | 2026-11-09 |
| Agent Reach | Panniantong/Agent-Reach | Active (API) | 2026-11-24 |
| Agent Zero | agent0ai/agent-zero | Active (API) | 2026-11-27 |
| agenticSeek | Fosowl/agenticSeek | Active (API) | 2026-11-17 |
| Codebase Memory MCP | DeusData/codebase-memory-mcp | Active (API) | 2026-11-28 |
| CrewAI | crewAIInc/crewAI | Active (API) | 2026-11-28 |
| Graft | trailhq/Trail-Code | Active, renamed (API) | 2026-11-28 |
| LangChain | langchain-ai/langchain | Active (API) | 2026-11-28 |
| OpenHands | OpenHands/OpenHands | Active, renamed (API) | 2026-11-28 |
| Ruflow | ruvnet/ruflo | Active (API) | 2026-11-28 |
| Browser Use | browser-use/browser-use | Active (API) | 2026-11-28 |
| Camofox Browser | jo-inc/camofox-browser | Active (API) | 2026-11-24 |
| changedetection.io | dgtlmoon/changedetection.io | Active (API) | 2026-11-28 |
| Crawl4AI | unclecode/crawl4ai | Active (API) | 2026-11-23 |
| Playwright MCP | microsoft/playwright-mcp | Active (API) | 2026-11-27 |
| Scrapling | D4Vinci/Scrapling | Active (API) | 2026-11-28 |
| ArtCraft | storytold/artcraft | Active (API) | 2026-11-28 |
| AutoClip_mvp | zhouxiaoka/autoclip_mvp | Active, dormant since 2025-09 (API) | 2025-09-15 |
| HeyGem (Duix-Avatar) | duixcom/Duix-Avatar | Active, renamed (API) | 2026-04-21 |
| Hyperframes | heygen-com/hyperframes | Active (API) | 2026-11-28 |
| MuMuAINovel | xiamuceer-j/MuMuAINovel | Active (API) | 2026-11-13 |
| Open Generative AI | Anil-matcha/Open-Generative-AI | Active, renamed (API) | 2026-11-28 |
| Open Higgsfield AI | Anil-matcha/Open-Generative-AI | DUPLICATE of above (API) | 2026-11-28 |
| OpenMontage | OpenMontageInc/OpenMontage | Active (API) | 2026-11-16 |
| PersonaLive | GVCLab/PersonaLive | Active (API) | 2026-08-28 |
| ppt-master | hugohe3/ppt-master | Active (API) | 2026-11-28 |
| Presenton | presenton/presenton | Active (API) | 2026-11-23 |
| Redink | HisMax/RedInk | Active (API) | 2026-11-27 |
| Remotion | remotion-dev/remotion | Active (API) | 2026-11-28 |
| AutoHedge | The-Swarm-Corporation/AutoHedge | Active (API) | 2026-05-11 |
| Fincept Terminal | Fincept-Corporation/FinceptTerminal | Active (API) | 2026-11-19 |
| OpenTerminal | ErTasselli/OpenTerminal | Active (API) | 2026-10-06 |
| TradingAgents | TauricResearch/TradingAgents | Active (API) | 2026-11-25 |
| Vibe Trading | HKUDS/Vibe-Trading | Active (API) | 2026-11-28 |
| Ghidra | NationalSecurityAgency/ghidra | Active (API) | 2026-11-27 |
| God's Eye View | bilawalsidhu/gods-eye-view | Active, renamed from WorldView (API) | 2026-11-28 |
| Gophish | gophish/gophish | Active, dormant since 2024-09 (API) | 2024-09-23 |
| h4cker | The-Art-of-Hacking/h4cker | Active (API) | 2026-11-17 |
| hashcat | hashcat/hashcat | Active (API) | 2026-11-28 |
| Heretic | p-e-w/heretic | ARCHIVED (API) | 2026-11-28 |
| KIPI | assafkip/kipi | Active (API) | 2026-10-22 |
| mitmproxy | mitmproxy/mitmproxy | Active (API) | 2026-11-23 |
| Nuclei | projectdiscovery/nuclei | Active (API) | 2026-11-26 |
| Shannon | KeygraphHQ/shannon | Active (API) | 2026-11-25 |
| sqlmap | sqlmapproject/sqlmap | Active (API) | 2026-11-24 |
| Strix | usestrix/strix | Active (WEB) | unknown |
| TruffleHog | trufflesecurity/trufflehog | Active (WEB) | unknown |
| Zero Breach Toolkit | interplains/Zero-Breach-Toolkit | AMBIGUOUS (WEB) | unknown |
| Agentic Inbox | cloudflare/agentic-inbox | Active (API) | 2026-04-23 |
| AI Job Search | ai-job-search-dev/ai-job-search | Active, probable rename (WEB) | unknown |
| ai-website-cloner-template | JCodesMore/ai-website-cloner-template | Active (WEB) | unknown |
| Claude Ads | AgriciDaniel/claude-ads | Active (WEB) | unknown |
| harper | Automattic/harper | Active (WEB) | unknown |
| meetily | Zackriya-Solutions/meetily | Active, renamed (WEB) | unknown |
| n8n | n8n-io/n8n | Active (API) | 2026-11-27 |
| OpenSEO | every-app/open-seo | AMBIGUOUS (WEB) | 2026-10-27 |
| PaddleOCR | PaddlePaddle/PaddleOCR | Active (API) | 2026-06-26 |
| trycompai/crm | trycompai/crm | Active (WEB) | unknown |
| Claudegram | vvselijah/Claudegram | Active (WEB) | unknown |
| GramAddict | GramAddict/bot | Active, effectively unmaintained (WEB) | unknown |
| InstaLooter | althonos/InstaLooter | Active, reportedly unmaintained (WEB) | unknown |
| InstaPy | InstaPy/InstaPy | Active, inactive since 2022 (WEB) | 2022-01-19 |
| instagram-scraper | arc298/instagram-scraper | NOT FOUND — repo deleted (WEB) | — |
| instagrapi | subzeroid/instagrapi | Active (API) | 2026-09-21 |
| 33-js-concepts | leonardomso/33-js-concepts | Active (API) | 2026-04-12 |
| Academic Research Skills | Imbad0202/academic-research-skills | Active (API) | 2026-11-26 |
| build-your-own-x | codecrafters-io/build-your-own-x | Active (API) | 2026-11-26 |
| MiniMind | jingyaogong/minimind | Active (API) | 2026-11-23 |
| MiroFish | 666ghj/MiroFish | Active (API) | 2026-10-16 |
| OpenMAIC | THU-MAIC/OpenMAIC | Active (API) | 2026-11-28 |
| OpenViking | volcengine/OpenViking | Active (API) | 2026-11-28 |
| System Design 101 | ByteByteGoHq/system-design-101 | Active, slow (API) | 2025-04-04 |
| Cactus Compute | cactus-compute/cactus | Active (WEB) | unknown |
| ESP32 iPhone Agent | onehumanbeing/esp32-iphone-agent | Active (WEB) | unknown |
| omarchy | omacom/omarchy | Active, renamed (WEB) | unknown |
| Open LLM VTuber | Open-LLM-VTuber/Open-LLM-VTuber | Active (WEB) | 2026-05-15 |
| vphone-cli | Lakr233/vphone-cli | Active (WEB) | unknown |
| Raea (Render Anything Engine) | shinyobjectz/raea | Active (WEB) | unknown |
| GSAP | greensock/GSAP | Active (WEB) | 2026-11-04 |
| React Bits | DavidHDev/react-bits | Active (WEB) | unknown |
| 21st.dev | serafimcloud/21st | Active (WEB) | unknown |
| Tremor | tremorlabs/tremor | Active (WEB) | unknown |
| Google Stitch | — (Google Labs product) | NOT FOUND — no public repo (WEB) | — |
| Harness2 | google-research/harness2 | Active (WEB) | unknown |
| Keepa MCP | purahmanian/keepa-mcp | AMBIGUOUS (WEB) | unknown |
| OpenChart | longsurf-ai/openchart | Active (WEB) | unknown |
| awesome (sindresorhus/awesome) | sindresorhus/awesome | Active (WEB) | 2026-06-16 |
| G0DM0D3 | elder-plinius/G0DM0D3 | Active (WEB) | unknown |
| jev-kit | jonathanavis96/jev-kit | Active (WEB) | unknown |
| API Anything | goodnight000/api-anything | Active (WEB) | unknown |
| Coolify | coollabsio/coolify | Active (WEB) | unknown |
| Maxun | getmaxun/maxun | Active (WEB) | 2026-10-26 |
| Langflow | langflow-ai/langflow | Active (WEB) | 2026-11-04 |
| Supabase | supabase/supabase | Active (WEB) | unknown |
| Stirling PDF | Stirling-Tools/Stirling-PDF | Active (WEB) | unknown |
| TurboFieldfare | drumih/turbo-fieldfare | AMBIGUOUS owner (WEB) | unknown |
| Orca (NEW) | stablyai/orca | Active (API) | 2026-11-28 |
| muse-gadget-sdk (NEW) | facebookincubator/muse-gadget-sdk | Active (API) | 2026-11-28 |
| TRELLIS.2 (NEW) | microsoft/TRELLIS.2 | Active (API) | 2026-07-10 |
| Depth Anything V2 (NEW) | DepthAnything/Depth-Anything-V2 | Active (API) | 2026-03-24 |
| Instant Meshes (NEW) | wjakob/instant-meshes | Active, dormant since 2022 (API) | 2022-01-03 |
| cmpunlocker (NEW) | amoghmunikote/cmpunlocker | Active (API) | 2026-10-28 |

### Tyler's own GitHub repos — AndersonPhotoVideo (verified Nov 28, 2026)
Source: Nov 28, 2026 security audit via the GitHub connector, re-verified the same day during this refresh. All clean and unchanged — no new, renamed, deleted, or newly-public repos, and no foreign commits (newest activity is Tyler's own Nov 16, 2026 work on winston-companion).

**Private (8):**
- winston-companion — the ESP32 Winston companion build (fw 0.20.1 line) — last push 2026-11-16
- studio-platform — self-hosted platform for photographers: galleries, CRM, contracts, invoices, booking, client portal, portfolio — last push 2026-10-13
- agent-hq — visual display of his Grok bots as chibi sprites doing real work (desktop-pets HQ) — last push 2026-10-31
- file-drop — camera-card import assistant and cross-drive duplicate finder (Tauri v2, Rust + React) — last push 2026-09-14
- desk-widgets-lab — desktop widgets experiments — last push 2026-08-19
- signal-platform — last push 2026-11-04
- claude-crab-mcp — last push 2026-08-15
- Desktop-Tray — last push 2026-08-15

**Public (1):**
- odysseus — fork of odysseus-dev/odysseus ("Self-hosted AI workspace"), untouched since it was forked — last push 2026-08-04

## Nov 28, 2026 update — Instagram video cross-check (+106 tools) and the security shelf split three ways

Ordered by Tyler Nov 28, 2026: “i want everything from the videos on the list” and “the offensive gear should have its own category.” Method: every saved post in the “github” (64 fetched), “Ai” (177 fetched) and “LEARN AI” (25 fetched) collections on @andersonphotovideo was pulled through the Instagram connector — 267 saved items reviewed, plus 1 from “software eng.” (The “Ai” collection header says 189 items and “software eng” says 2; the connector returned 177 and 1 — the rest appear removed or unavailable.) Captions plus the connector's per-reel content summaries yielded 1,174 tool mentions (671 unique names), diffed against the 147. Every addition below was verified on GitHub through the connector (search + direct repo reads), except proprietary products flagged “no public repo” (the Google Stitch precedent). 15 saves named no identifiable tool — listed at the end of this section.

**New headline counts: 253 tools total — 45 DIRECT / 15 CAPABILITY / 193 NONE UNTIL USED.** The share that can touch AI output at all is 60 of 253.

### The split (Category G → G + L + M)
- Category G is now “Security — defensive & inspection”: TruffleHog, Zero Breach Toolkit, mitmproxy and Nuclei stayed; Wireshark, Burp Suite, BlueTeam-Tools, Bitwarden and Nearby Glasses joined. The “Legitimate uses” note stays here.
- New Category L — “Offensive security / red team”: hashcat, sqlmap, Gophish, Ghidra, Shannon, Strix, h4cker and Heretic moved here (Heretic's status notes unchanged), joined by 16 additions from the pentest reels. The Kali Linux note moved to this category's header — Kali is the pentest distro.
- New Category M — “OSINT & intel”: God's Eye View and KIPI moved here, joined by SpiderFoot, Sherlock, Photon, Shodan, OSINT4ALL, SatDump and RuView.
Nothing was removed; every moved tool kept its kind, effect and existing notes.

### Added Nov 28, 2026 — video cross-check (106 tools)

**Category A — Claude Code skills, plugins & session extensions (10):**
- gstack — Skill pack (Garry Tan) — his exact Claude Code setup: 23 opinionated tools playing CEO, designer, eng-manager and reviewer roles — garrytan/gstack — ACTIVE (~142.9k stars)
  - Researched description (Nov 28, 2026): Garry Tan's Claude Code setup: 23 opinionated tools that serve as CEO, designer, engineering manager, release manager, documentation engineer, and QA. It is written in TypeScript.
  - How it's used: A person installs it into Claude Code and invokes its role-based tools while planning, building, and reviewing software.
  - Keywords: claude code setup, agent roles, ceo designer engineering manager, opinionated workflow, code review qa, release management, typescript, developer tools
- Matt Pocock Skills — Skill pack — “skills for real engineers,” straight from Pocock's own agent directory — mattpocock/skills — ACTIVE (~334.7k stars)
  - Researched description (Nov 28, 2026): A collection of agent skills for real engineers, taken straight from Matt Pocock's own .agents directory. The skills encode his engineering workflows for use by coding agents.
  - How it's used: A person installs the skills into their coding agent and invokes them during everyday software engineering work.
  - Keywords: agent skills, software engineering workflow, coding agent, developer productivity, skill.md files, engineering practices, claude code codex
- Marketing Skills for Claude Code — Skill pack — CRO, copywriting, SEO, analytics and growth-engineering skills — coreyhaines31/marketingskills — ACTIVE (~63.2k stars)
  - Researched description (Nov 28, 2026): A collection of markdown agent skills focused on marketing tasks, built for technical marketers and founders. It covers conversion optimization, copywriting, SEO, analytics, and growth engineering.
  - How it's used: A person installs the skills with npx skills or as a Claude Code plugin and asks their agent to do marketing work such as CRO, copy, or SEO audits.
  - Keywords: marketing skills, conversion rate optimization cro, copywriting, seo audit, analytics tracking, growth engineering, a/b testing, paid ads, agent skills, claude code plugin
- taste-skill — Skill pack — gives coding agents design taste: art direction, reference images, a browser check instead of generic output — Leonxlnx/taste-skill — ACTIVE (~122.6k stars)
  - Researched description (Nov 28, 2026): An agent skill that gives coding agents design taste through art direction, reference images, and a browser check, so they build polished websites instead of generic AI pages. The repo now centers on its design-taste-frontend skill.
  - How it's used: A person installs it with npx skills or as a plugin and lets their coding agent apply it when building or redesigning a frontend.
  - Keywords: frontend design, art direction, anti generic ai slop, web design taste, landing page polish, reference images, browser visual check, agent skill, ui layout typography
- Emil Kowalski Skills (emil-design-eng) — Skill pack — skills for designers and engineers — emilkowalski/skills — ACTIVE (~60.9k stars)
  - Researched description (Nov 28, 2026): Skills for designers and engineers, based on Emil Kowalski's experience at Vercel and Linear, to help make better animation and interface design decisions. The collection includes emil-design-eng, animation building and review, animation performance, and Apple design principles.
  - How it's used: A person installs the skills with npx skills and invokes them when building or reviewing UI components, animations, and interactions.
  - Keywords: design engineering, ui animation, motion design, easing curves, component polish, micro-interactions, animation review, agent skills, frontend craft
- find-skills — Skill — finds and installs the right skill for a task; the skills.sh discovery skill, living in vercel-labs/skills — ACTIVE
  - Researched description (Nov 28, 2026): The open agent skills tool behind npx skills. It provides the CLI and discovery skill used to find and install agent skills, including from skills.sh.
  - How it's used: A person runs npx skills to search for, add, and manage skills for their coding agent.
  - Keywords: skill discovery, install skills, npx skills cli, skills.sh, agent skills registry, find agent capabilities, typescript cli, package installer
- dark-psychology-skills — Skill pack — 13 negotiation & persuasion skills for agents, distilled from psyops/behavioral books — YannisKiefer/dark-psychology-skills — ACTIVE (small). Persuasion content — handle with care
  - Researched description (Nov 28, 2026): Thirteen negotiation and persuasion skills for AI agents, distilled in plain English from 36 books covering CIA psyops, FBI behavior material, propaganda science, and dark psychology. It is MIT licensed.
  - How it's used: A person installs the skills into an agent and invokes them when preparing for negotiations or analyzing persuasive tactics.
  - Note: Persuasion/manipulation subject matter; description is the repo's own framing.
  - Keywords: negotiation, persuasion tactics, influence psychology, social engineering awareness, manipulation patterns, agent skills, communication strategy, behavioral psychology
- Everything Claude Code — Toolkit — agents, commands, skills, rules and hooks: a full Claude Code operating setup — affaan-m/ECC — ACTIVE
  - Researched description (Nov 28, 2026): A large Claude Code operating setup — described in its README as an agent harness operating system — bundling agents, commands, skills, rules, and hooks. It aims to provide a complete working configuration rather than a single tool.
  - How it's used: A person clones or installs the collection into their Claude Code environment and uses its agents, commands, and hooks as their daily setup.
  - Note: GitHub search API returned an odd 'Copy of affaan-m/everything-claude-code' description for the exact repo; description above is grounded in its README instead.
  - Keywords: claude code setup, agent harness, commands skills rules hooks, operating system for agents, complete configuration, developer workflow, anthropic tooling
- claude-video — Skill — the /watch skill: downloads a video, extracts frames, transcribes it and hands it all to Claude — bradautomates/claude-video — ACTIVE (~22.1k stars)
  - Researched description (Nov 28, 2026): A skill that gives Claude the ability to watch a video: its /watch command downloads the video, extracts frames, and transcribes it, then hands all of that to Claude. It lets Claude answer questions about video content it cannot natively view.
  - How it's used: A person runs /watch on a video in Claude Code and then asks Claude questions about what happens in it.
  - Keywords: watch video, video transcription, frame extraction, video understanding, youtube analysis, slash command skill, multimodal workaround, claude code
- Claude HUD — Plugin — heads-up display for Claude Code sessions: context usage, active tools, running agents, todo progress — jarrodwatts/claude-hud — ACTIVE (~29.3k stars)
  - Researched description (Nov 28, 2026): A Claude Code plugin that shows what is happening in a session: context usage, active tools, running agents, and todo progress. It acts as a heads-up display over the terminal session.
  - How it's used: A person installs the plugin and watches its display while Claude Code works to track context and progress at a glance.
  - Keywords: heads up display hud, context usage monitor, session visibility, token context meter, agent activity, todo progress, claude code plugin, status line

**Category B — Model gateways, local runners & AI platforms (11):**
- Cursor — AI code editor (proprietary; no public repo) — the AI-first editor the coding reels benchmark everything against
  - Researched description (Nov 28, 2026): Cursor is Anysphere's proprietary AI code editor, built on a VS Code base, that plans, writes, and reviews code using agents that understand the whole codebase. It is offered across desktop editor, CLI, web, and mobile surfaces.
  - How it's used: A person opens a project in the editor and prompts the agent to edit files, run commands, and review changes in place.
  - Note: proprietary, no public repo
  - Keywords: AI code editor, IDE, agentic coding, codebase-aware chat, autocomplete, multi-file edits, VS Code fork, pair programming, code review, developer tool
- Antigravity — Agentic IDE/platform (Google, proprietary; no public repo) — agent-first Editor + Manager surfaces, public preview since Nov 2025; Google is steering Gemini CLI users here
  - Researched description (Nov 28, 2026): Google Antigravity is Google's proprietary agentic development platform, launched in public preview in November 2025 and built around the Gemini model family. It combines an AI-powered Editor view with a Manager surface for spawning and orchestrating multiple agents that plan, execute, and verify tasks across editor, terminal, and browser.
  - How it's used: A person works hands-on in the Editor view or dispatches agents from the Manager surface and reviews the artifacts they produce.
  - Note: proprietary, no public repo
  - Keywords: agentic IDE, Google, Gemini, agent manager, mission control, multi-agent orchestration, AI code editor, artifacts, autonomous coding, developer platform
- LM Studio — Local model runner app (proprietary) — the GUI alternative to Ollama for running local models
  - Researched description (Nov 28, 2026): LM Studio is a proprietary desktop app for discovering, downloading, and running LLMs locally on your own computer, with a chat interface and model management. It runs models via llama.cpp and, on Apple Silicon, MLX, and can serve local models on OpenAI-like endpoints.
  - How it's used: A person searches the in-app catalog, downloads a model, and chats with it locally or serves it to other apps.
  - Note: proprietary, no public repo
  - Keywords: local LLM, desktop app, model runner, GGUF, MLX, llama.cpp, offline AI, Hugging Face downloads, local server, OpenAI-compatible API, GUI
- OpenRouter — Hosted gateway (service; no self-host repo) — one API key and endpoint routing to hundreds of models
  - Researched description (Nov 28, 2026): OpenRouter is a hosted service that puts hundreds of AI models from many providers behind one OpenAI-compatible API endpoint and a single API key. It handles provider routing, fallbacks, and unified billing so callers switch models by changing a model string.
  - How it's used: A person gets one API key, points an OpenAI-style client at OpenRouter's endpoint, and picks any model by its ID.
  - Note: proprietary, no public repo
  - Keywords: API gateway, model routing, unified API, single API key, OpenAI-compatible, multi-provider, LLM access, fallback routing, pay-as-you-go, model catalog
- llama.cpp — Local inference engine — LLM inference in C/C++; the engine family under the llama.cpp builds staged for Tyler's Hermes stack — ggml-org/llama.cpp — ACTIVE (~136.5k stars)
  - Researched description (Nov 28, 2026): llama.cpp is an LLM inference engine written in plain C/C++ with no dependencies, aimed at running models with minimal setup on a wide range of hardware locally and in the cloud. It uses the GGUF file format with integer quantization and supports CPU, Apple Silicon Metal, CUDA, Vulkan, and hybrid CPU+GPU inference.
  - How it's used: A person runs llama-cli or llama-server with a GGUF model file to chat locally or serve an HTTP API.
  - Keywords: LLM inference, C/C++, GGUF, quantization, local models, CPU inference, Metal, CUDA, ggml, llama-server, on-device AI
- vLLM — Serving engine/library — high-throughput, memory-efficient LLM inference and serving — vllm-project/vllm — ACTIVE (~97.8k stars)
  - Researched description (Nov 28, 2026): vLLM is a high-throughput, memory-efficient LLM inference and serving library, originally developed at UC Berkeley's Sky Computing Lab. Its PagedAttention algorithm manages attention key/value memory efficiently, alongside continuous batching and support for many Hugging Face model architectures.
  - How it's used: A person installs it with pip and serves a model behind an API or runs offline batch inference for many requests at once.
  - Keywords: LLM serving, inference engine, PagedAttention, high throughput, continuous batching, KV cache, Python, GPU serving, Hugging Face models, OpenAI-compatible server
- LocalAI — Local AI engine — run LLMs, vision, voice, image and video models on your own hardware, no cloud — mudler/LocalAI — ACTIVE (~50.6k stars)
  - Researched description (Nov 28, 2026): LocalAI is an open-source engine for running open models — LLMs, vision, voice, image, and video — on your own machines, with no GPU required. Its API speaks the OpenAI and Anthropic formats, so it acts as a drop-in replacement for cloud APIs for local inference.
  - How it's used: A person installs it via script or Docker, loads a model from its gallery or Hugging Face, and calls it through the web UI or the OpenAI-style API.
  - Keywords: local AI, self-hosted, OpenAI alternative, drop-in API, LLM, image generation, speech, video models, consumer hardware, on-prem, Docker
- Aider — Coding agent app — AI pair programming in the terminal — Aider-AI/aider — ACTIVE (~50.3k stars)
  - Researched description (Nov 28, 2026): Aider is an open-source command-line tool for AI pair programming in the terminal, letting you pair with LLMs to start a project or build on an existing codebase. It maps your whole codebase, edits files directly across 100+ languages, and git-commits changes with sensible messages.
  - How it's used: A person runs aider inside a git repo, adds files to the chat, and asks for changes that are applied and committed.
  - Keywords: pair programming, terminal, CLI, coding assistant, git commits, repo map, code editing, Python, LLM-agnostic, local models
- Cline — Coding agent — autonomous coding agent as an SDK, IDE extension or CLI — cline/cline — ACTIVE (~72k stars)
  - Researched description (Nov 28, 2026): Cline is an open-source autonomous coding agent available as an SDK, an IDE extension, a desktop app, and a CLI. It reads project structure, makes coordinated changes across a codebase, and executes terminal commands with human-in-the-loop approval or optional auto-approve.
  - How it's used: A person installs the VS Code or JetBrains extension, or the CLI, and gives it a coding task to plan and carry out with approvals.
  - Keywords: autonomous coding agent, IDE extension, VS Code, CLI, SDK, TypeScript, human-in-the-loop, headless CI/CD, MCP, multi-agent
- Gemini CLI — Coding agent app (Google) — Gemini in the terminal — google-gemini/gemini-cli — ACTIVE (~109.3k stars)
  - Researched description (Nov 28, 2026): Gemini CLI is Google's open-source (Apache 2.0) AI agent that brings Gemini models directly into the terminal. The repo is now maintained for enterprise Gemini Code Assist workflows on Google Cloud, and the tool handles coding plus tasks like content generation, research, and file and command operations.
  - How it's used: A person installs it with npm or Homebrew, runs gemini in a project folder, and prompts it to work on code and tasks from the shell.
  - Keywords: terminal agent, Google Gemini, CLI, open source, coding assistant, command line, MCP, Code Assist, TypeScript, Google Cloud
- Codex — Coding agent app (OpenAI) — lightweight coding agent that runs in your terminal — openai/codex — ACTIVE (~136.7k stars)
  - Researched description (Nov 28, 2026): Codex CLI is OpenAI's lightweight, open-source coding agent that runs locally in your terminal. It reads and modifies project files, executes commands in a sandbox with approval controls, and connects to OpenAI models or a ChatGPT plan.
  - How it's used: A person installs it with npm or Homebrew, runs codex in a repo, and asks it to write, edit, and test code.
  - Keywords: coding agent, terminal, OpenAI, CLI, Rust, sandbox, code editing, command execution, ChatGPT plan, MCP

**Category C — Agents, multi-agent frameworks, MCP & context tools (27):**
- Hermes — Agent harness/app (Nous Research) — “the agent that grows with you”; the harness family Tyler's local PC agent runs in — NousResearch/hermes-agent — ACTIVE (~266.7k stars)
  - Researched description (Nov 28, 2026): Hermes Agent is Nous Research's self-improving AI agent, described in its repo as 'the agent that grows with you.' It has a built-in learning loop that creates skills from experience, keeps agent-curated memory and past-conversation search, and runs via a terminal TUI or a messaging gateway on platforms including Telegram, Discord, Slack, WhatsApp and Signal.
  - How it's used: A person installs it, connects a model provider, and chats with it in the terminal or through a messaging app while it runs tools, schedules tasks and spawns subagents.
  - Keywords: personal agent, self-improving agent, persistent memory, agent skills, learning loop, messaging gateway, terminal TUI, subagents, Python agent harness, cron automations
- OpenClaw — Agent platform — personal AI agent that does things across any OS/platform; began as Clawdbot — openclaw/openclaw — ACTIVE (~395.4k stars)
  - Researched description (Nov 28, 2026): OpenClaw is a personal AI agent platform described in its repo as 'The AI that really does things. Any OS. Any Platform.' It runs as a self-hosted assistant that owns its data and acts across platforms; it began as Clawdbot.
  - How it's used: A person self-hosts OpenClaw on their own machine or server and interacts with it as a personal assistant that executes tasks.
  - Keywords: personal AI assistant, self-hosted agent, cross-platform agent, own your data, TypeScript, Clawdbot, Moltbot, agent platform, task execution
- Pi — Agent toolkit — unified LLM API, agent loop, TUI and coding agent CLI — earendil-works/pi — ACTIVE (~124.5k stars)
  - Researched description (Nov 28, 2026): Pi is an AI agent toolkit whose repo description lists a unified LLM API, an agent loop, a TUI and a coding agent CLI. It provides the building blocks other agent harnesses, including PRIME Agent, are built on.
  - How it's used: A developer uses its CLI coding agent directly or imports its unified LLM API and agent loop to build their own agent.
  - Keywords: agent toolkit, unified LLM API, agent loop, coding agent CLI, terminal UI, TypeScript, multi-provider models, agent harness foundation, pi-mono
- PRIME Agent — Agent harness (Prime Intellect) — self-improving agent for coding workflows and long-running autonomous tasks — PrimeIntellect-ai/prime-agent — ACTIVE (~23k stars)
  - Researched description (Nov 28, 2026): PRIME Agent is Prime Intellect's open-source self-improving coding and research agent for general and long-running work, built on pi. It is designed around a Recursive Language Model that treats context as variables and subagents as function calls in a persistent REPL, plus a Continual Harness that stores prompts, memories, skills and subagent specs as durable, refinable state.
  - How it's used: A person installs the prime-agent CLI, runs it inside a project directory, and lets it work through long coding or research tasks, optionally in autonomous mode.
  - Keywords: self-improving harness, recursive language model, continual harness, long-horizon tasks, coding agent, persistent REPL, subagent delegation, autonomous evaluation, skills and memory, Prime Intellect
- herdr — Agent runtime — the terminal runtime/multiplexer that fleets of coding agents live on — herdrdev/herdr — ACTIVE (~53.4k stars)
  - Researched description (Nov 28, 2026): Herdr is a terminal workspace manager and multiplexer for AI coding agents, described as the runtime coding agents live on. Like tmux it keeps panes running after detach, but it is mouse-first and agent-aware, showing each agent's working, blocked or done state in a sidebar, with a CLI and socket API for programmatic control.
  - How it's used: A person runs herdr in a project, starts coding agents like Claude Code or Codex in its panes, and watches or drives them across workspaces and tabs.
  - Keywords: terminal multiplexer, tmux alternative, agent runtime, coding agent panes, workspaces tabs panes, agent state tracking, Rust binary, session persistence, SSH detach reattach
- gastown — Orchestrator app — Gas Town, Steve Yegge's multi-agent workspace manager — gastownhall/gastown — ACTIVE (~18.9k stars)
  - Researched description (Nov 28, 2026): Gas Town is Steve Yegge's multi-agent workspace manager and orchestration system for Claude Code, GitHub Copilot, Codex, Gemini and other AI coding agents. It persists work state in git-backed hooks and a Beads ledger so context survives agent restarts, coordinating roles such as a Mayor coordinator, per-project rigs, worker polecats and a merge-queue refinery.
  - How it's used: A person initializes a town workspace with the gt CLI, adds projects as rigs, and directs a coordinator agent that dispatches and tracks work across many agents.
  - Keywords: multi-agent orchestration, workspace manager, Claude Code fleet, persistent work tracking, git worktrees, Beads ledger, Mayor coordinator, Go CLI gt, agent convoys
- Graphify — Context tool — turns any codebase, with its docs, SQL schemas, configs and PDFs, into a queryable knowledge graph — Graphify-Labs/graphify — ACTIVE (~154.6k stars)
  - Researched description (Nov 28, 2026): Graphify turns a codebase together with its docs, SQL schemas, configs and PDFs into a queryable knowledge graph, offered as a /graphify skill for Claude Code, Cursor, Codex and Gemini CLI. It uses local deterministic tree-sitter AST parsing with every edge explained and no vector store, outputting an interactive graph.html, a GRAPH_REPORT.md and a graph.json.
  - How it's used: A person installs the CLI, runs /graphify in their coding assistant, then queries the built graph instead of grepping through files.
  - Keywords: knowledge graph, codebase mapping, AST parsing, tree-sitter, code intelligence, dependency tracing, agent context, Python CLI, graph query, code documentation graph
- Composio — Tool platform — 1000+ toolkits, tool search and auth so agents can act across outside apps — ComposioHQ/composio — ACTIVE (~31.3k stars)
  - Researched description (Nov 28, 2026): Composio powers 1000+ toolkits, tool search, context management, authentication and a sandboxed workbench to help build AI agents that turn intent into action. Its SDK monorepo provides TypeScript and Python SDKs, a CLI, and provider adapters for frameworks such as OpenAI Agents, Claude Agent SDK, Vercel AI SDK and LangChain, with per-user sessions and managed OAuth.
  - How it's used: A developer creates a Composio session for a user, hands its tools to their agent framework, and lets the agent act in outside apps like GitHub, Slack and Gmail without building each integration.
  - Keywords: agent toolkits, tool search, managed authentication, OAuth integrations, 1000+ apps, agent SDK, Python TypeScript, MCP endpoint, tool execution, integrations platform
- Figma MCP — MCP server — provides Figma layout information to AI coding agents — GLips/Figma-Context-MCP — ACTIVE (~16.3k stars)
  - Researched description (Nov 28, 2026): Figma Context MCP, also called Framelink MCP for Figma, is an MCP server that provides Figma layout information to AI coding agents like Cursor. It simplifies and translates Figma API responses so only the most relevant layout and styling information reaches the model.
  - How it's used: A person configures the server with a Figma access token in their IDE, pastes a Figma file or frame link into agent chat, and asks the agent to implement the design.
  - Keywords: Model Context Protocol, MCP server, Figma API, design to code, layout metadata, Cursor agent, UI implementation, Framelink, figma-developer-mcp
- Mini-SWE-Agent — Agent framework — the ~100-line agent that solves GitHub issues or helps in your command line — SWE-agent/mini-swe-agent — ACTIVE (~10.2k stars)
  - Researched description (Nov 28, 2026): Mini-SWE-Agent is a roughly 100-line Python AI agent that solves GitHub issues or helps in the command line, with no tools other than bash and a completely linear history. Despite its minimal size it scores over 65% on the SWE-bench verified benchmark in its repo description.
  - How it's used: A person installs it with pip and runs the mini command to point an LLM of their choice at a GitHub issue or a terminal task.
  - Keywords: minimal coding agent, SWE-bench, GitHub issue solving, bash only, Python agent, software engineering agent, command line agent, benchmarking models, linear history
- OpenManus — Agent app — open-source general-purpose agent, the open Manus alternative — FoundationAgents/OpenManus — ACTIVE (~59.1k stars)
  - Researched description (Nov 28, 2026): OpenManus is an open-source framework for building general AI agents, created by contributors from MetaGPT as an open alternative to Manus that needs no invite code. It provides a general agent plus a data analysis agent, with browser automation and MCP tool integration, configured through LLM API settings.
  - How it's used: A person clones the repo, configures their LLM API keys, and runs python main.py to give the agent a prompt to carry out.
  - Keywords: general purpose agent, open Manus alternative, MetaGPT, Python agent framework, ReAct loop, browser automation, MCP tools, data analysis agent, multi-agent flow
- Open Interpreter — Agent app — coding agent optimized for low cost that executes code on your own machine — openinterpreter/openinterpreter — ACTIVE
  - Researched description (Nov 28, 2026): Open Interpreter lets LLMs run code such as Python, JavaScript and shell locally on your own computer through a ChatGPT-like terminal interface, as an open-source local implementation of code interpreter functionality. It asks for approval before executing code, and its current version has been rebuilt as a lightweight coding agent optimized for low cost and open or local models.
  - How it's used: A person installs it, runs interpreter in the terminal, and describes tasks in natural language for the agent to execute as code on their machine.
  - Note: Repo owner in current sources appears as OpenInterpreter/open-interpreter; task listed openinterpreter/open-interpreter — same project.
  - Keywords: local code execution, code interpreter, terminal agent, natural language computer control, Python JavaScript shell, open models, low cost agent, computer use, approval before run
- Odysseus — Agent workspace app — self-hosted AI workspace — odysseus-dev/odysseus — ACTIVE (~96k stars). Tyler holds a fork (see his own repos section)
  - Researched description (Nov 28, 2026): Odysseus is a self-hosted AI workspace for chat, agents, research, documents, email, notes, calendar and local model workflows. It bundles chat and agents with tools, MCP, files, shell, skills and memory, plus a hardware-aware Cookbook that recommends and serves local models.
  - How it's used: A person clones the repo and runs it with Docker Compose, then opens the local web UI to chat, run agents and manage models on their own hardware.
  - Keywords: self-hosted AI workspace, local-first AI, chat and agents, local model serving, Cookbook model recommendations, deep research, Docker Compose, MCP tools, private AI dashboard
- Paperclip — Agent management app — the open-source app for managing agents at work — paperclipai/paperclip — ACTIVE (~117.9k stars)
  - Researched description (Nov 28, 2026): Paperclip is an open-source Node.js server and React UI that orchestrates a team of AI agents to run a business, described as the app people use to manage agents at work. It provides org charts, budgets, governance, goal alignment, task ticketing, heartbeat scheduling and agent coordination from one dashboard.
  - How it's used: A person runs the paperclipai onboarding command, brings their own agents such as Claude Code or Codex, assigns them goals and tasks, and tracks their work and costs in the dashboard.
  - Keywords: agent management, agent orchestration, AI company, org chart, agent budgets, task manager for agents, heartbeat scheduling, Node.js React, governance approvals, multi-agent work
- LLM Council — App (Karpathy) — several models answer the same question, critique each other, and one synthesizes the final answer — karpathy/llm-council — ACTIVE
  - Researched description (Nov 28, 2026): LLM Council is Andrej Karpathy's web app in which several LLMs answer the same question, anonymously peer-review and rank each other's answers, and a designated chairman model synthesizes the final answer. It is a FastAPI and React app that routes the council through OpenRouter in its original design.
  - How it's used: A person types a question into the chat UI and receives one synthesized answer after the council models have answered and critiqued each other.
  - Keywords: multi-model deliberation, peer review, chairman synthesis, anonymous ranking, model ensemble, OpenRouter, FastAPI React, consensus answer, cross-model critique
- Code Review Graph — Context tool — local-first code-intelligence graph for MCP and CLI, so AI coding tools read only what matters — tirth8205/code-review-graph — ACTIVE (~33k stars)
  - Researched description (Nov 28, 2026): Code Review Graph is a local-first code intelligence graph for MCP and CLI that builds a persistent structural map of a codebase with Tree-sitter, stored in a local SQLite file. It serves compact, token-efficient review context over MCP so AI coding tools read only what a change touches, including impact and blast-radius analysis.
  - How it's used: A person installs it, runs its install and build commands for a repo, and their coding assistant queries the graph during reviews and coding tasks.
  - Keywords: code intelligence graph, code review context, MCP server, Tree-sitter AST, local-first SQLite, blast radius, token reduction, impact analysis, Python CLI, persistent codebase map
- LlamaIndex — Framework — the document-processing / RAG framework for LLM applications — run-llama/llama_index — ACTIVE (~53k stars)
  - Researched description (Nov 28, 2026): LlamaIndex is a data framework for LLM applications that connects custom data sources to large language models, providing document processing, indexing and retrieval for RAG. It offers data connectors, indexes, query engines and agent tooling in Python and TypeScript ecosystems.
  - How it's used: A developer loads their documents with its connectors, builds an index, and queries it so an LLM answers from their own data.
  - Note: Verified from task one-liner and well-known repo description; GitHub connector was rate-limited (HTTP 429) before this item could be re-fetched in this pass. Re-verified at merge against run-llama/llama_index — "LlamaIndex is the document processing platform for AI" (GitHub, Nov 28); description consistent with the repo.
  - Keywords: RAG framework, document indexing, data connectors, retrieval augmented generation, LLM applications, query engine, embeddings index, Python framework, custom data for LLMs
- LangGraph — Framework — build resilient, stateful agents as graphs — langchain-ai/langgraph — ACTIVE (~45.5k stars)
  - Researched description (Nov 28, 2026): LangGraph is a low-level orchestration framework for building resilient, stateful agents as graphs, from the LangChain team. It models agent workflows as nodes and edges with durable state, memory, human-in-the-loop controls and streaming.
  - How it's used: A developer defines nodes, edges and shared state in code, compiles the graph, and runs it as a long-lived multi-step agent workflow.
  - Note: Verified from task one-liner and well-known repo description; GitHub connector was rate-limited (HTTP 429) before this item could be re-fetched in this pass. Re-verified at merge against langchain-ai/langgraph — "Build resilient agents" (GitHub, Nov 28); description consistent with the repo.
  - Keywords: stateful agents, agent graphs, workflow orchestration, LangChain, durable execution, human in the loop, agent memory, multi-agent systems, Python JavaScript framework
- GraphRAG — Framework (Microsoft) — modular graph-based retrieval-augmented generation system — microsoft/graphrag — ACTIVE (~36.8k stars)
  - Researched description (Nov 28, 2026): GraphRAG is Microsoft's modular graph-based retrieval-augmented generation system designed to extract meaningful, structured data from unstructured text using LLMs. It builds a knowledge graph and community summaries from a corpus so queries can be answered with both local entity detail and global themes.
  - How it's used: A developer indexes a document corpus with its pipeline, then runs local or global graph-based queries against the built index.
  - Note: Verified from task one-liner and well-known repo description; GitHub connector was rate-limited (HTTP 429) before this item could be re-fetched in this pass. Re-verified at merge against microsoft/graphrag — "A modular graph-based Retrieval-Augmented Generation (RAG) system" (GitHub, Nov 28); description consistent with the repo.
  - Keywords: graph-based RAG, knowledge graph extraction, Microsoft Research, community summaries, global search local search, unstructured text indexing, entity relationships, retrieval augmented generation, Python pipeline
- LightRAG — Framework — simple and fast retrieval-augmented generation with knowledge graphs — HKUDS/LightRAG — ACTIVE (~40.9k stars)
  - Researched description (Nov 28, 2026): LightRAG is a simple and fast retrieval-augmented generation framework that incorporates graph structures into text indexing and retrieval. It extracts entities and relationships into a knowledge graph, combines them with vector representations, and uses dual-level retrieval for both specific entities and broader themes, with incremental updates instead of full index rebuilds.
  - How it's used: A developer inserts documents into LightRAG in Python, then queries it in modes such as local, global, hybrid or mix to answer questions over the corpus.
  - Keywords: graph RAG, dual-level retrieval, knowledge graph indexing, entity extraction, incremental updates, lightweight RAG, Python framework, HKUDS, vector plus graph search
- RAGAS — Framework — evaluation tooling to supercharge LLM/RAG application testing — vibrantlabsai/ragas — ACTIVE (~16.5k stars)
  - Researched description (Nov 28, 2026): Ragas is a toolkit for evaluating and optimizing LLM applications, providing objective metrics, intelligent test generation and data-driven insights. Its RAG metrics include faithfulness, response relevancy, context precision and context recall, judged with LLM-based and traditional methods.
  - How it's used: A developer pip-installs ragas, builds or generates an evaluation dataset, and runs evaluate() to score their RAG or LLM app's outputs.
  - Keywords: RAG evaluation, LLM app testing, faithfulness metric, context precision recall, test data generation, LLM-as-judge, Python library, evaluation metrics, LLMOps quality
- Qdrant — Vector database — high-performance, massive-scale vector search engine — qdrant/qdrant — ACTIVE (~35.8k stars)
  - Researched description (Nov 28, 2026): Qdrant is a high-performance, massive-scale vector database and vector search engine written in Rust. It stores embeddings with payload metadata and serves similarity search with filtering, for semantic search, recommendations and RAG.
  - How it's used: A developer runs Qdrant via Docker or cloud, upserts points with vectors and payloads through its API or client SDKs, and queries for nearest neighbors.
  - Note: Verified from task one-liner and well-known repo description; GitHub connector was rate-limited (HTTP 429) before this item could be re-fetched in this pass. Re-verified at merge against qdrant/qdrant — "High-performance, massive-scale Vector Database and Vector Search Engine" (GitHub, Nov 28); description consistent with the repo.
  - Keywords: vector database, vector search engine, embeddings storage, similarity search, Rust, semantic search, payload filtering, nearest neighbor, RAG retrieval backend
- Chroma — Vector store — search infrastructure for AI — chroma-core/chroma — ACTIVE (~29.8k stars)
  - Researched description (Nov 28, 2026): Chroma is open-source search infrastructure for AI, an embedding and vector store designed to make building LLM apps with retrieval easy. It stores documents, embeddings and metadata and serves similarity queries, runnable embedded in Python or as a client-server deployment.
  - How it's used: A developer creates a collection, adds documents or embeddings, and queries it for the most similar chunks to feed an LLM.
  - Note: Verified from task one-liner and well-known repo description; GitHub connector was rate-limited (HTTP 429) before this item could be re-fetched in this pass. Re-verified at merge against chroma-core/chroma — "Search infrastructure for AI" (GitHub, Nov 28); description consistent with the repo.
  - Keywords: vector store, embedding database, AI search infrastructure, similarity search, RAG retrieval, document collections, Python embedded database, semantic search, metadata filtering
- Pinecone — Vector database (hosted service; no self-host repo) — the managed vector DB the RAG reels build on
  - Researched description (Nov 28, 2026): Pinecone Database is a fully managed, serverless vector database with built-in full-text search, storing vectors and text in the same index for semantic, keyword and hybrid search. Pinecone's official site positions it for AI agents, search, recommendation systems and RAG, with integrated embedding and no infrastructure to manage.
  - How it's used: A developer signs up, creates an index through the console or API, upserts vectors, and queries it from their application using Pinecone's SDKs.
  - Keywords: managed vector database, serverless vector search, hosted embeddings index, hybrid search, semantic search, RAG backend, recommendation retrieval, cloud only, namespaces metadata filtering
- OpenAI Agents SDK — Framework — a lightweight, powerful framework for multi-agent workflows — openai/openai-agents-python — ACTIVE (~30.9k stars)
  - Researched description (Nov 28, 2026): The OpenAI Agents SDK is a lightweight yet powerful, provider-agnostic framework for building multi-agent workflows in Python. It provides agents with tools, handoffs between agents, guardrails, sessions and tracing, evolving from OpenAI's earlier Swarm experiment.
  - How it's used: A developer defines Agent objects with instructions and tools in Python, runs them with the Runner, and lets agents hand off tasks to each other.
  - Note: Verified from task one-liner and well-known repo description; GitHub connector was rate-limited (HTTP 429) before this item could be re-fetched in this pass. Re-verified at merge against openai/openai-agents-python — "A lightweight, powerful framework for multi-agent workflows" (GitHub, Nov 28); description consistent with the repo.
  - Keywords: multi-agent framework, agent handoffs, guardrails, tool calling agents, OpenAI, Python SDK, agent tracing, sessions, provider agnostic agents
- TextGrad — Framework — automatic “differentiation” via text: backpropagates LLM feedback to optimize prompts and systems — zou-group/textgrad — ACTIVE (~3.8k stars)
  - Researched description (Nov 28, 2026): TextGrad is a framework for automatic 'differentiation' via text: it backpropagates LLM-provided textual feedback through the components of a compound AI system to optimize variables such as prompts, code snippets and solutions. Its API mirrors PyTorch, with text loss functions and a textual gradient descent optimizer.
  - How it's used: A researcher pip-installs textgrad, defines variables and a TextLoss in PyTorch-style code, calls loss.backward(), and steps the optimizer to improve a prompt or system.
  - Keywords: textual gradients, prompt optimization, automatic differentiation, LLM feedback backpropagation, compound AI systems, PyTorch-style API, text loss, optimizer, Python framework
- SkillOpt — Framework (Microsoft) — text-space optimizer that trains reusable natural-language skills for frozen LLM agents — microsoft/SkillOpt — ACTIVE (~19.3k stars)
  - Researched description (Nov 28, 2026): SkillOpt is Microsoft's text-space optimizer that trains reusable natural-language skills for frozen LLM agents, treating a skill document as a trainable parameter outside the model. An optimizer model proposes bounded add, delete and replace edits from scored task trajectories, and an edit is accepted only if it improves held-out validation performance, exporting a compact best_skill.md.
  - How it's used: A person runs SkillOpt on a task domain with an initial skill file, letting it roll out, reflect and edit until it produces an optimized skill file to deploy with the frozen agent.
  - Keywords: skill optimization, text-space training, frozen LLM agents, trainable skill document, validation gating, bounded text edits, self-evolving skills, Microsoft Research, prompt training alternative

**Category D — Browser, scraping & web data (6):**
- Firecrawl — Scraping platform/framework — knowledge infrastructure for agents: search, scrape and data providers behind one API; also ships an official MCP server — firecrawl/firecrawl — ACTIVE (~212.2k stars)
  - Researched description (Nov 28, 2026): Firecrawl is knowledge infrastructure for AI agents that provides web search, scraping, and access to 550+ data providers through one API. It also ships an official MCP server so agents can search, scrape, and interact with the web from any MCP client.
  - How it's used: A developer calls its API or connects its MCP server to give an agent live web search and clean scraped page content.
  - Keywords: web scraping, web search API, data extraction, html to markdown, crawler, AI agents, LLM data, MCP server, TypeScript, web data providers
- Apify — Scraping platform — ready-made scrapers (“actors”) for social media, search, maps and e-commerce; its open-source crawler core is apify/crawlee — ACTIVE
  - Researched description (Nov 28, 2026): Apify is a platform and marketplace of ready-made scrapers and automation tools called Actors, covering social media, search engines, maps, e-commerce, and other websites. Its open-source core, Crawlee, is a Node.js web scraping and browser automation library for building reliable crawlers with Puppeteer, Playwright, Cheerio, or raw HTTP.
  - How it's used: A person picks a ready-made Actor from the Apify Store and runs it in the cloud, or builds their own crawler with Crawlee.
  - Note: platform/core distinction: Apify is the hosted platform/marketplace; apify/crawlee is its open-source crawler core
  - Keywords: web scraping platform, actors, ready-made scrapers, social media scraping, maps scraping, e-commerce data, browser automation, Node.js, TypeScript, proxy rotation, data extraction
- Apify MCP — MCP server — enables AI agents to extract data from social media, search engines, maps and e-commerce via Apify actors — apify/apify-mcp-server — ACTIVE (~18.3k stars)
  - Researched description (Nov 28, 2026): The Apify MCP server is the official Model Context Protocol server that lets AI agents extract data from social media, search engines, maps, e-commerce sites, and other websites using thousands of ready-made Apify Actors. The agent searches the Apify Store, checks an Actor's input schema and pricing, runs it, and reads the structured results.
  - How it's used: A person connects the hosted server (OAuth) or runs it locally over stdio so their AI client can find and run scrapers as tools.
  - Keywords: MCP server, Model Context Protocol, AI agents, web scraping, data extraction, actors, social media data, search engines, e-commerce, browser automation
- Puppeteer — Automation library — JavaScript API for Chrome and Firefox — puppeteer/puppeteer — ACTIVE (~95.9k stars)
  - Researched description (Nov 28, 2026): Puppeteer is a JavaScript library that provides a high-level API to control Chrome or Firefox over the DevTools Protocol or WebDriver BiDi. It runs headless by default and is used for browser automation and testing.
  - How it's used: A developer writes Node.js code to launch a browser, navigate pages, click, type, and read page content or take screenshots.
  - Keywords: browser automation, headless Chrome, Firefox, DevTools Protocol, JavaScript, Node.js, web testing, scraping, Chromium, automation
- Scrapy — Scraping framework — fast, high-level web crawling and scraping framework for Python — scrapy/scrapy — ACTIVE (~65.7k stars)
  - Researched description (Nov 28, 2026): Scrapy is a fast, high-level web crawling and scraping framework for Python, maintained by Zyte and contributors. It is used to extract structured data from websites and is cross-platform, requiring Python 3.11 or later.
  - How it's used: A developer writes Python spiders that crawl sites and export the extracted data in structured form.
  - Keywords: web crawling, web scraping, Python framework, spiders, structured data extraction, crawler, data pipeline, cross-platform
- yt-dlp — Downloader tool — feature-rich command-line audio/video downloader — yt-dlp/yt-dlp — ACTIVE (~211.4k stars)
  - Researched description (Nov 28, 2026): yt-dlp is a feature-rich command-line audio and video downloader with support for thousands of sites. It is a fork of youtube-dl based on the now inactive youtube-dlc, written in Python.
  - How it's used: A person runs yt-dlp in a terminal with a video or audio URL and options for format, subtitles, and post-processing.
  - Keywords: video downloader, audio downloader, command line, CLI, YouTube download, Python, media extraction, subtitles, SponsorBlock, youtube-dl fork

**Category E — Video, image & creative (8):**
- ComfyUI — Image/video generation engine — the node-based diffusion GUI/API; Tyler's creative stack (his SeedVR2 and MiniMax H3 work runs in it) — Comfy-Org/ComfyUI — ACTIVE (~149k stars)
  - Researched description (Nov 28, 2026): ComfyUI is a modular diffusion model GUI, API, and backend with a graph and nodes interface for local inference. Its node graph lets users build and reuse workflows to generate images, videos, 3D models, and audio with models such as Stable Diffusion and Flux.
  - How it's used: A person drags nodes into a workflow in the visual graph, loads a model checkpoint, and runs it locally or through its API.
  - Keywords: diffusion models, node graph, image generation, video generation, Stable Diffusion, local inference, PyTorch, Python, workflows, generative AI
- Fooocus — Image generator app — Stable Diffusion front-end simplified to “focus on prompting and generating” — lllyasviel/Fooocus — ACTIVE (~54k stars)
  - Researched description (Nov 28, 2026): Fooocus is offline, open-source image generating software based on Gradio and built on the Stable Diffusion XL architecture. It removes manual parameter tweaking so users only need to focus on prompts and images, similar to online generators like Midjourney.
  - How it's used: A person launches the app, types a prompt, and generates images without tuning sampler settings by hand.
  - Note: project is in limited long-term support (bug fixes only) per its README
  - Keywords: image generation, Stable Diffusion XL, SDXL, text to image, prompting, Gradio, offline, inpainting, upscaling, Midjourney alternative
- Blender — 3D app — the 3D suite where Tyler rigs the TRELLIS.2 models for his desktop pets — blender/blender — ACTIVE
  - Researched description (Nov 28, 2026): Blender is the free and open-source 3D creation suite. It supports the entirety of the 3D pipeline: modeling, rigging, animation, simulation, rendering, compositing, motion tracking, and video editing.
  - How it's used: An artist models, animates, and renders 3D scenes and assets in the desktop application.
  - Keywords: 3D creation, modeling, animation, rigging, rendering, simulation, compositing, motion tracking, video editing, computer graphics
- FFmpeg — Media engine — the audio/video conversion toolkit underneath nearly every media workflow — FFmpeg/FFmpeg — ACTIVE (~68.3k stars)
  - Researched description (Nov 28, 2026): FFmpeg is a collection of libraries and tools to process multimedia content such as audio, video, subtitles, and related metadata. Its ffmpeg command-line tool manipulates, converts, and streams multimedia, while ffprobe inspects media files.
  - How it's used: A person runs ffmpeg commands in a terminal to convert, trim, resize, or stream audio and video files.
  - Keywords: multimedia processing, video conversion, audio conversion, transcoding, streaming, codecs, command line, mp4, HLS, RTMP, C library
- FaceFusion — Face manipulation platform — industry-standard face swap/enhancement — facefusion/facefusion — ACTIVE (~30.9k stars). Face media of real people needs consent
  - Researched description (Nov 28, 2026): FaceFusion is a face manipulation platform, described by the project as an industry-leading tool for face swapping and related face work, with face-swap, lip-sync, and deepfake among its repository topics. It can be run through a graphical interface, headless, or in batch mode.
  - How it's used: A person provides source and target images or video and runs a face swap or enhancement job, interactively or from the command line.
  - Keywords: face swap, face manipulation, deepfake, lip sync, face enhancement, video editing, AI faces, batch processing, Python
- Whisper — Speech recognition (OpenAI) — robust speech-to-text via large-scale weak supervision — openai/whisper — ACTIVE (~113.7k stars)
  - Researched description (Nov 28, 2026): Whisper is OpenAI's speech recognition system, described in the repo as robust speech recognition via large-scale weak supervision. It transcribes spoken audio into text and is implemented in Python.
  - How it's used: A person runs Whisper on an audio or video file, or calls it from Python, to get a text transcript.
  - Keywords: speech recognition, speech to text, transcription, audio, OpenAI, Python, machine learning, voice, ASR
- Godot — Game engine — free multi-platform 2D and 3D editor and runtime, including Windows — godotengine/godot — ACTIVE
- three.js — Library — JavaScript 3D library for WebGL scenes on a website — mrdoob/three.js — ACTIVE
- Tauri — Framework — builds a Windows desktop app (web UI, Rust core) that opens as a double-click executable — tauri-apps/tauri — ACTIVE
- ImageMagick — Image suite — edits, converts, and batch-processes photos and other images from the command line — ImageMagick/ImageMagick — ACTIVE
- Inkscape — Vector editor — draws logos, icons, and illustrations; source is on GitLab — https://inkscape.org — ACTIVE
- rembg — Background removal — removes the background from a photo — danielgatis/rembg — ACTIVE
- Real-ESRGAN — Upscaler — restores and upscales photos; last code push Aug 2024, not archived — xinntao/Real-ESRGAN — ACTIVE
- WXT — Extension framework — builds Chrome and other browser extensions — wxt-dev/wxt — ACTIVE
- listmonk — Newsletter — self-hosted mailing lists and campaigns — knadh/listmonk — ACTIVE
- MCP TypeScript SDK — Library — official SDK for building MCP servers and clients in TypeScript — modelcontextprotocol/typescript-sdk — ACTIVE
- MCP Python SDK — Library — official SDK for building MCP servers and clients in Python — modelcontextprotocol/python-sdk — ACTIVE
- Unreal MCP — MCP server — enables AI clients like Cursor and Claude to control Unreal Engine in natural language — chongdashu/unreal-mcp — ACTIVE (~2.1k stars)
  - Researched description (Nov 28, 2026): Unreal MCP enables AI assistant clients such as Cursor, Windsurf, and Claude Desktop to control Unreal Engine through natural language using the Model Context Protocol. It consists of a C++ Unreal Editor plugin with a TCP server and a Python MCP server, and supports actor management, Blueprint creation, and editor control.
  - How it's used: A developer installs the plugin in an Unreal Engine 5 project, configures their MCP client, and prompts the AI to create actors and Blueprints.
  - Note: project README marks it experimental; production use not recommended
  - Keywords: Unreal Engine, MCP server, Model Context Protocol, game development, Blueprints, natural language control, AI assistant, Python, editor automation, UE5
- Pascal Editor — 3D editor — open-source architectural 3D editor — pascalorg/editor (repo address confirmed through the ComfyUI-PascalEditor plugin's link; secondary-source verification)
  - Researched description (Nov 28, 2026): Pascal Editor is open-source, local-first 3D architecture software for AECO (architecture, engineering, construction, and operations), including scan-to-BIM workflows. It runs browser-first, models sites, buildings, walls, roofs, rooms, and furniture, and lets AI agents read, edit, validate, and save scenes through MCP and a CLI.
  - How it's used: An architect or designer builds and edits 3D building models in the browser or locally, optionally connecting an AI agent via MCP.
  - Note: repo verified directly: pascalorg/editor exists and is public
  - Keywords: 3D architecture, BIM, scan-to-BIM, AECO, building design, floor plan, CAD, browser editor, MCP, Three.js, WebGPU, interior design

**Category F — Finance & trading (3):**
- Kronos — Finance model/framework — open-source foundation model for the language of financial markets — shiyu-coder/Kronos — ACTIVE (~48.3k stars)
  - Researched description (Nov 28, 2026): Kronos is an open-source family of decoder-only foundation models pre-trained specifically for the language of financial markets: K-line (candlestick) sequences from over 45 global exchanges. A specialized tokenizer quantizes OHLCV data into discrete tokens, and the model produces price forecasts and can be fine-tuned on a user's own data.
  - How it's used: A quant loads a pre-trained Kronos model and tokenizer from Hugging Face and calls its predictor on historical candlestick data to generate forecasts.
  - Keywords: foundation model, financial markets, candlesticks, K-lines, OHLCV, price forecasting, time series, Transformer, fine-tuning, quantitative trading, Hugging Face
- ath-quant-desk — Trading tool — the personal quant desk featured in the reel — GiacomoGhi/ath-quant-desk — ACTIVE (small, 69 stars)
  - Researched description (Nov 28, 2026): ath-quant-desk (ATH Quant Desk) is the definition of an AI-run systematic trading desk built on AlgoTradingHub: roles, playbooks, a folder protocol, and rules, written in plain Markdown. Teams of AI agents take a trading idea from a research paper through building, backtesting, validation with a sealed hold-out, and into demo portfolios, with all computation done by the platform's MCP server.
  - How it's used: An owner connects a coding agent such as Claude Code to the AlgoTradingHub MCP server, sets their rules in a settings file, and runs agent roles against idea cards in the pipeline folder.
  - Keywords: quant trading desk, systematic trading, AI agents, backtesting, strategy validation, hold-out testing, MCP, Markdown playbooks, demo trading, small repo
- TradingView MCP — MCP server — connects Claude Code to TradingView Desktop for chart analysis — tradesdontlie/tradingview-mcp is 404 as of Dec 10 2026; not the same project as fiale-plus/tradingview-mcp-server or ertugrul59/tradingview-chart-mcp
  - Researched description (Nov 28, 2026): TradingView MCP is an MCP server for AI-assisted TradingView chart analysis: it connects Claude Code to a running TradingView Desktop app for personal workflow automation. It lets the AI read and work with the user's charts from their own desktop setup.
  - How it's used: A person runs TradingView Desktop, connects Claude Code to the MCP server, and asks the AI to analyze or act on their charts.
  - Note: best match among several community TradingView MCP servers
  - Keywords: TradingView, MCP server, Claude Code, chart analysis, technical analysis, trading workflow, desktop automation, JavaScript, Model Context Protocol

**Category G — Security — defensive & inspection (5):**
- Wireshark — App/tool — network protocol analyzer: inspect your own traffic packet by packet — wireshark/wireshark — ACTIVE (~10.4k stars)
  - Researched description (Nov 28, 2026): Wireshark is a network protocol analyzer, mirrored on GitHub from its GitLab repository, with tshark as its command-line counterpart. It captures and inspects network traffic packet by packet across many protocols.
  - How it's used: A person captures traffic on their own network interface and filters and inspects individual packets to diagnose or understand network behavior.
  - Keywords: network protocol analyzer, packet capture, packet inspection, network troubleshooting, tshark, traffic analysis, protocols, C, networking
- Burp Suite — App/tool (PortSwigger, proprietary; no public repo) — the standard intercepting proxy for testing your own web applications
  - Researched description (Nov 28, 2026): Burp Suite is PortSwigger's proprietary platform for security testing of web applications. Its core is an intercepting proxy that sits between a browser and a target application to intercept, inspect, and modify raw traffic, with additional tools such as a vulnerability scanner, Intruder for automated customized attacks, and Repeater for reissuing requests.
  - How it's used: A penetration tester routes their browser through Burp's proxy, then inspects, edits, replays, and scans the captured HTTP requests and responses.
  - Note: proprietary, no public repo
  - Keywords: web security testing, penetration testing, intercepting proxy, HTTP inspection, vulnerability scanner, web applications, PortSwigger, security proxy, fuzzing
- BlueTeam-Tools — Reference collection — tools and techniques for blue team / incident response — A-poc/BlueTeam-Tools — ACTIVE (~5k stars)
  - Researched description (Nov 28, 2026): BlueTeam-Tools is a reference collection of tools and techniques for blue team work and incident response. Its topics cover defense, malware analysis, vulnerability management, and incident handling, organized as a curated resource and cheatsheet-style wiki.
  - How it's used: A defender or incident responder browses the collection to find an appropriate tool or technique for a defensive or response task.
  - Keywords: blue team, incident response, cyber defense, malware analysis, vulnerability management, security tools collection, cheatsheet, reference, defender
- Bitwarden — App/service — open-source password and credential vault — bitwarden/server — ACTIVE (~20.8k stars)
  - Researched description (Nov 28, 2026): Bitwarden is an open-source password and credential vault; this repository is its infrastructure and backend, covering the API, database, and Docker deployment. It is written in C# on ASP.NET Core.
  - How it's used: A person or team runs the Bitwarden server (often self-hosted with Docker) and uses the client apps to store and sync passwords and credentials.
  - Note: this is the server/backend repo; Bitwarden also has separate client repos
  - Keywords: password manager, credential vault, self-hosted, server backend, API, Docker, C#, ASP.NET Core, secrets storage, authentication
- Nearby Glasses — App — detects nearby smart glasses over Bluetooth LE and alerts you — giubeppe/NearbyGlasses (iOS port of yjeanrenaud/yj_nearbyglasses) — ACTIVE (small)
  - Researched description (Nov 28, 2026): Nearby Glasses is an iOS app, ported from the Android yj_nearbyglasses project, that scans for Bluetooth LE advertising frames from smart glasses manufacturers and warns the user when such devices are nearby. It compares Bluetooth company IDs against a list including Meta, Luxottica, and Snap, applies a signal-strength threshold, and sends a local notification on a match.
  - How it's used: A person opens the app on a physical iPhone, taps Start Scanning, and gets alerted when smart glasses are detected nearby.
  - Keywords: smart glasses detection, Bluetooth LE, BLE scanning, privacy alert, nearby devices, iOS app, Swift, SwiftUI, CoreBluetooth, Meta glasses, notifications

**Category H — Business, marketing, automation & productivity (6):**
- Trigger.dev — Platform — build and deploy durable AI agents and background workflows — triggerdotdev/trigger.dev — ACTIVE (~16.8k stars)
  - Researched description (Nov 28, 2026): Trigger.dev is a platform for building and deploying durable AI agents and background workflows. It provides long-running tasks, retries, scheduling and observability from TypeScript code.
  - How it's used: A developer defines background jobs and agent workflows in code and deploys them to Trigger.dev to run reliably in production.
  - Keywords: background jobs, durable workflows, ai agents, task queues, retries, scheduling, typescript, job orchestration, long-running tasks, observability
- AppFlowy — App — open-source AI collaborative workspace, the Notion alternative — AppFlowy-IO/AppFlowy — ACTIVE (~79.7k stars)
  - Researched description (Nov 28, 2026): AppFlowy is an open-source AI collaborative workspace positioned as a Notion alternative. It provides documents, databases, kanban boards and wikis, with desktop and mobile apps and self-hosting options.
  - How it's used: A person or team uses AppFlowy to write docs, organize projects and manage databases instead of a proprietary workspace tool.
  - Keywords: collaborative workspace, notion alternative, notes, documents, kanban, wiki, project management, open source, self-hosted, flutter rust
- Plausible — Analytics app — open-source, privacy-first, cookie-free web analytics — plausible/analytics — ACTIVE (~30k stars)
  - Researched description (Nov 28, 2026): Plausible Analytics is open-source, privacy-first web analytics that is cookie-free and does not collect personal data. It provides a lightweight dashboard of visitor, page and traffic-source statistics, as a hosted service or self-hosted.
  - How it's used: A site owner adds its small script to their website and checks traffic stats in the Plausible dashboard.
  - Keywords: web analytics, privacy-first, cookie-free, gdpr, website traffic, statistics dashboard, google analytics alternative, open source, self-hosted, elixir
- Cal.com — Scheduling app — open-source scheduling; the repo is calcom/cal.diy, renamed from calcom/cal.com — ACTIVE
  - Researched description (Nov 28, 2026): Cal.com is an open-source scheduling platform for booking meetings and appointments. It provides booking pages, calendar connections, availability rules, workflows and integrations, hosted or self-hosted.
  - How it's used: A person sets their availability, connects their calendars, and shares a booking link so others can schedule time with them.
  - Keywords: scheduling, booking page, calendar, appointments, meeting booking, calendly alternative, availability, open source, self-hosted, typescript
- Zapier — Automation platform (proprietary SaaS; no public repo) — the mainstream app-automation service, n8n's commercial counterpart
  - Researched description (Nov 28, 2026): Zapier is a proprietary SaaS automation platform that connects thousands of apps so workflows, called Zaps, run automatically from a trigger to one or more actions. Its official site now also positions it for AI workflows, agents and MCP connections across its app catalog.
  - How it's used: A person creates a Zap in Zapier's web builder by choosing a trigger app and event and the actions other apps should take, with no code required.
  - Note: Proprietary SaaS; no public repo
  - Keywords: workflow automation, app integration, zaps, no-code, triggers actions, saas, ai workflows, mcp, connect apps, business automation
- Google Workspace CLI — CLI tool — Gmail, Calendar and Drive from the terminal with multi-profile support — ianpatrickhines/google-workspace-cli — ACTIVE (small community repo)
  - Researched description (Nov 28, 2026): A community Google Workspace CLI with multi-profile support for Gmail, Calendar and Drive, designed for both human use and LLM agent integration. It can list, search and read mail, manage calendar events, and list, search, download and export Drive files, with JSON output for scripting and agents.
  - How it's used: A person adds named profiles with OAuth credentials and runs gwcli commands from the terminal, or lets an agent like Claude Code use its JSON output.
  - Note: Small community repo; distinct from the later googleworkspace/cli project
  - Keywords: google workspace, gmail cli, google calendar, google drive, command line, multi-profile, oauth, llm agent integration, json output, terminal, typescript

**Category I — Instagram & social growth tools (1):**
- Postiz — Scheduling app — open-source, agentic social media scheduling tool — gitroomhq/postiz-app — ACTIVE (~42.6k stars)
  - Researched description (Nov 28, 2026): An open-source social media management platform for scheduling, automating, and analyzing content across many platforms. It is offered as a managed cloud service or a self-hosted edition under AGPL-3.0, built with Next.js and NestJS.
  - How it's used: A person connects social accounts and schedules and cross-posts content from one calendar, either on Postiz Cloud or self-hosted with Docker.
  - Keywords: social media scheduling, content calendar, cross-posting, open source, self-hosted, nextjs, nestjs, agentic posting, analytics, buffer alternative

**Category J — Learning, research & knowledge (3):**
- Figma — Design platform (proprietary; no public repo) — the design tool the website/UI reels build in
  - Researched description (Nov 28, 2026): Figma is a proprietary, browser-based collaborative design platform where teams design interfaces, build prototypes, and hand work off to developers in shared files. Its suite also includes Dev Mode, FigJam whiteboarding, Slides, and Sites.
  - How it's used: Designers and teams create and edit UI and website designs together in real time in the browser or desktop app, then share them for development handoff.
  - Note: proprietary design platform, no public repo
  - Keywords: ui design, ux design, collaborative design, prototyping, design system, dev mode handoff, website design, vector editor, figjam
- Penpot — Design platform — open-source design platform for product teams, the Figma alternative — penpot/penpot — ACTIVE (~62.9k stars)
  - Researched description (Nov 28, 2026): Penpot is an open-source design platform for product teams, for design and code collaboration, prototyping, and design systems. It works with open standards such as SVG, CSS, HTML, and JSON, supports real-time collaboration and design tokens, and can be used as SaaS or self-hosted.
  - How it's used: A team designs interfaces and prototypes in the browser or on a self-hosted Penpot server, as an open-source alternative to Figma.
  - Keywords: open source design, figma alternative, ui design prototyping, design systems, design tokens, self-hosted, clojure, real-time collaboration, svg css
- LLM-Wiki — Knowledge app — turns your documents into an organized, interlinked knowledge base — nashsu/llm_wiki (best match; nvk/llm-wiki is a same-name agent variant) — ACTIVE (~22k stars)
  - Researched description (Nov 28, 2026): LLM Wiki is a cross-platform desktop application that turns documents into an organized, interlinked knowledge base automatically. Instead of traditional RAG, the LLM incrementally builds and maintains a persistent wiki from sources, based on Karpathy's LLM Wiki pattern, with multi-format parsing and a knowledge graph.
  - How it's used: A person imports PDFs, office documents, ebooks, or web clips into the desktop app and lets it generate and maintain linked wiki pages they can browse and query.
  - Note: nashsu/llm_wiki is the best match; nvk/llm-wiki is a same-name agent variant
  - Keywords: knowledge base, personal wiki, llm documents, karpathy pattern, rag alternative, document ingest, knowledge graph, obsidian compatible, desktop app tauri

**Category K — System, OS & virtual devices (3):**
- GitHub CLI — CLI tool — GitHub's official command line tool (gh) — cli/cli — ACTIVE (~47.3k stars)
  - Researched description (Nov 28, 2026): GitHub CLI (gh) is GitHub's official command-line tool for working with GitHub from the terminal. It covers repositories, pull requests, issues, releases, gists and GitHub Actions without leaving the shell.
  - How it's used: You install gh, run gh auth login once, then use commands like gh repo create, gh pr create and gh issue list, including scriptable JSON output.
  - Keywords: command line, terminal, GitHub, pull requests, issues, repositories, GitHub Actions, releases, automation scripting, developer workflow, Go, gh
- TrollStore — iOS tool — jailed iOS app that permanently installs IPAs with arbitrary entitlements; part of the vphone/jailbreak workflow reels — opa334/TrollStore — ACTIVE (~22.8k stars)
  - Researched description (Nov 28, 2026): TrollStore is a permasigned jailed iOS app that can permanently install any IPA opened in it, exploiting an AMFI/CoreTrust bug in how iOS verifies code signatures. Installed binaries can keep arbitrary entitlements and root helpers, with no expiry or re-signing, on supported versions iOS 14.0 beta 2 to 16.6.1 and 17.0.
  - How it's used: You install TrollStore via a guide for your iOS version, then open IPA files in it to install them permanently, and uninstall them again from inside TrollStore.
  - Note: Versions 16.7.x (except 16.7 RC) and 17.0.1+ are stated in the README as never supported unless a new CoreTrust bug is found.
  - Keywords: iOS sideloading, IPA installer, permasigning, entitlements, CoreTrust bug, no jailbreak, sideload apps, Objective-C, iPhone, unsigned apps, root helpers
- Sileo — iOS app — modern package manager for jailbroken iOS — Sileo/Sileo — ACTIVE (~1.5k stars)
  - Researched description (Nov 28, 2026): Sileo is a modern APT package manager for jailbroken iOS devices, built to find and install packages, tweaks and themes from jailbreak repositories. It is designed from the ground up for modern iOS and jailbreaks, using the latest APT, and supports native paid-repository purchases via Face ID and Touch ID.
  - How it's used: On a jailbroken iPhone or iPad you open Sileo, add repository sources, and browse, install, update and remove jailbreak packages from them.
  - Keywords: package manager, APT, jailbreak, iOS tweaks, Cydia alternative, repositories, jailbroken iPhone, tweak store, deb packages, Swift, rootless jailbreak

**Category L — Offensive security / red team (16):**
- Kali Linux — Distro (distributed via kali.org; no canonical GitHub repo) — the penetration-testing Linux distribution most of this shelf ships bundled in
  - Researched description (Nov 28, 2026): Kali Linux is a Debian-based, rolling-release Linux distribution built for penetration testing and security auditing, maintained by Offensive Security (OffSec). It bundles hundreds of security tools organized by workflow, including information gathering, vulnerability analysis, web testing, password attacks, wireless attacks, exploitation, forensics, and reverse engineering.
  - How it's used: A tester installs it bare-metal, in a virtual machine, via WSL, or from a live USB image and runs the bundled tools from that environment.
  - Keywords: penetration testing distribution, Debian Linux, security auditing, offensive security, bundled hacking tools, digital forensics, NetHunter, rolling release
- Metasploit — Framework — the standard exploitation framework — rapid7/metasploit-framework — ACTIVE (~39.7k stars)
  - Researched description (Nov 28, 2026): The Metasploit Framework is a Ruby-based, modular penetration testing platform from Rapid7 for writing, testing, and executing exploit code. It provides exploit, auxiliary, post-exploitation, and payload modules plus the msfconsole interface.
  - How it's used: A tester opens msfconsole, selects and configures an exploit and payload module for a target, and runs it to test whether the system is exploitable.
  - Keywords: exploitation framework, exploit development, payload, msfconsole, penetration testing, Ruby, post-exploitation, vulnerability validation
- Nmap — CLI tool — the Network Mapper: port scanning and service discovery — nmap/nmap — ACTIVE (~14.1k stars)
  - Researched description (Nov 28, 2026): Nmap (Network Mapper) is a network discovery and security auditing tool written in C; the GitHub repo is a mirror of the official source. It performs host discovery, port scanning, and service and operating-system detection.
  - How it's used: A user runs it from the command line against an IP address or range to list live hosts, open ports, and the services running on them.
  - Keywords: port scanning, network discovery, service detection, host enumeration, network mapper, reconnaissance, C, Lua scripting engine
- Exegol — Environment — fully-featured, community-driven Docker hacking environment for clean disposable setups — ThePorgs/Exegol — ACTIVE (~3.1k stars)
  - Researched description (Nov 28, 2026): Exegol is a fully featured, community-driven hacking environment written in Python that packages security tools in Docker containers. It is built to give testers clean, disposable, reproducible setups.
  - How it's used: A user pulls and starts an Exegol container and works inside it with the preinstalled toolset, then discards the container when done.
  - Keywords: Docker hacking environment, disposable pentest setup, containerized tools, CTF, penetration testing, Python, reproducible workspace
- RustScan — CLI tool — the modern port scanner — bee-san/RustScan — ACTIVE (~20.8k stars)
  - Researched description (Nov 28, 2026): RustScan is a fast modern port scanner written in Rust. It is designed to scan ports quickly and can hand results off to Nmap for service detection.
  - How it's used: A user runs it against a target from the command line to enumerate open ports much faster than a traditional full scan.
  - Keywords: port scanner, fast scanning, network reconnaissance, Rust, Nmap integration, open ports, pentesting
- Subfinder — CLI tool — fast passive subdomain enumeration — projectdiscovery/subfinder — ACTIVE (~14.9k stars)
  - Researched description (Nov 28, 2026): Subfinder is a fast passive subdomain enumeration tool written in Go by ProjectDiscovery. It queries passive sources to discover subdomains of a target domain for reconnaissance and bug bounty work.
  - How it's used: A user runs it with a domain name and receives a list of discovered subdomains, often piped into other probing tools.
  - Keywords: subdomain enumeration, passive reconnaissance, OSINT, attack surface discovery, bug bounty, Go, ProjectDiscovery
- httpx — CLI tool — fast, multi-purpose HTTP probing toolkit — projectdiscovery/httpx — ACTIVE (~10.7k stars)
  - Researched description (Nov 28, 2026): httpx is a fast, multi-purpose HTTP toolkit written in Go by ProjectDiscovery, built on the retryablehttp library. It probes lists of hosts for status codes, titles, technologies, TLS details, and other HTTP metadata.
  - How it's used: A user pipes a list of domains or URLs into it and gets back which hosts are live and what each returns.
  - Keywords: HTTP probing, live host detection, status codes, TLS certificate info, reconnaissance pipeline, Go, ProjectDiscovery, web fingerprinting
- WhatWeb — CLI scanner — next-generation web technology fingerprinting — urbanadventurer/WhatWeb — ACTIVE (~7k stars)
  - Researched description (Nov 28, 2026): WhatWeb is a web scanner written in Ruby that identifies the technologies running on websites. It fingerprints content management systems, frameworks, server software, and other components from responses.
  - How it's used: A user points it at a website URL and reads its report of detected technologies and versions.
  - Keywords: web technology fingerprinting, website scanner, CMS detection, reconnaissance, Ruby, Kali Linux tool, server identification
- Arjun — CLI tool — HTTP parameter discovery suite — s0md3v/Arjun — ACTIVE (~6.5k stars)
  - Researched description (Nov 28, 2026): Arjun is an HTTP parameter discovery suite written in Python. It finds hidden or unlinked query and body parameters on web endpoints, which can then be tested for vulnerabilities.
  - How it's used: A user runs it against a URL and it reports valid parameter names it discovers through its wordlist and response analysis.
  - Keywords: parameter discovery, hidden parameters, HTTP fuzzing, API testing, web reconnaissance, Python, endpoint testing
- Interactsh — Tool/server — out-of-band interaction gathering server and client for blind vulnerability testing — projectdiscovery/interactsh — ACTIVE (~4.7k stars)
  - Researched description (Nov 28, 2026): Interactsh is an out-of-band (OOB) interaction gathering server and client library written in Go by ProjectDiscovery. It records DNS, HTTP, SMTP, and LDAP interactions triggered by payloads, which is used to detect blind vulnerabilities.
  - How it's used: A tester embeds a unique Interactsh URL in a test payload and watches the client for callbacks that confirm the payload executed.
  - Keywords: out-of-band testing, OAST, blind vulnerability detection, DNS callback, SSRF confirmation, Go, ProjectDiscovery, interaction server
- Certipy — CLI tool — Active Directory Certificate Services enumeration and abuse — ly4k/Certipy — ACTIVE (~3.7k stars)
  - Researched description (Nov 28, 2026): Certipy is a Python tool for enumerating and abusing Active Directory Certificate Services (AD CS). It finds certificate templates and PKI configurations and can request certificates to test privilege escalation paths.
  - How it's used: A tester runs it against a domain with credentials to enumerate AD CS and test certificate-based attack paths in an authorized assessment or lab.
  - Keywords: Active Directory Certificate Services, AD CS abuse, PKI enumeration, certificate template, privilege escalation, Python, domain testing
- Sliver — Framework — open-source adversary emulation / command-and-control framework — BishopFox/sliver — ACTIVE (~12.5k stars)
  - Researched description (Nov 28, 2026): Sliver is an open-source adversary emulation and command-and-control (C2) framework written in Go by BishopFox. It generates implants that communicate over channels including HTTP, DNS, and mutual TLS for red team engagements.
  - How it's used: A red team operator runs the Sliver server and console, generates an implant for an authorized target, and manages sessions from the console.
  - Keywords: command and control, C2 framework, adversary emulation, red team, implant, Go, post-exploitation, BishopFox
- GOAD — Lab project — Game of Active Directory: a free vulnerable AD lab to practice on legally — Orange-Cyberdefense/GOAD — ACTIVE (~8.7k stars)
  - Researched description (Nov 28, 2026): GOAD (Game of Active Directory) is a penetration-testing lab project from Orange Cyberdefense that builds a deliberately vulnerable Active Directory environment. It provisions multiple Windows VMs across forests and domains, using Vagrant, Ansible, and Terraform, so testers can practice common AD attack techniques legally.
  - How it's used: A user runs its install script with a chosen lab size and provider, waits for the VMs to provision, then attacks the lab from a separate tester machine.
  - Keywords: vulnerable Active Directory lab, pentest practice range, Windows VMs, Vagrant, Ansible, Terraform, domain attack training
- PentAGI — Agent system — fully autonomous AI agents capable of complex penetration-testing tasks — vxcontrol/pentagi — ACTIVE (~35.2k stars)
  - Researched description (Nov 28, 2026): PentAGI is a fully autonomous AI agent system, written in Go, capable of performing complex penetration testing tasks. Its topics include multi-agent systems, security automation, and self-hosted offensive security tooling.
  - How it's used: A user deploys it self-hosted, gives it a target and task, and its agents plan and execute the testing workflow autonomously.
  - Keywords: autonomous AI agents, AI penetration testing, multi-agent system, security automation, Go, offensive security, self-hosted
- Airgorah — App/tool — WiFi security auditing software — martin-olivier/airgorah — ACTIVE (~7.2k stars)
  - Researched description (Nov 28, 2026): Airgorah is WiFi security auditing software written in Rust with a graphical interface for Linux, including Kali Linux. It is used to assess the security of wireless networks the user is authorized to test.
  - How it's used: A user opens its GUI, selects a wireless interface and network, and runs its auditing functions against that network.
  - Keywords: WiFi security auditing, wireless assessment, Rust, GUI, Kali Linux, Linux app, network security audit
- RedTeam-Tools — Reference collection — tools and techniques for red team / penetration testing — A-poc/RedTeam-Tools — ACTIVE (~10.5k stars)
  - Researched description (Nov 28, 2026): RedTeam-Tools is a reference collection of tools and techniques for red team and penetration testing work. Its topics cover enumeration, payloads, MITRE ATT&CK, cheat sheets, and Windows and Linux security resources.
  - How it's used: A reader browses the collection to find a tool or technique for a stage of an engagement rather than installing it as a single program.
  - Keywords: red team reference, penetration testing tools list, cheat sheet, enumeration, MITRE ATT&CK, payloads, security resources collection

**Category M — OSINT & intel (7):**
- SpiderFoot — App/tool — automates OSINT for threat intelligence and mapping your attack surface — smicallef/spiderfoot — ACTIVE (~25.1k stars)
  - Researched description (Nov 28, 2026): SpiderFoot automates OSINT for threat intelligence and mapping your attack surface. It gathers footprinting and reconnaissance data about targets from many public sources.
  - How it's used: A person runs scans against a domain, IP or other target and reviews the collected reconnaissance and threat-intelligence results.
  - Keywords: osint automation, threat intelligence, attack surface mapping, footprinting, reconnaissance, information gathering, cybersecurity, pentesting, python, cti
- Sherlock — CLI tool — hunts down social-media accounts by username across social networks — sherlock-project/sherlock — ACTIVE (~118.9k stars)
  - Researched description (Nov 28, 2026): Sherlock hunts down social media accounts by username across social networks. It checks a given username against many sites and reports where accounts exist.
  - How it's used: A person runs it from the command line with a username and gets a list of sites where that username appears.
  - Keywords: username search, social media accounts, osint, reconnaissance, information gathering, forensics, python, cli, profile finder, cybersecurity
- Photon — CLI tool — incredibly fast crawler designed for OSINT — s0md3v/Photon — ACTIVE (~13.4k stars)
  - Researched description (Nov 28, 2026): Photon is a fast Python crawler designed for OSINT. While crawling a target site it extracts URLs, URLs with parameters, emails and social accounts, files, secret keys, JavaScript endpoints, subdomains and DNS data, saving results in an organized form or as JSON.
  - How it's used: A person points Photon at a target URL from the command line and reviews the extracted URLs, intel, keys and subdomains it saves.
  - Keywords: web crawler, osint, information gathering, url extraction, secret keys, subdomains, dns, python, spider, reconnaissance
- Shodan — Search service (hosted; official Python client achillean/shodan-python) — the search engine for internet-connected devices
  - Researched description (Nov 28, 2026): Shodan is a hosted search engine for Internet-connected devices, indexing servers, cameras, routers and other publicly accessible devices and services. The achillean/shodan-python repo is its official Python library and CLI, giving developers API access to search Shodan, look up IPs and use alerts and other features.
  - How it's used: A person searches shodan.io or uses the Python library or CLI with an API key to find and look up exposed devices and services.
  - Note: Hosted service; repo is the official Python client library and CLI, not the service itself
  - Keywords: device search engine, internet-connected devices, iot search, open ports, banner search, attack surface, osint, python api client, cli, network alerts, exploit search
- OSINT4ALL — Reference collection — large curated OSINT link board, GitHub Pages mirror of the Start.me original — osint4all/osint4all.github.io — ACTIVE
  - Researched description (Nov 28, 2026): OSINT4ALL is a large curated board of OSINT links organized by category, covering areas such as people and username search, email, social platforms, search engines, threat intel, privacy and toolsets. This repo is the GitHub Pages version of the original Start.me board.
  - How it's used: A person browses the categorized link board to find an OSINT tool or resource for the kind of lookup they need.
  - Keywords: osint links, curated directory, link board, start.me mirror, github pages, username search, people search, threat intel, resource collection, investigation tools
- SatDump — App/tool — generic satellite data processing: weather-satellite imagery and signal decoding — SatDump/SatDump — ACTIVE (~2.6k stars)
  - Researched description (Nov 28, 2026): SatDump is a generic satellite data processing software, written mainly in C++, that receives, demodulates and decodes transmissions from a wide range of spacecraft. It supports weather satellites such as NOAA, METEOR and MetOp and produces imagery and other decoded data products, via GUI or CLI.
  - How it's used: A person connects an SDR or loads a recorded baseband file, picks a satellite pipeline, and decodes live or recorded satellite imagery and data.
  - Keywords: satellite data processing, weather satellite imagery, sdr, signal decoding, demodulation, baseband, noaa, meteor, metop, c++, ground station
- RuView — Sensing platform — turns commodity WiFi signals into real-time spatial intelligence and presence detection — ruvnet/RuView — ACTIVE (~105.4k stars)
  - Researched description (Nov 28, 2026): RuView turns commodity WiFi signals into real-time spatial intelligence, vital sign monitoring and presence detection without video. It captures Channel State Information from low-cost ESP32 sensors to detect presence, movement, breathing and heart rate through walls.
  - How it's used: A person flashes ESP32 sensor nodes, places them in rooms, and monitors presence, motion and vital-sign readings locally or through smart-home integrations.
  - Keywords: wifi sensing, channel state information, csi, presence detection, spatial intelligence, vital signs, breathing heart rate, esp32, through walls, camera-free sensing, smart home

### Named in the videos but NOT added
- AI models, not tools: the GPT / Claude / Gemini / Qwen / GLM / DeepSeek version mentions, Veo, Sora, Kling, Flux, Seedance, Ideogram, DALL·E, Nano Banana, and abliterated model variants (the Heretic entry covers that project).
- Commercial platforms/services mentioned as subjects or comparisons rather than GitHub tools: ChatGPT, Perplexity, HeyGen, Runway, Midjourney, ElevenLabs, DaVinci Resolve, TradingView the platform (its MCP server was added), Stripe, Ahrefs / Semrush (OpenSEO is the listed alternative), Screaming Frog.
- Generic infrastructure/languages mentioned in passing: Python, React, Docker, Kubernetes, PyTorch, Node.js, Postgres, VS Code.
- OSINT websites with no GitHub tool behind them (from the OSINT reels): Have I Been Pwned, DeHashed, Intelligence X, DDoSecrets, Grabify, hackcheck.io, lookups.io, Fake Name Generator.
- Named but UNVERIFIED — could not be pinned to a real repo, so not added: Puff (the Rust Burp alternative from the pentest reel), Tein, Oathbreaker AI, MausBot, World Monitor, instagram-py (two claimant repos), InstaTouch, Meta Ads MCP, Premiere Pro MCP, Higgsfield MCP (fragmented community servers, no canonical one), Superset (ambiguous identity).
- 15 saves named no identifiable tool at all (unidentifiable — post ID/date):
- 2026-09-28 — Ai collection — https://www.instagram.com/reel/Dd1FRdWT9nu/ (post 17930152980147919)
- 2026-09-27 — Ai collection — https://www.instagram.com/reel/Dd0MHQlpvcX/ (post 18080100632345568)
- 2026-07-24 — Ai collection — https://www.instagram.com/reel/DbLZq8zMSbN/ (post 18078678188656464)
- 2026-08-20 — Ai collection — https://www.instagram.com/reel/DcSq5V1Nd_T/ (post 18100345802255538)
- 2026-05-29 — Ai collection — https://www.instagram.com/reel/DY6_KKXxhyq/ (post 18408661093197688)
- 2026-05-01 — Ai collection — https://www.instagram.com/p/DXzJvCtABYG/ (post 18114370291702361)
- 2026-05-13 — Ai collection — https://www.instagram.com/p/DYTodBpDIQH/ (post 18095458763518362)
- 2026-02-28 — Ai collection — https://www.instagram.com/reel/DVUu2FsEQF1/ (post 18093101018082909)
- 2026-03-22 — Ai collection — https://www.instagram.com/reel/DWMvpb3jTXw/ (post 18059846777418458)
- 2025-12-04 — Ai collection — https://www.instagram.com/p/DR3SL-bjEYA/ (post 18077936000230478)
- 2026-08-25 — LEARN_AI collection — https://www.instagram.com/reel/DcepYdqy39e/ (post 18045811220654850)
- 2026-11-22 — LEARN_AI collection — https://www.instagram.com/reel/DgEEp6AmXcv/ (post 18064955174799542)
- 2026-08-29 — LEARN_AI collection — https://www.instagram.com/reel/DcoyY8JD39E/ (post 18109499792166277)
- 2026-08-28 — LEARN_AI collection — https://www.instagram.com/p/DclSiz0ia0a/ (post 18117060716472548)
- 2026-08-06 — LEARN_AI collection — https://www.instagram.com/reel/DbulcEAAnMW/ (post 18043718948807265)

## Nov 28, 2026 — description + keyword research pass

Ordered by Tyler Nov 28, 2026: deeper research on the items without real descriptions, with the keywords for each one noted so they can power a mini semantic vector search. Method: every one of the 253 entries was researched against its GitHub repo (connector data — description, topics, README; web fallback where the connector rate-limited at HTTP 429) or, for proprietary/hosted products, its official product site. Each entry above now carries added lines: a researched description, a "How it's used" line, and a Keywords line (6–12 meaning-dense terms chosen for semantic retrieval — function, domain, synonyms, tech). The same data is saved machine-readably in `tool-keywords.json` (this goal's files folder) as the embedding source for the future search, and the dashboard rows were updated with the real descriptions and per-tool keyword tags in the same pass.

- **Coverage: 253 of 253 entries researched** — 174 sourced from GitHub, 78 from the web (official product pages, or repo pages read during connector rate limits), 1 doc-only (instagram-scraper — its repo is deleted, so there was nothing left to research against).
- **Identities resolved** (previously flagged ambiguous in this document): Flightdeck → flightdeckhq/flightdeck (its pitch matches the inventory meaning verbatim; scasella/claude-flightdeck is a narrower Claude-Code-only terminal mod); Humanizer → blader/humanizer; OpenSEO → every-app/open-seo; TurboFieldfare → drumih/turbo-fieldfare (he-be/turbo-fieldfare is a later copy whose README points back to drumih); Keepa MCP → no canonical GitHub repo exists — Keepa's official MCP server is hosted-only at keepa.com/mcp and the GitHub repos are unofficial wrappers; Zero Breach Toolkit → interplains/Zero-Breach-Toolkit, confirmed canonical, and its entry is now described from that repo.
- **Named in the reels, now resolved but NOT added to the 253** (recorded in tool-keywords.json under `resolved_not_in_inventory` for a future add decision): MausBot → milind-soni/OpenMausBot; World Monitor → koala73/worldmonitor; InstaTouch → drawrowfly/instagram-scraper; Superset → superset-sh/superset (parallel CLI coding agents in git worktrees — not Apache Superset).
- **Still unverified — left labeled, not guessed:** Puff (no repo or product exists under that name; the real Rust Burp alternative surfacing in sources is Caido), Tein (a real hosted product at tein.ai, but no canonical GitHub repo), Oathbreaker AI (a real hosted product; its GitHub org holds only small example repos), instagram-py (two conflicting claimants — deathsec/instagram-py vs antony-jr/instagram-py — neither clearly canonical), Meta Ads MCP, Premiere Pro MCP and Higgsfield MCP (fragmented community servers; no canonical one).
- **Flags raised during research:** Cactus Compute moved from cactus-compute/needle to cactus-compute/cactus (the shelf uses cactus); cmpunlocker's exact amoghmunikote repo did not surface in search, so its entry was sourced from the fork lineage sharing its README; OpenMontage's listed repo (OpenMontageInc/OpenMontage) may be a mirror of calesthio/OpenMontage; Pascal Editor's repo (pascalorg/editor) is now directly confirmed to exist; Shannon's repo positioning has shifted from "built for Claude Code" to an AI pentester for web apps/APIs. TradingView MCP's repo tradesdontlie/tradingview-mcp is 404.
- **Small factual corrections folded into the researched descriptions:** lemo-opuscar now ships 99 film styles (was 59 in the reel); Scientific Agent Skills is at 177 skills (was 160+); tdd-guard enforces test-first development rather than literally blocking commits; OmniRoute's repo now cites 375 providers / 1,400+ models.
- Counts unchanged: 253 tools — 45 DIRECT / 15 CAPABILITY / 193 NONE UNTIL USED.

## Nov 28, 2026 — Category N added: UGC LoRAs for ComfyUI

Ordered by Tyler Nov 28, 2026 ("add it to my PDF page under something to do with LoRAs or UGC Comfy") after an evening of UGC research: a 10sorlabs reel claiming "I trained a LoRA" (#comfyui #aiinfluencer #skinenhancer #krea2), a hunt for a ComfyUI UGC LoRA, and matching picks to the bases he runs (Minimax, probably Flux; Krea 2 not yet, obtainable). New Category N — LoRAs: UGC & ComfyUI holds the 4 finds, each with the same treatment as the research pass above (researched description, how-it's-used line, keyword set in the entry, in `tool-keywords.json`, and on the dashboard):

- **InstaPic: Ultrareal** — style LoRA family by The Midnight Lab (Civitai model 2168120); one build per base: Flux (original), Z-Image (ZIT), Flux 2 Klein, Krea 2 (Krea2_V1), Minimax. Trigger `instapic`, strength 0.8–1.2, CFG 1. License allows selling generated images; the LoRA file itself may not be resold or hosted on generation services. **Flagged unknown, carried as labeled: whether the Minimax build targets MiniMax H3 video or stills is UNCONFIRMED.**
- **UltraInsta (CuteCaption)** — character/identity LoRA for one consistent AI influencer (Civitai model 2410789, listed on civitai.red); Krea 2 version V1.1, lineage written for Z-Image; trigger `INST4GR4M`; trained on ~500 curated images pruned from ~2,000 over ~3 years.
- **AmateurPhoto** — Flux.1 amateur-snapshot style LoRA (Hugging Face t666moriginal/fluxamat; OthmaneNAHYL/FLUX-Amateur-Photography-LoRA v6 file, 306 MB); "shot on iPhone, posted to WhatsApp" look; long trigger phrase beginning "Shot on iPhone photo of".
- **Instagirl WAN 2.2** — Wan 2.2 video style LoRA (Hugging Face nathanielthomas/instagirl-wan-2.2; primary page on Civitai); trigger `Instagirl`, strength 1.0; repo ships a ready ComfyUI workflow.

- None of the four is downloaded or installed; all four are NONE UNTIL USED, and the download-comb rule (safetensors, source + hash check) applies before any grab.
- Counts now: 257 tools — 45 DIRECT / 15 CAPABILITY / 197 NONE UNTIL USED. Names list: `github-tools-names-257.txt` (the 253 file stays as the prior snapshot).

## 15-minute verification checklist (for the document)
Goal: turn "I think I have 30–40% of these" into a real count.
1. Claude Code / Claude apps on the PC (5 min): list installed skills, plugins, hooks, and MCP servers. Mark every Category A/C/D item found as Installed, and note which project folders they're in (a skill in one project does NOT affect other projects).
2. Model routing (2 min): check which gateway/endpoint Claude Code and other apps point at (OmniRoute? FreeLLMAPI? direct Anthropic? Ollama?). Whatever is in that setting is the only gateway that affects output.
3. Apps on PC + MacBook (4 min): scan installed apps / Start menu / Applications for Category B/E/F/H standalones (Ollama, LibreChat, meetily, Fincept, etc.). "Downloaded a repo once" counts as Cloned, not Installed — note which.
4. Cloned repos (2 min): list the dev folders (e.g. ~/dev, ~/workspace/repos). Mark each match as Cloned.
5. Browser/phone (2 min): any web apps he actually logs into (n8n, Dify, Onyx) count as In Use only if he's opened them in the last 30 days.
Then: count Installed + In Use vs the ~122 total. That percentage is the real version of his 30–40% estimate.

Status labels to use in the tracker: Installed / Cloned only / In use (last 30 days) / Not installed / To verify.

## Appendix for the document — Prompt #7 (DRAFT, not sent)
Title: Claude Prompt #7 — Installed Tools Inventory Scan (read-only)
Ask Claude on the PC to: (1) inventory Claude Code skills/plugins/hooks/MCP servers and which projects they apply to; (2) report which model gateway/endpoint each AI app points at; (3) list cloned repos in the dev folders and installed apps matching a supplied name list (this inventory); (4) for each match report: name, kind, where found, last modified/used if available; (5) change nothing, install nothing, delete nothing — report only, by email as usual. Opus runs it solo while Fable credits are limited. This prompt is PREPARED ONLY — Winston will not send it without Tyler's go-ahead, per Tyler's standing rule.

## Honest gaps to state in the document
- Two saves could not be turned into tools: one reel hyped 3 tools without naming them; one save was a TradingView "GODMODE" indicator pitch, not a GitHub repo. Both excluded.
- Star counts and claims come from the reels (2026 posts) and were not re-verified repo by repo.
- Installed status is mostly "To verify" on purpose — guessing would make the dashboard feel complete while being wrong.
