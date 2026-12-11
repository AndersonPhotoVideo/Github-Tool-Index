#!/usr/bin/env python3
"""Add detail fields to tools.jsonl from each repo's README when it can be read.

Existing name, repo, shelf, category, summary, description, how_used,
keywords, and note are left byte-for-byte alone. New fields are appended.
"""

from __future__ import annotations

import json
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

SKIP = re.compile(
    r"install|license|contribut|cmake|readme\.html|clone |npm |pip |docker|"
    r"copyright|build (the|from)|table of contents|badge|github\.com/.+/actions|"
    r"external resources|in-line|clon|git lfs|mirror|skip_smudge",
    re.I,
)

ROOT = Path(__file__).resolve().parents[1]
PATH = ROOT / "tools.jsonl"


def load() -> list[dict]:
    entries = []
    raw = PATH.read_bytes().replace(b"\r\n", b"\n").replace(b"\r", b"\n").decode("utf-8-sig")
    for line in raw.split("\n"):
        if line.strip():
            entries.append(json.loads(line))
    return entries


def fetch_readme(repo: str) -> str | None:
    if not repo or "/" not in repo:
        return None
    result = subprocess.run(
        ["gh", "api", f"repos/{repo}/readme", "-H", "Accept: application/vnd.github.raw"],
        capture_output=True,
        text=True,
        timeout=40,
    )
    if result.returncode != 0:
        return None
    text = result.stdout.strip()
    return text[:1800] if text else None


def first_plain_lines(readme: str) -> list[str]:
    lines = []
    for line in readme.splitlines():
        stripped = line.strip()
        if stripped.startswith(("- ", "* ")):
            stripped = stripped[2:].strip()
        if not stripped or stripped.startswith(("#", "!", "<", "|", "[", ">", "```", "---", "http")):
            continue
        if SKIP.search(stripped) or len(stripped) < 40 or len(stripped) > 280:
            continue
        if not stripped.endswith((".", "!", "?")):
            continue
        lines.append(stripped)
        if len(lines) >= 3:
            break
    return lines


def listed_jobs(description: str) -> list[str]:
    match = re.search(r":\s*([^.]{12,360})\.", description or "")
    chunk = match.group(1) if match else ""
    parts = []
    for piece in re.split(r",| and ", chunk):
        piece = piece.strip(" .")
        if 2 < len(piece) < 42 and not SKIP.search(piece):
            parts.append(piece)
    return parts[:8]


def ideas_for(entry: dict, jobs: list[str]) -> list[str]:
    name = entry["name"]
    summary = (entry.get("summary") or entry.get("description") or "").rstrip(".")
    how = (entry.get("how_used") or "").rstrip(".")
    words = [word for word in (entry.get("keywords") or []) if isinstance(word, str) and word.strip()]
    topics = set(entry.get("topics") or [])
    picks = jobs or words or ["the job in its summary"]
    first, second, third = (picks + picks + picks)[:3]
    ideas = []
    if topics & {"pictures", "video", "looks", "design"}:
        ideas.append(f"A photo or video deliverable that uses {name} for {first}.")
    if topics & {"3d", "animation"}:
        ideas.append(f"A 3D or motion piece that uses {name} for {second}, including {third} when that job is the one named on its page.")
    if "money" in topics:
        ideas.append(f"A research notebook that uses {name} for {first}. A person still decides any trade.")
    if topics & {"agents", "skills", "coding", "connectors", "memory", "models"}:
        ideas.append(f"An agent or coding setup that calls {name} for {first}. Its how-to line is: {how or summary}.")
    if topics & {"business", "social", "web", "learn"}:
        ideas.append(f"An office helper for the photo business that uses {name} for {second}.")
    if len(ideas) < 3 and len(picks) > 2:
        ideas.append(f"Another pass that uses {name} for {picks[-1]}, which is already named for it.")
    if len(ideas) < 3 and how:
        ideas.append(f"Build the workflow its how-to line already describes, and stop there: {how}.")
    if not ideas:
        ideas.append(f"A small project that uses {name} for this and nothing beyond it: {summary}.")
    unique = []
    for idea in ideas:
        if idea not in unique:
            unique.append(idea)
    while len(unique) < 3:
        unique.append(f"Use {name} for {first}, which is already named for it, and skip jobs it does not claim.")
    return unique[:4]


def pairs_for(entry: dict, by_topic: dict[str, list[str]]) -> list[str]:
    names = []
    for topic in entry.get("topics") or []:
        for other in by_topic.get(topic, []):
            if other != entry["name"] and other not in names:
                names.append(other)
            if len(names) >= 4:
                return names
    return names


def enrich(entry: dict, readme: str | None, by_topic: dict[str, list[str]]) -> None:
    description = (entry.get("description") or "").strip()
    how_used = (entry.get("how_used") or "").strip()
    summary = (entry.get("summary") or "").strip()
    extra = first_plain_lines(readme) if readme else []
    details_parts = [part for part in (description, how_used) if part]
    known = re.sub(r"[^a-z0-9]+", " ", " ".join(details_parts).lower())
    for line in extra:
        folded = re.sub(r"[^a-z0-9]+", " ", line.lower())
        if folded[:60] in known or line in description or line in how_used:
            continue
        details_parts.append(line)
    entry["details"] = " ".join(details_parts) if details_parts else summary
    jobs = listed_jobs(description)
    cases = []
    if how_used:
        cases.append(how_used)
    if summary and summary not in cases:
        cases.append(summary)
    for start in range(0, len(jobs), 3):
        group = jobs[start:start + 3]
        if group:
            cases.append("Named on its page: " + ", ".join(group) + ".")
    for line in extra:
        if line not in cases and line not in description:
            cases.append(line)
        if len(cases) >= 5:
            break
    entry["use_cases"] = (cases or ([summary] if summary else []))[:5]
    entry["build_ideas"] = ideas_for(entry, jobs)
    entry["pairs_with"] = pairs_for(entry, by_topic)
    if readme:
        entry["content_status"] = "full"
    else:
        entry["content_status"] = "partial"


def main() -> None:
    entries = load()
    repos = sorted({entry.get("repo") or "" for entry in entries if entry.get("repo") and "/" in entry.get("repo", "")})
    readmes: dict[str, str | None] = {}
    with ThreadPoolExecutor(max_workers=8) as pool:
        futures = {pool.submit(fetch_readme, repo): repo for repo in repos}
        for future in as_completed(futures):
            repo = futures[future]
            try:
                readmes[repo] = future.result()
            except Exception:
                readmes[repo] = None
            print(f"{'ok' if readmes[repo] else 'miss'} {repo}", flush=True)
    by_topic: dict[str, list[str]] = {}
    for entry in entries:
        for topic in entry.get("topics") or []:
            by_topic.setdefault(topic, []).append(entry["name"])
    full = partial = 0
    out_lines = []
    for entry in entries:
        enrich(entry, readmes.get(entry.get("repo") or ""), by_topic)
        if entry["content_status"] == "full":
            full += 1
        else:
            partial += 1
        out_lines.append(json.dumps(entry, ensure_ascii=False, separators=(", ", ": ")))
    PATH.write_text("\n".join(out_lines) + "\n", encoding="utf-8", newline="\n")
    print(f"full {full} partial {partial}")


if __name__ == "__main__":
    main()
