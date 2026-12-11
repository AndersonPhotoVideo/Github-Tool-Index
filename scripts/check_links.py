#!/usr/bin/env python3
"""Flag shelf links that were renamed, moved, archived, or deleted.

Reads tools.jsonl. GitHub repos are checked with the GitHub API. Other
http(s) links are fetched. A problem fails the run unless the entry's note
already says the repo is archived, deleted, or gone.

Usage:
  python3 scripts/check_links.py

GITHUB_TOKEN or GH_TOKEN is optional. It raises the rate limit. Without a
token the script still checks public repos until the anonymous limit.
"""

from __future__ import annotations

import json
import os
import ssl
import sys
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TIMEOUT = 20
UA = "ToolShelfLinkCheck"
RETRY_PAUSES = (3, 8)


def token() -> str:
    for key in ("GITHUB_TOKEN", "GH_TOKEN"):
        value = os.environ.get(key, "").strip()
        if value:
            return value
    return ""


def fetch_once(url: str, headers: dict[str, str] | None = None) -> tuple[int, str, str]:
    req_headers = {"User-Agent": UA}
    if headers:
        req_headers.update(headers)
    request = urllib.request.Request(url, headers=req_headers)
    try:
        with urllib.request.urlopen(request, timeout=TIMEOUT, context=ssl.create_default_context()) as response:
            final = response.geturl()
            body = response.read(200_000).decode("utf-8", "replace")
            return response.status, final, body
    except urllib.error.HTTPError as err:
        body = err.read(80_000).decode("utf-8", "replace")
        return err.code, url, body
    except Exception as err:  # noqa: BLE001 - the report names the failure
        return 0, url, str(err)


def fetch(url: str, headers: dict[str, str] | None = None) -> tuple[int, str, str]:
    """Fetch a page. A dropped connection (status 0) is tried again after a
    pause, because one bad handshake does not mean the link is dead. Any HTTP
    answer, including 404, is final."""
    result = fetch_once(url, headers)
    for pause in RETRY_PAUSES:
        if result[0] != 0:
            break
        time.sleep(pause)
        result = fetch_once(url, headers)
    return result


def github(repo: str, auth: str) -> dict:
    headers = {"Accept": "application/vnd.github+json", "User-Agent": UA}
    if auth:
        headers["Authorization"] = f"Bearer {auth}"
    status, _final, body = fetch(f"https://api.github.com/repos/{repo}", headers)
    if status == 200:
        data = json.loads(body)
        return {
            "status": 200,
            "full_name": data.get("full_name") or "",
            "archived": bool(data.get("archived")),
            "description": data.get("description") or "",
            "error": "",
        }
    if status == 404:
        return {"status": 404, "full_name": "", "archived": False, "description": "", "error": "404"}
    return {"status": status, "full_name": "", "archived": False, "description": "", "error": body[:180]}


def host_of(url: str) -> str:
    rest = url.split("://", 1)[-1]
    return rest.split("/", 1)[0].lower().removeprefix("www.")


def acknowledged(note: str, *needles: str) -> bool:
    text = note.lower()
    return any(needle in text for needle in needles)


def check_entry(entry: dict, auth: str) -> list[str]:
    name = entry.get("name") or "(unnamed)"
    note = entry.get("note") or ""
    problems: list[str] = []
    repo = entry.get("repo") or ""
    if isinstance(repo, str) and repo.count("/") == 1 and " " not in repo and ".." not in repo:
        info = github(repo, auth)
        if info["status"] == 404:
            if not acknowledged(note, "deleted", "gone", "404", "no longer", "not on github"):
                problems.append(f"{name}: GitHub repo {repo} is 404")
        elif info["status"] != 200:
            problems.append(f"{name}: GitHub repo {repo} could not be checked ({info['status']} {info['error']})")
        else:
            full = info["full_name"]
            if full and full.lower() != repo.lower():
                problems.append(f"{name}: {repo} moved to {full}")
            if info["archived"] and not acknowledged(note, "archived"):
                problems.append(f"{name}: {full or repo} is archived and the note does not say so")
            description = info["description"]
            marker = "has moved to "
            if marker in description.lower():
                moved = description[description.lower().index(marker) + len(marker) :].strip(" .")
                moved = moved.split()[0] if moved else ""
                if "/" in moved and moved.lower() != repo.lower() and moved.lower() != (full or "").lower():
                    problems.append(f"{name}: repo description says it moved to {moved}")
    link = entry.get("link") or ""
    if isinstance(link, str) and link.startswith(("http://", "https://")):
        status, final, body = fetch(link)
        if status in (404, 410):
            problems.append(f"{name}: link {link} returned {status}")
        elif status == 0:
            problems.append(f"{name}: link {link} could not be fetched ({body})")
        elif status >= 400 and status not in (401, 403, 429):
            problems.append(f"{name}: link {link} returned {status}")
        elif status and host_of(final) != host_of(link) and not acknowledged(note, host_of(final)):
            problems.append(f"{name}: {link} redirects to {final}")
    return problems


def main() -> None:
    entries = []
    for line in (ROOT / "tools.jsonl").read_text(encoding="utf-8").splitlines():
        if line.strip():
            entries.append(json.loads(line))
    auth = token()
    problems: list[str] = []
    with ThreadPoolExecutor(max_workers=6) as pool:
        futures = [pool.submit(check_entry, entry, auth) for entry in entries]
        for future in as_completed(futures):
            problems.extend(future.result())
    problems.sort()
    print(f"checked {len(entries)} entries")
    if problems:
        print(f"{len(problems)} link problem(s):")
        print("\n".join(problems))
        sys.exit(1)
    print("links ok")


if __name__ == "__main__":
    main()
