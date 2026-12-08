@echo off
setlocal
cd /d "%~dp0"
rem Port 8790 on purpose. 8765 belongs to Winston on this PC.
set PORT=8790

where py >nul 2>&1
if %ERRORLEVEL%==0 (
  set "PY=py -3"
) else (
  where python >nul 2>&1
  if %ERRORLEVEL%==0 (
    set "PY=python"
  )
)

if not defined PY (
  echo Python was not found, so the shelf did not start.
  echo Install Python from https://www.python.org/downloads/ and run this file again.
  echo Do not switch this to port 8765. That one belongs to Winston.
  pause
  exit /b 1
)

%PY% -c "import socket; s=socket.socket(); s.settimeout(0.4); r=s.connect_ex(('127.0.0.1', %PORT%)); s.close(); raise SystemExit(0 if r==0 else 1)"
if %ERRORLEVEL%==0 (
  echo Port %PORT% is already taken, so the shelf did not start.
  echo Something else on this computer is using it. Close that program, then double-click this file again.
  echo Do not switch this to port 8765. That one belongs to Winston.
  pause
  exit /b 1
)

echo Open http://localhost:%PORT%/viewer/
echo Leave this window open. Close it when you are done with the shelf.
%PY% -m http.server %PORT%
if errorlevel 1 (
  echo.
  echo Port %PORT% is already taken, so the shelf did not start.
  echo Something else on this computer is using it. Close that program, then double-click this file again.
  echo Do not switch this to port 8765. That one belongs to Winston.
  pause
  exit /b 1
)
