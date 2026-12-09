@echo off
rem Double-click this. It turns the Tool Shelf router on. You do not type a port.
cd /d "%~dp0"
if not exist "ToolShelfRouter.exe" (
  echo ToolShelfRouter.exe is not in this folder yet.
  echo Download it from the same build as ToolShelf.exe.
  pause
  exit /b 1
)
start "Tool Shelf Router" "%~dp0ToolShelfRouter.exe" --http
echo Router: ON
echo Agents can use http://127.0.0.1:8792/mcp
echo Or point a desktop client at ToolShelfRouter.exe with no arguments.
pause
