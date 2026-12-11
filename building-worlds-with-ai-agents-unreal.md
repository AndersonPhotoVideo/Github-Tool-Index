# Building Worlds with AI Agents in Unreal Engine — Process Notes

Source: "Building Worlds with AI Agents: A Guide for Unreal Engine Developers & Artists" — Epic Developer Community, by AndrejekBojan, published Nov 26, 2026. https://dev.epicgames.com/community/learning/tutorials/p4JmY/building-worlds-with-ai-agents-a-guide-for-unreal-engine-developers-artists

Saved Dec 11, 2026, after Tyler shared the link. This file is a step-by-step restatement of the method, written to hand to Claude/Fable. Wording is paraphrased; numbers, tool names, and links are from the guide.

**Honest flag up front:** the article is a high-level method guide, not a step-by-step tutorial. It contains no example prompts, no agent instruction text, no code blocks, no scripts, and no config snippets (no MCP JSON, no commandlet command lines, no file paths). What it gives is the structure: stages, checks, failure modes, and practices. The two embedded YouTube videos were not transcribed in the read.

## What it is

AI agents operate the Unreal Editor directly. Through the Model Context Protocol, an agent reads the scene, places actors, runs scripts, and verifies its own work. The agent does the construction; a person directs it — the person sets the plan, the reference, and the acceptance criteria, and the agent executes, checks against the criteria, and reports.

The findings come from two productions: an 8 km open-world valley built from survey data, and a mountain station for the game Colony. In both, very little was placed by hand. The author's production used Claude Code with the Claude Opus 4.5 model, running on the same machine as the editor.

Related guides in the same series: "Building an 8 km Open World from Survey Data" and "Building Modular Science-Fiction Interiors" (grid + kit modeled in Plasticity + one master material + 40 parts).

## The seven components

1. **Agent** — an AI coding agent on the same machine as the editor. Their production: Claude Code + Claude Opus 4.5.
2. **Interface** — the MCP server included with Unreal Engine 5.8 (experimental), extended with project-specific tools: sampling ground height, reading level contents, carving a river, and similar.
3. **Rules** — plain text files the agent reads at the start of every session. Each rejection by the art director becomes a new rule the same day, so the same error is not repeated.
4. **Skills** — longer instruction files for one task each (e.g. dressing a room). A skill lists the steps, the checks, and the reference values to apply.
5. **Checks** — scripts the agent runs after each stage. They return pass or fail with numbers, not a vague assessment.
6. **Critics** — a second agent that reviews captures and reports, clearing the obvious faults before a person looks.
7. **Headless processes** — separate editor processes that do heavy builds, so the interactive editor stays responsive.

**Concurrency rule:** only one process writes to an editor at a time. Two scripts saving in parallel once corrupted a level; it was restored from version control.

**Who decides what:** the art director's work was the plan, the reference, and the review. The agent built; the decisions about what the world contains and whether it looks right stayed with a person.

## How the agent connects to Unreal

MCP is the connection in this guide — not Editor Utility Widgets, not Remote Control. The experimental MCP server shipped with UE 5.8 is the interface, extended with project tools. Agents named as able to use it: Claude Code, Codex, Cursor. In the 5.9 preview, the Unreal Assistant gains a setting controlling how much the agent may do.

Community MCP servers named (explicitly not evaluated by the author): ChiR24/Unreal_mcp and runreal/unreal-mcp. The TerrainForge Toolset's MCP server is built on the Unreal MCP server. The article gives no MCP config file, JSON snippet, install command, port, or connection string.

## Stages, in order, each with a check that can fail

Never assign an agent a complete world. Split the work into stages; each stage ends in a result that passes or fails, and one stage's result becomes the next stage's input.

| Stage | What it defines | Check (numbers from the guide) |
|---|---|---|
| Terrain | One height grid every other layer reads | Error vs source data: 28 cm before alignment, 1.5 cm after |
| Water | Rivers and lakes that sit in the terrain | Every river point below its water level: 0 of 7,182 exposed |
| Roads | A line, and how terrain responds to it | No gaps; largest step at a joint 11 cm |
| Scatter | What grows where | Slope limits, floating or buried instances, budgets per cell — checks specified but not yet fully implemented |
| Structures | Buildings on a grid | All 155 layout elements within 5 cm; at least 9 m of rock above interior ceilings |
| Interiors | Functional rooms | 12 automated checks, validated against 11 planted faults |
| Streaming and HLODs | What loads at which distance | Inspected in play |

A verification step tells the agent when a stage is done, so nobody has to read logs to decide whether it succeeded.

## What the agent does vs what a person does

- **Agent:** rule-based, repeatable work with a numeric check — roads, scatter, kit assembly, greybox, HLOD setup. Bulk rebuilds and bakes — agent, in a headless process. Room dressing — agent, from a written plan, reviewed by a person.
- **Person:** hero composition and anything judged only by eye.

## The 9-step example workflow

The method does not depend on any specific plugin; it can be followed with engine features and custom tools.

1. Enable the MCP plugin (Experimental) and connect an agent. Read Epic's guidance on working with PCG and LLMs using Unreal MCP.
2. Give the agent its rules as a text file read in every session; add a rule for each rejection by the art director.
3. Import a heightmap from a terrain tool or from open elevation data as a Landscape.
4. Use the Water plugin for rivers and lakes and landscape splines for roads. River carving and road smoothing tools are available in the TerrainForge Toolset.
5. Scatter with PCG graphs, never with scripted edits per instance.
6. Run heavy work in headless processes with the World Partition builder commandlets, a few tiles per run.
7. Write one check per stage before the agent begins that stage, and validate it with a planted fault.
8. For interiors, require a written plan before placement and captures from every door.
9. Evaluate streaming and HLODs in play, and review the result visually.

## Practices that work

**1. One source of truth per layer.** For each layer, define which data is authoritative and which is derived. Terrain is the authority; water is derived from it — the step that carves a river channel also updates the water level, so river and water surface stay consistent. Terrain is imported once from the source data; every later operation reads the same height grid. Roads are defined by their spline and the terrain responds: a road far below ground can't be fixed by moving the road — the terrain must be cut, walled, or bridged.

**2. Prototype small, bake large.** An 8 km level can't be viewed whole in the editor, and saving triggers Nanite builds. Iterate on a small copy, then transfer the proven result to the full level. Their iteration happened on a 2 km copy sharing the same assets; changes were baked in headless processes, a few tiles per run.

**3. Plan before placement.** The interior skill, in order: survey the room (doors, stairs, windows, what the walls already provide); write a brief (who uses the room, what just happened in it); draw the plan as text (zones, a flow graph between doors, clearances in millimeters); use the architecture first (nooks before loose furniture); pick one focal point; place in three passes (large pieces, secondary pieces, clutter); capture from every door and review before reporting. Reference values from interior design practice: a comfortable aisle is 1,500 mm wide, a table needs 1,200 mm of clearance behind it, a chair 300 mm.

**4. Checks that can fail.** A check is only useful if it can fail. The interior checker is validated with planted faults: 12 checks against 11 planted faults, each fault caught by at least one check. Greybox validation example: input is the layout as a JSON file with 155 elements (position, size, rotation); presence — list the actors in the greybox folders and compare each with its entry, tolerance 5 cm; cover — sample ground height in a 3×3 grid above every interior volume, requiring at least 9 m of rock above it; sightlines — trace lines between defined viewpoints, require them clear; continuity — read the end points of every road piece, require no gaps; output — a table with one result per check plus captures from fixed viewpoints. In their production this confirmed all 155 elements and found three genuine faults, including a road end point misaligned by 2.3 m and an interior volume with under 9 m of rock above it. Treat a failed save as a script failure: in one observed case a headless save failed because the open editor held a lock on the level; the script reported it, and the save succeeded after the editor was closed.

**5. Visual review.** A passing check does not confirm the result looks right. Captures must be opened, compared with the intended result, and judged by a person or a critic agent. A critic reads 5–10 captures per review; a review takes 15–20 minutes. An agent should attempt a correction at most three times before asking a person for help.

## Failure modes (7) — cause and fix

1. **Memory blowup from incremental edits.** An agent placed instanced meshes through many small scripted edits; in about 25 minutes editor memory rose from 3.5 GB to 22 GB and the editor went unresponsive. Same failure in an unattended overnight run. Saving did not release the memory. Cause: undo history — every edit adds an entry, retained for the session, and the accumulated history is comparable to editor memory use. Fix: scatter with a PCG graph or a single batched call; never grow a large array edit by edit; keep the undo stack short by splitting work across sessions or running headless, where each process is short-lived. Regenerating baked PCG in a live editor with a large level open has the same effect (their runs went 3.5 GB to 22 GB in 90 minutes) — don't do it.
2. **PCG generation with no timeout.** The tool call that runs a PCG graph instance and waits has no deadline. When generation stalls, the agent waits forever and the session ends with no result; in one case a graph instance had not completed after several hours. Fix: don't wait for generations inside a long script — call each generation separately with a 10-minute timeout, and resume the next call after the timeout elapses.
3. **HLOD settings on the wrong partition.** A level showed about 1 km of terrain in play and nothing beyond. With World Partition runtime HLODs, the settings were applied to the wrong partition: a world has an editor partition for authoring and a runtime partition for streaming, and changing HLOD settings on the editor partition does not change what loads in play. Fix: configure HLODs on the runtime partitions. For an 8 km map, what worked was 256 m, 1 km, 4 km, and 8 km runtime HLODs. Note: the editor viewport shows every HLOD at once; streaming can only be evaluated in play.
4. **Landscape cliffs at road ends.** Road beds were landscape patches on a dedicated edit layer. Where a bed ended abruptly, the patch ended in a steep cliff — up to 5 m high in their level, visible from the road. Fix: end every bed in a continuous ramp, steep but unbroken, and hide it under a tunnel mouth, a retaining wall, or a rock.
5. **Unplanned prop placement.** In a mess hall dressed by a script-driven agent, 59 props were spread evenly across the floor: no gathering point, no clear path between doors, tables placed without regard to how people move through the room. Fix: require a written plan before any placement. An empty room is better than a room filled without a plan.
6. **Scaled kit pieces.** Where an opening was wider than the available door, the agent scaled the door. A modular kit depends on parts staying at fixed size: scaling breaks the grid, the clearances, and alignment with neighboring parts. Fix: never scale a kit piece. If no piece fits, change the layout or record the missing asset as a gap to be filled.
7. **Unsupported rock framing.** For entrances cut into a cliff, agents placed large rock meshes around the facades; the meshes floated in front of the cliff without support, and several entrances had no rock cover above them. Fix: hero rock framing is placed by a person, or by an agent only after the method and assets are proven on a small test case. A placement check cannot detect a rock that isn't supported.

## Tooling — Automation Forge / Kovati

- **TerrainForge** — a node-graph terrain tool inside the editor that builds terrain from a real location or a custom heightmap and exports it to Landscape, PCG, and the Water plugin. Uses the TerrainForge MCP server to connect an agent to the editor. Available on Fab. https://kovati.dev/tools/terrainforge
- **TerrainForge Toolset** — free and open source under Apache 2.0. Gives an agent 44 tools and 8 skills; its MCP server is built on the Unreal MCP server. Tools cover sampling terrain height, river carving, road smoothing, asset placement, and level editing. https://github.com/AutomationForge/TerrainForge-Toolset
- **RoomForge** — coming soon. Parts snap to one grid, with a plan editor and the furnishing skill with its checks. Grid spacing 1 m, wall thickness 0.2 m, ceiling height 3 m. https://kovati.dev/tools/roomforge
- Announced, not yet available: a PCG kit, a roads/rivers/trails kit, and an open-world production playbook.

## Practical tips

- Set a memory ceiling: define it before the agent starts, and enforce it outside the agent.
- Use timeouts: apply a timeout to every operation that waits.
- Keep a small copy: maintain a reduced version of the world for iteration.
- Plant faults: validate every check with a deliberate error.
- Record rejections: convert each rejection into a written rule the same day.
- Credit your data: when using real survey data, credit it as its license requires.

## Limits of current agents

- **Visual judgment:** agents don't reliably judge what looks right, what should stay empty, or where a focal point belongs.
- **Needs a reference:** agents build accurately to a locked reference and invent content without one; the invented content is plausible but often incoherent, and hard to detect without a reference to compare against.
- **Self-assessment:** an agent doesn't reliably evaluate its own captures. A critic agent improves this; it doesn't remove the need for a person to review.
- **Performance:** targets weren't met everywhere. The station hits 60 fps at Medium quality in the editor, but drops to 22 fps at High in the editor and 28 fps in Play In Editor. The valley, using Nanite landscape, holds 45–60 fps at High in the editor even with a 32 km draw distance.

Conclusion, restated: agents can do a large share of world building in Unreal, provided the work is structured into stages, each with a check that can fail, and a person keeps control of the plan, the reference, and the final review.

## Epic docs linked from the article

- Unreal MCP in the editor — https://dev.epicgames.com/documentation/en-us/unreal-engine/unreal-mcp-in-the-editor
- Working with PCG and LLMs using Unreal MCP — https://dev.epicgames.com/documentation/en-us/unreal-engine/working-with-pcg-and-llms-using-unreal-mcp
- City Sample PCG and MCP — https://dev.epicgames.com/documentation/en-us/unreal-engine/city-sample-pcg-and-mcp
- Devlog, "I Gave AI Agents 8 Days to Build Colony's World" — https://www.youtube.com/watch?v=3W-5q0o3Fkc

## Transfer to Hollow Creek (Winston's notes, Dec 11, 2026)

- The interface in this guide is the engine's built-in MCP server from UE 5.8, extended with project tools. Tyler's project is UE 5.9. The Unreal MCP already in his tool index is the community server chongdashu/unreal-mcp (README marks it experimental, production use not recommended) — a different thing from the engine's built-in server. Worth checking which one Fable is actually wired to before building on it.
- The stage-and-check pattern fits the overnight Fable setup directly: one stage at a time, each with a pass/fail check written before the stage starts, validated with a planted fault. Same for the one-writer-at-a-time rule and heavy work in short-lived headless processes.
- Failure mode 1 (undo-history memory blowup) is the one that matters most for overnight runs: batch calls, never grow arrays edit by edit, and don't regenerate PCG in the live editor on a large level.
- Prototype small / bake large maps to Hollow Creek as: iterate on a small copy of the map, transfer proven results to the full level.
- The guide does not cover Tyler's TRELLIS texture problem — different layer of the pipeline.
- Version drift flags: published Nov 26, 2026; UE 5.8 is the main version, 5.9 preview for the Unreal Assistant setting; RoomForge is coming soon, not shipped; no version numbers given for Claude Code, TerrainForge, or the Toolset.
