#!/usr/bin/env python3
"""The trending job reads GitHub's page correctly and sorts repos into lists."""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
sys.dont_write_bytecode = True

import build_trending as job  # noqa: E402


def main() -> None:
    failures: list[str] = []

    page = (ROOT / "tests" / "fixtures" / "trending_page.html").read_text(encoding="utf-8")
    rows = job.parse_trending_page(page)
    if len(rows) != 3:
        failures.append(f"expected 3 repos from the saved page, got {len(rows)}")
    for repo, gained in rows:
        if repo.count("/") != 1 or " " in repo:
            failures.append(f"{repo!r} is not owner/name")
        if not isinstance(gained, int) or gained <= 0:
            failures.append(f"{repo} has no stars-gained number: {gained!r}")

    if job.parse_trending_page("<html>GitHub changed this page</html>") != []:
        failures.append("a page with no repos must give an empty list, not an error")

    agent = {"repo": "acme/helper", "about": "A coding agent for Claude", "topics": []}
    tagged = {"repo": "acme/thing", "about": "Does a thing", "topics": ["mcp"]}
    plain = {"repo": "acme/css-reset", "about": "A tiny CSS reset", "topics": ["css"]}
    if not job.is_ai(agent) or not job.is_ai(tagged):
        failures.append("an agent tool or an mcp-tagged repo must count as AI")
    if job.is_ai(plain):
        failures.append("a CSS reset must not count as AI")

    old = {"updated": "Dec 9, 2026", "ai": {"week": [agent], "month": [], "year": [], "ever": []},
           "all": {"week": [agent, plain], "month": [], "year": [], "ever": []}}
    new = {"updated": "Dec 10, 2026", "ai": {"week": [], "month": [], "year": [tagged], "ever": []},
           "all": {"week": [], "month": [], "year": [tagged], "ever": []}}
    kept = job.carry_forward(new, old)
    if kept["all"]["week"] != [agent, plain] or kept["ai"]["week"] != [agent]:
        failures.append("when GitHub's page gives nothing, yesterday's week list must be kept")
    if "Dec 9, 2026" not in kept.get("note", ""):
        failures.append("a kept list must say which day it is from")
    if job.carry_forward(new, None).get("note"):
        failures.append("with no earlier file there is nothing to keep and no note")

    if failures:
        print("FAILED")
        print("\n".join(failures))
        sys.exit(1)
    print("trending ok: page parser, AI filter, carry-forward")


if __name__ == "__main__":
    main()
