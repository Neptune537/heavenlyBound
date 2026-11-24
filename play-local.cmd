@echo off
setlocal
echo HeavenlyBound local preview: http://127.0.0.1:8765/
echo Open that address in your browser. Press Ctrl+C here to stop the server.
cargo run --manifest-path "%~dp0Cargo.toml" -p lemuria_server --bin lemuria_server
if errorlevel 1 pause
