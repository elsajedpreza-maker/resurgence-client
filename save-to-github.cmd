@echo off
rem Usage: save-to-github.cmd "what changed"
set MSG=%~1
if "%MSG%"=="" set MSG=Update
git add -A
git commit -m "%MSG%"
git push
