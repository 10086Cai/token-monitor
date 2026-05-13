$ErrorActionPreference = "Stop"

$vsVars = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvarsall.bat"
$nodeDir = "$env:USERPROFILE\.workbuddy\binaries\node\versions\22.12.0"
$cargoBin = "$env:USERPROFILE\.cargo\bin"
$projectDir = "G:\workbuddy\dev\token-monitor"

# Kill any existing process using port 1420 to avoid "Port already in use" error
$portListeners = netstat -ano | Select-String ":1420.*LISTENING"
foreach ($line in $portListeners) {
    if ($line -match '\s+(\d+)\s*$') {
        $pid = $Matches[1]
        Stop-Process -Id $pid -Force -ErrorAction SilentlyContinue
        Write-Host "Killed leftover process on port 1420 (PID: $pid)" -ForegroundColor Yellow
    }
}

# Set MSVC environment via cmd
cmd /c "`"$vsVars`" x64 >nul 2>&1 && set" | ForEach-Object {
    if ($_ -match "^(.+?)=(.*)$") {
        [System.Environment]::SetEnvironmentVariable($matches[1], $matches[2], "Process")
    }
}

$env:PATH = "$nodeDir;$nodeDir\node_modules\.bin;$cargoBin;$env:PATH"

Write-Host "Starting TokenMonitor..." -ForegroundColor Cyan
Set-Location $projectDir
& "$nodeDir\npx.cmd" tauri dev
