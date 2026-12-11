#!/usr/bin/env python3
"""A dropped connection is retried before a link is called broken. A real HTTP answer is not."""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
sys.dont_write_bytecode = True

import check_links as links  # noqa: E402


def main() -> None:
    failures: list[str] = []
    links.RETRY_PAUSES = (0, 0)

    calls = []

    def flaky(url, headers=None):
        calls.append(url)
        return (0, url, "EOF occurred in violation of protocol") if len(calls) < 3 else (200, url, "ok")

    links.fetch_once = flaky
    if links.fetch("https://example.com")[0] != 200 or len(calls) != 3:
        failures.append(f"a connection that drops twice then answers must pass on the third try (calls={len(calls)})")

    calls.clear()
    links.fetch_once = lambda url, headers=None: (calls.append(url), (0, url, "no route"))[1]
    if links.fetch("https://example.com")[0] != 0 or len(calls) != 3:
        failures.append(f"a site that never answers is reported after three tries (calls={len(calls)})")

    calls.clear()
    links.fetch_once = lambda url, headers=None: (calls.append(url), (404, url, "gone"))[1]
    if links.fetch("https://example.com")[0] != 404 or len(calls) != 1:
        failures.append(f"a 404 is a real answer and must not be retried (calls={len(calls)})")

    if failures:
        print("FAILED")
        print("\n".join(failures))
        sys.exit(1)
    print("links retry ok")


if __name__ == "__main__":
    main()
