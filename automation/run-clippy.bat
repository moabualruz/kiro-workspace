@echo off
cd /d "%~dp0"
cargo clippy --all-targets -- -D warnings 2>&1 > clippy-output-current.txt
type clippy-output-current.txt
