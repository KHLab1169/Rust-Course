@echo off
rem Double-click this file to start the course on Windows.
rem It runs start.py from the folder this file is in (%~dp0), so the course works wherever it was unzipped.

cd /d "%~dp0" || goto :no_folder
if not exist "start.py" goto :no_start

rem "py" is the Python launcher from python.org; "python" covers the Microsoft Store version.
where py >nul 2>nul && (py start.py %* & goto :done)
where python >nul 2>nul && (python start.py %* & goto :done)
echo Python 3 isn't installed. Get it from https://www.python.org/downloads/
pause
exit /b 1

:no_folder
echo Couldn't open the folder this file is in.
pause
exit /b 1

:no_start
echo start.py isn't next to this file. Keep the course folder together.
pause
exit /b 1

:done
if errorlevel 1 pause
