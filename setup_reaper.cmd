@echo off
setlocal
cd /d "%~dp0"

where py >nul 2>&1
if not errorlevel 1 goto :use_py

where python >nul 2>&1
if not errorlevel 1 goto :use_python

echo ERROR: Python 3.10+ was not found on PATH.
echo Install Python from https://www.python.org/downloads/ (check "Add python.exe to PATH") and re-run.
set "RC=1"
goto :done

:use_py
py -3 setup_reaper.py %*
set "RC=%errorlevel%"
goto :done

:use_python
python setup_reaper.py %*
set "RC=%errorlevel%"

:done
if "%~1"=="" pause
exit /b %RC%
