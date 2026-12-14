#!/usr/bin/env python3
"""Add kind and topics to tools.jsonl without changing the original fields.

Safe to run again. tools.jsonl stays the list agents grep.
"""

from __future__ import annotations

import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PATH = ROOT / "tools.jsonl"
TOPICS = json.loads((ROOT / "design" / "topics.json").read_text(encoding="utf-8"))
TOPIC_IDS = {item["id"] for item in TOPICS}

SHELF_TOPIC = {
    "A": "skills",
    "B": "models",
    "C": "agents",
    "D": "web",
    "E": "pictures",
    "F": "money",
    "G": "safety",
    "H": "business",
    "I": "social",
    "J": "learn",
    "K": "computer",
    "L": "testing",
    "M": "intel",
    "N": "looks",
}

DEFAULT_KIND = {
    "A": "skill",
    "B": "app",
    "C": "library",
    "D": "tool",
    "E": "app",
    "F": "tool",
    "G": "tool",
    "H": "app",
    "I": "tool",
    "J": "library",
    "K": "tool",
    "L": "tool",
    "M": "tool",
    "N": "model",
}

KINDS = {"skill", "tool", "app", "model", "mcp", "library"}

# First id is the home group on the unfiltered shelf.
# Later ids are the other boxes that should also show the tool.
TOPIC_OVERRIDE = {
    "Blender": ["3d", "animation", "video", "pictures"],
    "TRELLIS.2": ["3d", "models", "pictures"],
    "Instant Meshes": ["3d", "pictures"],
    "Pascal Editor": ["3d", "design"],
    "Unreal MCP": ["3d", "connectors"],
    "Depth Anything V2": ["3d", "models", "pictures"],
    "ComfyUI": ["pictures", "3d", "video"],
    "ArtCraft": ["pictures", "3d", "video"],
    "Raea (Render Anything Engine)": ["pictures", "3d", "animation", "video"],
    "lemo-opuscar": ["animation", "skills", "3d", "pictures", "video"],
    "GSAP": ["animation", "design"],
    "Remotion": ["animation", "video", "pictures"],
    "Hyperframes": ["animation", "video", "pictures"],
    "PersonaLive": ["animation", "video", "voice", "pictures", "models"],
    "Open LLM VTuber": ["animation", "voice", "computer"],
    "Clawd Actor": ["skills", "animation"],
    "Emil Kowalski Skills (emil-design-eng)": ["skills", "design", "animation"],
    "HeyGem (Duix-Avatar)": ["video", "animation", "voice", "pictures"],
    "FFmpeg": ["video"],
    "OpenMontage": ["video", "pictures", "skills"],
    "AutoClip_mvp": ["video", "pictures"],
    "FaceFusion": ["video", "pictures"],
    "Open Generative AI": ["pictures", "video"],
    "Open Higgsfield AI": ["pictures", "video"],
    "yt-dlp": ["web", "video"],
    "brag": ["skills", "video", "pictures"],
    "claude-video": ["skills", "video", "pictures"],
    "Instagirl WAN 2.2": ["looks", "pictures", "social", "video"],
    "Invidious": ["models", "video"],
    "Whisper": ["voice", "models"],
    "meetily": ["business", "voice"],
    "Claude-Mem": ["memory", "skills"],
    "claude-subconscious": ["memory", "skills"],
    "Codebase Memory MCP": ["memory", "connectors", "agents"],
    "OpenViking": ["memory", "learn"],
    "Graft": ["memory", "agents"],
    "Cursor": ["coding"],
    "Rust Anything": ["coding", "connectors", "skills"],
    "Strata": ["models"],
    "Basalt": ["models"],
    "Qwen4-35B-A3B UD-IQ4_XS": ["models"],
    "Qwen4-35B-A3B Uncensored Heretic v2": ["models"],
    "Qwen4-35B-A3B Strata Balanced": ["models"],
    "Aider": ["coding"],
    "Cline": ["coding"],
    "Codex": ["coding"],
    "opencode": ["coding"],
    "Gemini CLI": ["coding"],
    "OpenClaude": ["coding"],
    "Antigravity": ["coding"],
    "OpenHands": ["coding", "agents"],
    "claude-squad": ["coding", "skills"],
    "Pi": ["coding", "agents"],
    "Mini-SWE-Agent": ["coding", "agents"],
    "Orca": ["coding", "agents"],
    "herdr": ["coding", "agents"],
    "gastown": ["coding", "agents"],
    "Open Interpreter": ["coding", "agents"],
    "Keepa MCP": ["connectors"],
    "Figma MCP": ["connectors", "design"],
    "Playwright MCP": ["connectors", "web"],
    "Apify MCP": ["connectors", "web"],
    "TradingView MCP": ["connectors", "money"],
    "Composio": ["connectors", "agents"],
    "Figma": ["design"],
    "Penpot": ["design"],
    "Hallmark": ["skills", "design"],
    "Impeccable": ["skills", "design"],
    "UI/UX Pro Max": ["skills", "design"],
    "taste-skill": ["skills", "design"],
    "Diagram Design": ["skills", "design"],
    "InstaPic: Ultrareal": ["looks", "pictures"],
    "UltraInsta (CuteCaption)": ["looks", "pictures"],
    "AmateurPhoto": ["looks", "pictures"],
    "Academic Research Skills": ["learn", "skills"],
    "Claude Ads": ["business", "skills"],
    "Marketing Skills for Claude Code": ["skills", "business"],
    "Graphify": ["agents", "skills"],
    "Kronos": ["money", "models"],
    "Cactus Compute": ["computer", "models"],
    "MiniMind": ["learn", "models"],
}

KIND_OVERRIDE = {
    "Book to Skill": "tool",
    "Craft Anything": "tool",
    "Rust Anything": "tool",
    "Strata": "app",
    "Basalt": "app",
    "Qwen4-35B-A3B UD-IQ4_XS": "model",
    "Qwen4-35B-A3B Uncensored Heretic v2": "model",
    "Qwen4-35B-A3B Strata Balanced": "model",
    "Headroom": "tool",
    "No AI Slop": "tool",
    "hcom": "tool",
    "find-skills": "tool",
    "REA": "tool",
    "Flightdeck": "app",
    "claude-squad": "app",
    "Fabric": "library",
    "awesome-claude-code": "library",
    "Everything Claude Code": "library",
    "Aider": "tool",
    "Codex": "tool",
    "Gemini CLI": "tool",
    "OpenClaude": "tool",
    "opencode": "tool",
    "FreeLLMAPI": "tool",
    "OmniRoute": "tool",
    "LiteLLM": "tool",
    "Switchyard": "tool",
    "TurboFieldfare": "tool",
    "llama.cpp": "library",
    "vLLM": "library",
    "Codebase Memory MCP": "mcp",
    "Keepa MCP": "mcp",
    "Figma MCP": "mcp",
    "Orca": "app",
    "Agent Zero": "app",
    "Langflow": "app",
    "OpenHands": "app",
    "Odysseus": "app",
    "LLM Council": "app",
    "Paperclip": "app",
    "OpenClaw": "app",
    "agenticSeek": "app",
    "Pinecone": "app",
    "Agency Agents": "skill",
    "Graphify": "skill",
    "jev-kit": "skill",
    "SkillOpt": "skill",
    "Agent Reach": "tool",
    "Graft": "tool",
    "Mini-SWE-Agent": "tool",
    "Open Interpreter": "tool",
    "gastown": "tool",
    "herdr": "tool",
    "Hermes": "tool",
    "Pi": "tool",
    "Ruflow": "tool",
    "Code Review Graph": "tool",
    "Composio": "tool",
    "PRIME Agent": "tool",
    "Playwright MCP": "mcp",
    "Apify MCP": "mcp",
    "Browser Use": "library",
    "Crawl4AI": "library",
    "Scrapling": "library",
    "Puppeteer": "library",
    "Scrapy": "library",
    "Camofox Browser": "app",
    "Maxun": "app",
    "changedetection.io": "app",
    "Apify": "app",
    "Depth Anything V2": "model",
    "TRELLIS.2": "model",
    "Whisper": "model",
    "PersonaLive": "model",
    "Instant Meshes": "tool",
    "AutoClip_mvp": "tool",
    "OpenMontage": "tool",
    "Redink": "tool",
    "ppt-master": "tool",
    "FFmpeg": "tool",
    "Hyperframes": "library",
    "Remotion": "library",
    "Unreal MCP": "mcp",
    "TradingView MCP": "mcp",
    "Fincept Terminal": "app",
    "OpenTerminal": "app",
    "ath-quant-desk": "app",
    "TradingAgents": "library",
    "Kronos": "model",
    "Bitwarden": "app",
    "Burp Suite": "app",
    "Wireshark": "app",
    "Nearby Glasses": "app",
    "Claude Ads": "skill",
    "Google Workspace CLI": "tool",
    "OpenSEO": "tool",
    "harper": "tool",
    "PaddleOCR": "tool",
    "AI Job Search": "tool",
    "Trigger.dev": "library",
    "ai-website-cloner-template": "library",
    "Postiz": "app",
    "Academic Research Skills": "skill",
    "Figma": "app",
    "Penpot": "app",
    "LLM-Wiki": "app",
    "OpenMAIC": "app",
    "Cactus Compute": "model",
    "Coolify": "app",
    "Open LLM VTuber": "app",
    "Sileo": "app",
    "Supabase": "app",
    "TrollStore": "app",
    "omarchy": "app",
    "muse-gadget-sdk": "library",
    "Airgorah": "app",
    "Exegol": "app",
    "Kali Linux": "app",
    "Ghidra": "app",
    "GOAD": "library",
    "RedTeam-Tools": "library",
    "h4cker": "library",
    "God's Eye View": "app",
    "KIPI": "app",
    "SatDump": "app",
    "OSINT4ALL": "library",
    "Google Stitch": "app",
}


def topics_for(entry: dict) -> list[str]:
    if entry["name"] in TOPIC_OVERRIDE:
        return list(TOPIC_OVERRIDE[entry["name"]])
    shelf = entry.get("shelf")
    if shelf is None:
        return ["design"]
    return [SHELF_TOPIC[shelf]]


def kind_for(entry: dict) -> str:
    if entry["name"] in KIND_OVERRIDE:
        return KIND_OVERRIDE[entry["name"]]
    shelf = entry.get("shelf")
    if shelf is None:
        return "library"
    return DEFAULT_KIND[shelf]


def main() -> None:
    lines = PATH.read_text(encoding="utf-8").splitlines()
    entries = [json.loads(line) for line in lines if line.strip()]
    out_lines = []
    for entry in entries:
        original = {key: value for key, value in entry.items() if key not in {"kind", "topics"}}
        kind = kind_for(original)
        topics = topics_for(original)
        if kind not in KINDS:
            raise SystemExit(f"bad kind for {original['name']}: {kind}")
        unknown = [topic for topic in topics if topic not in TOPIC_IDS]
        if unknown or not topics:
            raise SystemExit(f"bad topics for {original['name']}: {topics}")
        original["kind"] = kind
        original["topics"] = topics
        out_lines.append(json.dumps(original, ensure_ascii=False, separators=(", ", ": ")))
    PATH.write_text("\n".join(out_lines) + "\n", encoding="utf-8", newline="\n")
    print(f"tagged {len(out_lines)} entries")


if __name__ == "__main__":
    main()
