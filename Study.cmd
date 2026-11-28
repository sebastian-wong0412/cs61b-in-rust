@echo off
cd /d "%~dp0"
where py >nul 2>nul
if errorlevel 1 goto usepython
py -3 study.py --background --open
goto finished
:usepython
python study.py --background --open
:finished
if errorlevel 1 pause
