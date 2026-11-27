@echo off
cd /d "%~dp0"
where py >nul 2>nul
if errorlevel 1 goto usepython
py -3 study.py --open
goto finished
:usepython
python study.py --open
:finished
if errorlevel 1 pause
