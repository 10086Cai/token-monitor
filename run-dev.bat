@echo off
cd /d G:\workbuddy\dev\token-monitor
set "PATH=%USERPROFILE%\.workbuddy\binaries\node\versions\22.12.0;%PATH%"

:: Kill any existing process using port 1420 to avoid "Port already in use" error
for /f "tokens=5" %%a in ('netstat -ano ^| findstr ":1420" ^| findstr "LISTENING"') do (
    taskkill /F /PID %%a >nul 2>&1
)

npx tauri dev
pause