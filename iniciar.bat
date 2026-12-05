@echo off
cd /d "%~dp0"
cargo run -p burusa_hub
if errorlevel 1 pause
