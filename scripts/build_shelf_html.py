#!/usr/bin/env python3
"""Build Tool Shelf.html, one file anyone can double-click.

The page inlines the CSS, the scripts, the fonts, and tools.jsonl.
It does not fetch local files and it does not use ES module imports,
because Chrome and Edge block both of those from file:// paths
(including paths with spaces, such as C:\\Users\\First Last\\...).

Run with no arguments to write the file.
Run with --check to fail when the file is missing or out of date.
Line endings in tools.jsonl may be LF or CRLF.
"""

from __future__ import annotations

import base64
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "Tool Shelf.html"
DESIGN = ROOT / "design"
VIEWER = ROOT / "viewer"


def read_text(path: Path) -> str:
    raw = path.read_bytes().replace(b"\r\n", b"\n").replace(b"\r", b"\n")
    return raw.decode("utf-8-sig")


def load_entries() -> list[dict]:
    entries = []
    for line in read_text(ROOT / "tools.jsonl").split("\n"):
        line = line.strip()
        if line:
            entries.append(json.loads(line))
    if not entries:
        raise SystemExit("tools.jsonl has no entries")
    return entries


def js_json(value) -> str:
    raw = json.dumps(value, ensure_ascii=False, separators=(",", ":"))
    return (
        raw.replace("<", "\\u003c")
        .replace("\u2028", "\\u2028")
        .replace("\u2029", "\\u2029")
    )


def embed_fonts(css: str) -> str:
    def replace(match: re.Match) -> str:
        rel = match.group(1)
        font = (DESIGN / rel).resolve()
        if not font.is_file():
            raise SystemExit(f"missing font {font}")
        encoded = base64.b64encode(font.read_bytes()).decode("ascii")
        return f'url("data:font/woff2;base64,{encoded}")'

    return re.sub(r'url\("([^"]+\.woff2)"\)', replace, css)


def strip_module(source: str) -> str:
    lines = []
    for line in source.split("\n"):
        stripped = line.lstrip()
        if stripped.startswith("import "):
            continue
        line = line.replace("export const ", "const ")
        line = line.replace("export function ", "function ")
        line = line.replace("export async function ", "async function ")
        lines.append(line)
    return "\n".join(lines).strip() + "\n"


def css_bundle() -> str:
    parts = [
        embed_fonts(read_text(DESIGN / "tokens.css")),
        read_text(DESIGN / "components.css"),
        read_text(VIEWER / "page.css"),
    ]
    return "\n".join(parts)


def js_bundle() -> str:
    parts = [
        strip_module(read_text(VIEWER / "filter.js")),
        strip_module(read_text(VIEWER / "vector.js")),
        strip_module(read_text(VIEWER / "app.js")),
    ]
    script = "\n".join(parts)
    if "import " in script or "export " in script:
        raise SystemExit("bundled script still has an import or export")
    return script


def page_body() -> str:
    html = read_text(VIEWER / "index.html")
    html = re.sub(r"\s*<link rel=\"stylesheet\"[^>]*>", "", html)
    html = html.replace('href="../tools.jsonl"', 'href="tools.jsonl"')
    html = html.replace('href="../design/DESIGN.md"', 'href="design/DESIGN.md"')
    html = re.sub(
        r'\s*<script type="module" src="app.js"></script>',
        "\n    <!-- scripts are inserted by the build -->",
        html,
    )
    start = html.find("<body>")
    end = html.find("</body>")
    if start < 0 or end < 0:
        raise SystemExit("viewer/index.html has no body")
    return html[start + len("<body>") : end].strip()


def render() -> str:
    entries = load_entries()
    topics = json.loads(read_text(DESIGN / "topics.json"))
    style = css_bundle()
    script = js_bundle()
    body = page_body()
    data = (
        "<script>\n"
        f"window.SHELF_TOPICS = {js_json(topics)};\n"
        f"window.SHELF_ENTRIES = {js_json(entries)};\n"
        "</script>\n"
        "<script>\n"
        f"{script}"
        "</script>\n"
    )
    return (
        "<!DOCTYPE html>\n"
        '<html lang="en">\n'
        "<head>\n"
        '  <meta charset="utf-8">\n'
        '  <meta name="viewport" content="width=device-width, initial-scale=1">\n'
        '  <meta name="theme-color" content="#e4dcd0">\n'
        "  <title>Tool shelf</title>\n"
        "  <style>\n"
        f"{style}\n"
        "  </style>\n"
        "</head>\n"
        "<body>\n"
        f"{body}\n"
        f"{data}"
        "</body>\n"
        "</html>\n"
    )


def main() -> None:
    html = render()
    check = "--check" in sys.argv
    if check:
        if not OUT.is_file():
            raise SystemExit("Tool Shelf.html is missing. Run: python3 scripts/build_shelf_html.py")
        current = read_text(OUT)
        if current != html:
            raise SystemExit(
                "Tool Shelf.html is out of date. Run: python3 scripts/build_shelf_html.py"
            )
        print(f"ok {OUT.name} matches tools.jsonl")
        return
    OUT.write_bytes(html.encode("utf-8"))
    print(f"wrote {OUT} ({len(html)} bytes)")


if __name__ == "__main__":
    main()
