#!/usr/bin/env python3
"""Prove tools.jsonl did not lose an entry, and each box stays on-topic.

3D is one box. Animation, Video, Voice, Memory, Coding, and Connectors
are checked the same way: the filter for that box returns only those tools.

The hash covers the original fields only (name, repo, shelf, category,
summary, description, how_used, keywords, note). kind and topics are ignored,
so adding browse tags cannot change it. Order is part of the hash.
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXPECTED_COUNT = 311
EXPECTED_SHA = "debb3309c7dc54101f65f74af48d81955d3fc0eb1807272e9484a2fedf560988"
ORIGINAL_KEYS = (
    "name",
    "repo",
    "shelf",
    "category",
    "summary",
    "description",
    "how_used",
    "keywords",
    "note",
)

# Each of these describes 3D work in its own summary, description, or keywords.
# ComfyUI generates 3D models. lemo-opuscar builds films with Three.js.
THREE_D = {
    "ArtCraft",
    "Blender",
    "ComfyUI",
    "Depth Anything V2",
    "Effekseer",
    "EngineWire",
    "FastNoise2",
    "Gaea",
    "Godot",
    "Houdini",
    "Instant Meshes",
    "Jolt Physics",
    "Material Maker",
    "MediaPipe",
    "NeDO",
    "Pascal Editor",
    "Raea (Render Anything Engine)",
    "Recast Navigation",
    "Sculta",
    "TRELLIS.2",
    "Terrain3D",
    "TerrainForge",
    "TerrainForge Toolset",
    "The Forge",
    "Unreal MCP",
    "Unreal MCP (runreal)",
    "Voxel Tools",
    "World Creator",
    "World Machine",
    "lemo-opuscar",
    "meshoptimizer",
    "ozz-animation",
    "three.js",
}

# Motion tools. FFmpeg and ComfyUI stay in Video, not here.
ANIMATION = {
    "Blender",
    "Clawd Actor",
    "Effekseer",
    "Emil Kowalski Skills (emil-design-eng)",
    "GSAP",
    "HeyGem (Duix-Avatar)",
    "Hyperframes",
    "Open LLM VTuber",
    "PersonaLive",
    "Raea (Render Anything Engine)",
    "Remotion",
    "lemo-opuscar",
    "ozz-animation",
}

# Moving pictures. Whisper is Voice. n8n is not video.
VIDEO = {
    "ArtCraft",
    "AutoClip_mvp",
    "Blender",
    "ComfyUI",
    "FFmpeg",
    "FaceFusion",
    "HeyGem (Duix-Avatar)",
    "Hyperframes",
    "Instagirl WAN 2.2",
    "Invidious",
    "Open Generative AI",
    "Open Higgsfield AI",
    "OpenMontage",
    "PersonaLive",
    "Raea (Render Anything Engine)",
    "Remotion",
    "Viewmax",
    "brag",
    "claude-video",
    "lemo-opuscar",
    "yt-dlp",
}

VOICE = {
    "Chatterbox",
    "ElevenLabs",
    "Handy",
    "HeyGem (Duix-Avatar)",
    "Open LLM VTuber",
    "PersonaLive",
    "VoiceStudio",
    "Whisper",
    "meetily",
}

MEMORY = {
    "Claude-Mem",
    "Codebase Memory MCP",
    "Graft",
    "OpenViking",
    "claude-subconscious",
}

CODING = {
    "Aider",
    "Antigravity",
    "Cline",
    "Codex",
    "Cursor",
    "Gemini CLI",
    "MCP Python SDK",
    "MCP TypeScript SDK",
    "Mini-SWE-Agent",
    "Open Interpreter",
    "OpenClaude",
    "OpenHands",
    "Orca",
    "Pi",
    "Rust Anything",
    "Tauri",
    "WXT",
    "claude-squad",
    "discord.js",
    "gastown",
    "herdr",
    "opencode",
}

CONNECTORS = {
    "Apify MCP",
    "Codebase Memory MCP",
    "Composio",
    "EngineWire",
    "Figma MCP",
    "Keepa MCP",
    "MCP Python SDK",
    "MCP TypeScript SDK",
    "Playwright MCP",
    "Rust Anything",
    "TerrainForge Toolset",
    "TradingView MCP",
    "Unreal MCP",
    "Unreal MCP (runreal)",
}

BOXES = {
    "3d": THREE_D,
    "animation": ANIMATION,
    "video": VIDEO,
    "voice": VOICE,
    "memory": MEMORY,
    "coding": CODING,
    "connectors": CONNECTORS,
}

# Look related at a glance, and must stay out of the 3D box.
NOT_3D = {
    "God's Eye View",
    "GSAP",
    "build-your-own-x",
    "FFmpeg",
    "Ollama",
    "n8n",
    "Bitwarden",
    "Sherlock",
    "instagram-scraper",
}

REQUIRED = ("name", "repo", "shelf", "category", "summary", "description", "how_used", "keywords")


def project(entry: dict) -> dict:
    return {key: entry[key] for key in ORIGINAL_KEYS if key in entry}


def load() -> list[dict]:
    entries = []
    for line in (ROOT / "tools.jsonl").read_text().splitlines():
        if line.strip():
            entries.append(json.loads(line))
    return entries


def fingerprint(entries: list[dict]) -> str:
    blob = "\n".join(
        json.dumps(project(entry), ensure_ascii=False, sort_keys=True, separators=(",", ":"))
        for entry in entries
    )
    return hashlib.sha256(blob.encode()).hexdigest()


def names_for(entries: list[dict], topic: str) -> set[str]:
    return {entry["name"] for entry in entries if topic in entry.get("topics", [])}


def main() -> None:
    entries = load()
    failures: list[str] = []

    if len(entries) != EXPECTED_COUNT:
        failures.append(f"count is {len(entries)}, expected {EXPECTED_COUNT}")

    digest = fingerprint(entries)
    if digest != EXPECTED_SHA:
        failures.append(f"original-field hash changed: {digest}")

    names = [entry["name"] for entry in entries]
    if len(names) != len(set(names)):
        failures.append("duplicate names")

    topics = {item["id"] for item in json.loads((ROOT / "design" / "topics.json").read_text())}
    kinds = {"skill", "tool", "app", "model", "mcp", "library"}

    for entry in entries:
        missing = [key for key in REQUIRED if key not in entry]
        if missing:
            failures.append(f"{entry.get('name')} missing {missing}")
        if entry.get("kind") not in kinds:
            failures.append(f"{entry.get('name')} bad kind {entry.get('kind')}")
        entry_topics = entry.get("topics")
        if not isinstance(entry_topics, list) or not entry_topics:
            failures.append(f"{entry.get('name')} missing topics")
        elif any(topic not in topics for topic in entry_topics):
            failures.append(f"{entry.get('name')} unknown topics {entry_topics}")

    present = set(names)
    for topic, expected in BOXES.items():
        found = names_for(entries, topic)
        if found != expected:
            failures.append(
                f"{topic} set mismatch\n only in data: {sorted(found - expected)}\n missing: {sorted(expected - found)}"
            )
        missing_names = expected - present
        if missing_names:
            failures.append(f"{topic} names missing from the shelf: {sorted(missing_names)}")

    found_3d = names_for(entries, "3d")
    for name in NOT_3D:
        if name not in present:
            failures.append(f"lost non-3D entry {name}")
        if name in found_3d:
            failures.append(f"{name} should not be in the 3D box")

    animation = names_for(entries, "animation")
    for name in ("FFmpeg", "ComfyUI", "n8n", "Ollama", "Bitwarden"):
        if name in animation:
            failures.append(f"{name} should not be in the Animation box")
    video = names_for(entries, "video")
    for name in ("n8n", "Whisper", "Ollama", "Bitwarden", "GSAP"):
        if name in video:
            failures.append(f"{name} should not be in the Video box")

    homes = [entry["topics"][0] for entry in entries]
    if len(homes) != EXPECTED_COUNT:
        failures.append("a home topic is missing")

    launchers = ("open-shelf.sh", "open-shelf.cmd")
    for name in launchers:
        body = (ROOT / name).read_text(encoding="utf-8")
        if "PORT=8790" not in body and "set PORT=8790" not in body:
            failures.append(f"{name} does not use port 8790")
        if "already taken" not in body:
            failures.append(f"{name} does not say when the port is taken")
        if "Winston" not in body or "8765" not in body:
            failures.append(f"{name} does not warn that 8765 belongs to Winston")
        if "http.server 8765" in body or "localhost:8765" in body:
            failures.append(f"{name} still starts on port 8765")
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    design = (ROOT / "design" / "DESIGN.md").read_text(encoding="utf-8")
    viewer = (ROOT / "viewer" / "app.js").read_text(encoding="utf-8")
    for label, body in (("README.md", readme), ("design/DESIGN.md", design), ("viewer/app.js", viewer)):
        if "localhost:8790" not in body:
            failures.append(f"{label} does not point at port 8790")
        if "localhost:8765" in body:
            failures.append(f"{label} still points at port 8765")

    built = subprocess.run(
        [sys.executable, "scripts/build_shelf_html.py", "--check"],
        cwd=ROOT,
        text=True,
        capture_output=True,
    )
    if built.returncode != 0:
        failures.append((built.stdout or "") + (built.stderr or "") + "Tool Shelf.html is out of date")

    node = subprocess.run(
        ["node", "tests/filter.test.mjs"],
        cwd=ROOT,
        text=True,
        capture_output=True,
    )
    if node.returncode != 0:
        failures.append(node.stdout + node.stderr)

    if failures:
        print("FAILED")
        print("\n".join(failures))
        sys.exit(1)

    print(f"ok {EXPECTED_COUNT} entries, original fields unchanged")
    for topic, expected in BOXES.items():
        print(f"ok {topic} box is exactly {len(expected)} tools")
    print(node.stdout.strip())


if __name__ == "__main__":
    main()
