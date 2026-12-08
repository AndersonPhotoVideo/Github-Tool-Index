#!/bin/sh
# Start a tiny server so the shelf can read tools.jsonl.
# Port 8790 on purpose. 8765 belongs to Winston on Tyler's PC.
cd "$(dirname "$0")"
PORT=8790

python3 -c "import socket; s=socket.socket(); s.settimeout(0.4); r=s.connect_ex(('127.0.0.1', $PORT)); s.close(); raise SystemExit(0 if r==0 else 1)"
if [ "$?" -eq 0 ]; then
  echo "Port $PORT is already taken, so the shelf did not start."
  echo "Something else on this computer is using it. Close that program, then run this again."
  echo "Do not switch this to port 8765. That one belongs to Winston."
  exit 1
fi

echo "Open http://localhost:$PORT/viewer/"
echo "Press Ctrl-C to stop."
python3 -m http.server "$PORT"
status=$?
if [ "$status" -ne 0 ]; then
  echo "Port $PORT is already taken, so the shelf did not start."
  echo "Something else on this computer is using it. Close that program, then run this again."
  echo "Do not switch this to port 8765. That one belongs to Winston."
  exit "$status"
fi
