@echo off
setlocal
echo HeavenlyBound local preview: http://127.0.0.1:8765/
echo Open that address in your browser. Press Ctrl+C here to stop the server.
python -m http.server 8765 --bind 127.0.0.1 --directory "%~dp0dist"
if errorlevel 1 pause
