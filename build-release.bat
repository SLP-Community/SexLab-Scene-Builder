@echo off
rem Double-click to build the Windows release artifacts (needs Git for Windows and Rust).
rem Runs build-release.sh in Git Bash inside this window and keeps it open at the end.
cd /d "%~dp0"
set "BASH=%ProgramFiles%\Git\bin\bash.exe"
if not exist "%BASH%" set "BASH=bash"
"%BASH%" ./build-release.sh %*
echo.
pause
