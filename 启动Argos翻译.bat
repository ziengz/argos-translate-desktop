@echo off
cd /d "%~dp0"
set "PYTHONPATH=%~dp0;%PYTHONPATH%"
if not exist "%~dp0env\Scripts\pythonw.exe" (
    echo Virtual environment not found: env\Scripts\pythonw.exe
    echo Please configure the environment first, see README.
    pause
    exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-CimInstance Win32_Process | Where-Object { $_.ProcessId -ne $PID -and $_.Name -notmatch '^(powershell|pwsh|cmd)\.exe$' -and ($_.Name -eq 'argos_mouse_hook.exe' -or $_.CommandLine -match 'argos-translate-gui') } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }"
start "" "%~dp0env\Scripts\pythonw.exe" "%~dp0env\Scripts\argos-translate-gui"
exit /b 0
