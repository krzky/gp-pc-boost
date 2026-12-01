@echo off
if exist "%~dp0gp-pc-boost-ui.exe" (
    start "" "%~dp0gp-pc-boost-ui.exe" %*
    exit /b 0
)
if exist "%~dp0target\release\gp-pc-boost-ui.exe" (
    start "" "%~dp0target\release\gp-pc-boost-ui.exe" %*
    exit /b 0
)
if exist "%LOCALAPPDATA%\gp-pc-boost\bin\gp-pc-boost-ui.exe" (
    start "" "%LOCALAPPDATA%\gp-pc-boost\bin\gp-pc-boost-ui.exe" %*
    exit /b 0
)
echo gp-pc-boost-ui.exe not found. Run Install-Taskbar.bat or cargo build --release first.
pause
