#!/usr/bin/env python3
"""Build trending.json, the lists behind the shelf's Trending on GitHub view.

Eight lists: this week, this month, new this year, and most starred ever,
once for AI and agent tools and once for all of GitHub.

- This week and this month come from github.com/trending, which shows stars
  gained. GitHub has no official feed for that, so the page is read directly.
  If the page stops parsing, yesterday's lists are kept and the file says so.
- New this year and most starred ever come from GitHub's search API.

Nothing here is checked. The app marks every repo that is not on the shelf.

Run:  python3 scripts/build_trending.py trending.json [--previous old.json]
A GITHUB_TOKEN in the environment raises the API limits. None is needed locally.
"""

from __future__ import annotations

import datetime
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

API = "https://api.github.com"
AGENT = "ToolShelf-trending"
TOP = 10
PERIODS = ("week", "month", "year", "ever")

# Topics a repo's owner chose. One of these makes it an AI or agent tool.
AI_TOPICS = ("mcp", "ai-agents", "llm", "claude-code", "agents", "generative-ai", "rag", "ai")
# Words in the name or description that say the same thing.
AI_WORDS = re.compile(
    r"\b(ai|llm|llms|agent|agents|agentic|mcp|gpt|claude|codex|gemini|rag|diffusion|"
    r"prompt|prompts|copilot|openai|anthropic|inference|chatbot)\b",
    re.I,
)

ROW = re.compile(r'<h2 class="h3 lh-condensed">\s*<a[^>]*href="/([^"/]+/[^"/]+)"')
GAINED = re.compile(r"([\d,]+)\s+stars\s+(?:today|this week|this month)")


def parse_trending_page(page: str) -> list[tuple[str, int]]:
    """(owner/name, stars gained) for each repo on a github.com/trending page."""
    rows = []
    for block in page.split('<article class="Box-row">')[1:]:
        name = ROW.search(block)
        gained = GAINED.search(block)
        if name and gained:
            rows.append((name.group(1), int(gained.group(1).replace(",", ""))))
    return rows


def is_ai(row: dict) -> bool:
    if set(row.get("topics", [])) & set(AI_TOPICS):
        return True
    name = row["repo"].split("/")[-1].replace("-", " ").replace("_", " ")
    return bool(AI_WORDS.search(f"{row.get('about', '')} {name}"))


def carry_forward(new: dict, old: dict | None) -> dict:
    """Keep yesterday's list wherever today's came back empty, and say so."""
    new = json.loads(json.dumps(new))  # a copy, so the caller's lists are not changed
    if not old:
        return new
    kept = []
    for scope in ("ai", "all"):
        for period in PERIODS:
            if not new[scope].get(period) and old.get(scope, {}).get(period):
                new[scope][period] = old[scope][period]
                kept.append(period)
    if kept:
        names = {"week": "This week", "month": "This month", "year": "New this year", "ever": "Most starred ever"}
        which = " and ".join(names[p] for p in PERIODS if p in kept)
        new["note"] = f"{which} is from {old.get('updated', 'an earlier day')}. GitHub did not give a new list today."
    return new


def get(url: str, accept: str = "application/vnd.github+json") -> str:
    headers = {"User-Agent": AGENT, "Accept": accept}
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token and url.startswith(API):
        headers["Authorization"] = f"Bearer {token}"
    request = urllib.request.Request(url, headers=headers)
    with urllib.request.urlopen(request, timeout=30) as response:
        return response.read().decode("utf-8")


def row(item: dict, gained: int | None = None) -> dict:
    return {
        "repo": item["full_name"],
        "about": (item.get("description") or "").strip()[:200],
        "stars": item["stargazers_count"],
        "gained": gained,
        "lang": item.get("language") or "",
        "topics": (item.get("topics") or [])[:8],
    }


def search(query: str, count: int = TOP) -> list[dict]:
    time.sleep(2.5)  # the search API allows 30 requests a minute with a token, 10 without
    params = urllib.parse.urlencode({"q": query, "sort": "stars", "order": "desc", "per_page": count})
    try:
        return [row(item) for item in json.loads(get(f"{API}/search/repositories?{params}"))["items"]]
    except (urllib.error.URLError, KeyError, ValueError) as err:
        print(f"search failed for {query!r}: {err}", file=sys.stderr)
        return []


def merged(queries: list[str]) -> list[dict]:
    seen: dict[str, dict] = {}
    for query in queries:
        for item in search(query):
            seen.setdefault(item["repo"].lower(), item)
    return sorted(seen.values(), key=lambda item: -item["stars"])[:TOP]


def trending(since: str) -> list[dict]:
    try:
        page = get(f"https://github.com/trending?since={since}", accept="text/html")
    except urllib.error.URLError as err:
        print(f"trending page ({since}) did not load: {err}", file=sys.stderr)
        return []
    rows = []
    for repo, gained in parse_trending_page(page):
        try:
            rows.append(row(json.loads(get(f"{API}/repos/{repo}")), gained))
        except (urllib.error.URLError, KeyError, ValueError) as err:
            print(f"skipped {repo}: {err}", file=sys.stderr)
    if not rows:
        print(f"trending page ({since}) gave no repos; GitHub may have changed it", file=sys.stderr)
    return sorted(rows, key=lambda item: -(item["gained"] or 0))


def build(today: datetime.date) -> dict:
    week, month = trending("weekly"), trending("monthly")
    start = f"{today.year}-01-01"
    return {
        "updated": f"{today:%b} {today.day}, {today.year}",
        "ai": {
            "week": [item for item in week if is_ai(item)][:TOP],
            "month": [item for item in month if is_ai(item)][:TOP],
            "year": merged([f"topic:{topic} created:>={start}" for topic in AI_TOPICS]),
            "ever": merged([f"topic:{topic}" for topic in AI_TOPICS]),
        },
        "all": {
            "week": week[:TOP],
            "month": month[:TOP],
            "year": search(f"created:>={start}"),
            "ever": search("stars:>100000"),
        },
    }


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit("usage: build_trending.py OUT.json [--previous OLD.json]")
    out = sys.argv[1]
    old = None
    if "--previous" in sys.argv:
        try:
            with open(sys.argv[sys.argv.index("--previous") + 1], encoding="utf-8") as handle:
                old = json.load(handle)
        except (OSError, ValueError, IndexError):
            old = None
    data = carry_forward(build(datetime.date.today()), old)
    total = sum(len(data[scope][period]) for scope in ("ai", "all") for period in PERIODS)
    if not total:
        sys.exit("every list came back empty; nothing written")
    with open(out, "w", encoding="utf-8", newline="\n") as handle:
        json.dump(data, handle, ensure_ascii=False, indent=1)
        handle.write("\n")
    for scope in ("ai", "all"):
        for period in PERIODS:
            rows = data[scope][period]
            print(f"{scope:3} {period:5} {len(rows):2} repos  top: {rows[0]['repo'] if rows else '-'}")
    if data.get("note"):
        print("note:", data["note"])


if __name__ == "__main__":
    main()
