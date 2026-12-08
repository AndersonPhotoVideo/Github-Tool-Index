#!/bin/sh
# Start a tiny server so the shelf can read tools.jsonl.
cd "$(dirname "$0")"
echo "Open http://localhost:8765/viewer/"
echo "Press Ctrl-C to stop."
exec python3 -m http.server 8765
