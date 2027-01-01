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
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASELINE = ROOT / "tests" / "original_baseline.json"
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
    "Instant Meshes",
    "Pascal Editor",
    "Raea (Render Anything Engine)",
    "TRELLIS.2",
    "Unreal MCP",
    "lemo-opuscar",
}

# Motion tools. FFmpeg and ComfyUI stay in Video, not here.
ANIMATION = {
    "Blender",
    "Clawd Actor",
    "Emil Kowalski Skills (emil-design-eng)",
    "GSAP",
    "HeyGem (Duix-Avatar)",
    "Hyperframes",
    "Open LLM VTuber",
    "PersonaLive",
    "Raea (Render Anything Engine)",
    "Remotion",
    "lemo-opuscar",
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
    "brag",
    "claude-video",
    "lemo-opuscar",
    "yt-dlp",
}

VOICE = {
    "HeyGem (Duix-Avatar)",
    "Open LLM VTuber",
    "PersonaLive",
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
    "Rust Anything",
    "Gemini CLI",
    "Mini-SWE-Agent",
    "Open Interpreter",
    "OpenClaude",
    "OpenHands",
    "Orca",
    "Pi",
    "claude-squad",
    "gastown",
    "herdr",
    "opencode",
}

CONNECTORS = {
    "Apify MCP",
    "Codebase Memory MCP",
    "Composio",
    "Rust Anything",
    "Figma MCP",
    "Keepa MCP",
    "Playwright MCP",
    "TradingView MCP",
    "Unreal MCP",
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
    for line in (ROOT / "tools.jsonl").read_text(encoding="utf-8").splitlines():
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


def entry_hash(entry: dict) -> str:
    blob = json.dumps(project(entry), ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(blob.encode()).hexdigest()


def tag_faults(entry: dict, names: set[str]) -> list[str]:
    """What is wrong with an entry's use_when phrases and its pairs."""
    name = entry["name"]
    faults = []
    phrases = entry.get("use_when") or []
    if not 4 <= len(phrases) <= 7:
        faults.append(f"{name} has {len(phrases)} use_when phrases; write 4 to 7 (see SCHEMA.md)")
    if len({phrase.lower() for phrase in phrases}) != len(phrases):
        faults.append(f"{name} repeats a use_when phrase")
    own_name = re.compile(r"(?<![a-z0-9])" + re.escape(name.lower()) + r"(?![a-z0-9])")
    for phrase in phrases:
        if not 4 <= len(phrase.split()) <= 12 or phrase.endswith("."):
            faults.append(f"{name} use_when {phrase!r} is not 4 to 12 words without a full stop")
        if own_name.search(phrase.lower()):
            faults.append(f"{name} use_when {phrase!r} names the tool; a person who needs it does not know its name")
    pairs = entry.get("pairs_with")
    if not isinstance(pairs, list):
        faults.append(f"{name} has no pairs_with list")
        pairs = []
    if name in pairs or len(set(pairs)) != len(pairs):
        faults.append(f"{name} is paired with itself or with one tool twice")
    for pair in pairs:
        if pair not in names:
            faults.append(f"{name} is paired with {pair!r}, which is not on the shelf")
    return faults


def main() -> None:
    entries = load()
    failures: list[str] = []

    if "--write-baseline" in sys.argv:
        baseline = {entry["name"]: entry_hash(entry) for entry in entries}
        BASELINE.write_text(json.dumps(baseline, indent=2, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
        print(f"wrote {len(baseline)} baseline hashes")
        return

    if not BASELINE.exists():
        failures.append("tests/original_baseline.json is missing")
        baseline = {}
    else:
        baseline = json.loads(BASELINE.read_text(encoding="utf-8"))

    by_name = {entry["name"]: entry for entry in entries}
    for name, digest in baseline.items():
        entry = by_name.get(name)
        if entry is None:
            failures.append(f"removed entry {name}")
            continue
        got = entry_hash(entry)
        if got != digest:
            failures.append(f"original fields changed for {name}: {got}")

    names = [entry["name"] for entry in entries]
    if len(names) != len(set(names)):
        failures.append("duplicate names")

    costs = {"free", "freemium", "paid", "unknown"}
    for entry in entries:
        if entry.get("cost") not in costs:
            failures.append(f"{entry['name']} has cost {entry.get('cost')!r}")
        if not str(entry.get("cost_note") or "").strip():
            failures.append(f"{entry['name']} has no cost note")
        source = str(entry.get("cost_source") or "")
        if not source.startswith("http"):
            failures.append(f"{entry['name']} has no cost source")

    topics = {item["id"] for item in json.loads((ROOT / "design" / "topics.json").read_text(encoding="utf-8"))}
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

    for entry in entries:
        failures.extend(tag_faults(entry, set(names)))

    present = set(names)
    for topic, expected in BOXES.items():
        found = names_for(entries, topic)
        missing = expected - found
        if missing:
            failures.append(f"{topic} missing {sorted(missing)}")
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

    # Every entry has a category, and each shelf letter has one spelling of it.
    titles: dict[str, set[str]] = {}
    for entry in entries:
        if not entry.get("category"):
            failures.append(f"{entry['name']} has no category")
        if entry.get("shelf"):
            titles.setdefault(entry["shelf"], set()).add(entry.get("category") or "")
    for letter, spellings in sorted(titles.items()):
        if len(spellings) > 1:
            failures.append(f"shelf {letter} has more than one category spelling: {sorted(spellings)}")

    homes = [entry["topics"][0] for entry in entries]
    if len(homes) != len(entries):
        failures.append("a home topic is missing")

    launchers = ("open-shelf.sh", "open-shelf.cmd")
    for name in launchers:
        body = (ROOT / name).read_text(encoding="utf-8")
        if "PORT=8790" not in body and "set PORT=8790" not in body:
            failures.append(f"{name} does not use port 8790")
        if "already taken" not in body:
            failures.append(f"{name} does not say when the port is taken")
        if "http.server 8765" in body or "localhost:8765" in body:
            failures.append(f"{name} still starts on port 8765")

    # The shelf is shared. Nothing a stranger or their agent reads may describe
    # one person's computer, rules, or other apps.
    for entry in entries:
        if entry.get("unchecked"):
            failures.append(f"{entry['name']} is marked unchecked in the shared list; every shared entry is checked")
        if entry.get("on_pc"):
            failures.append(f"{entry['name']} is marked on_pc in the shared list; that belongs in a person's own on-this-pc.txt")
        if "tyler" in json.dumps(entry, ensure_ascii=False).lower():
            failures.append(f"{entry['name']} mentions the maker's own setup")
    shared = (
        "README.md",
        "AGENTS.md",
        "SCHEMA.md",
        "open-shelf.sh",
        "open-shelf.cmd",
        "Tool Shelf Router.cmd",
        "apps/toolshelf/router/src/server.rs",
    )
    for name in shared:
        body = (ROOT / name).read_text(encoding="utf-8")
        for word in ("Tyler's", "Tyler has", "Winston", "Muse"):
            if word in body:
                failures.append(f"{name} still says {word!r}, which only fits the maker's own PC")
    # Pages a visitor sees, and the files the page is built from.
    pages = (
        "Tool Shelf.html",
        "viewer/app.js",
        "viewer/index.html",
        "design/DESIGN.md",
        "apps/toolshelf/ui/index.html",
        "SECURITY.md",
        "docs/YOUR-OWN-SHELF.md",
    ) + tuple(
        # the app's script is split across ui/*.js files
        p.relative_to(ROOT).as_posix()
        for p in sorted((ROOT / "apps/toolshelf/ui").glob("*.js"))
    )
    for name in pages:
        body = (ROOT / name).read_text(encoding="utf-8")
        for word in ("Tyler's", "Winston", "Private index", "Not checked yet"):
            if word in body:
                failures.append(f"{name} still says {word!r}, which is wrong on a shared shelf")
    # Notes and ideas in the list must fit any reader, not one desk.
    personal = ("shelf's maker", "shelf maker", "photo-desk", "photo-business", "not installed", "on the pc", "the windows pc")
    for entry in entries:
        text = json.dumps(entry, ensure_ascii=False).lower()
        for phrase in personal:
            if phrase in text:
                failures.append(f"{entry['name']} says {phrase!r}, which describes one person's setup")
    for name in ("README.md", "AGENTS.md"):
        if "github-tools-inventory.md" in (ROOT / name).read_text(encoding="utf-8"):
            failures.append(f"{name} points readers at github-tools-inventory.md, a personal working file")
    if (ROOT / "github-tools-inventory.md").exists():
        failures.append("github-tools-inventory.md is back in the repo; it is the maker's personal working file")
    license_file = ROOT / "LICENSE"
    if not license_file.exists() or "Apache License" not in license_file.read_text(encoding="utf-8"):
        failures.append("LICENSE is missing or is not Apache 2.0")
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

    prompts = subprocess.run(
        ["node", "tests/prompts.test.mjs"],
        cwd=ROOT,
        text=True,
        capture_output=True,
    )
    if prompts.returncode != 0:
        failures.append(prompts.stdout + prompts.stderr)

    if failures:
        print("FAILED")
        print("\n".join(failures))
        sys.exit(1)

    print(f"ok {len(entries)} entries, original fields of known entries unchanged")
    for topic, expected in BOXES.items():
        print(f"ok {topic} box includes its {len(expected)} required tools")
    print(node.stdout.strip())


if __name__ == "__main__":
    main()
