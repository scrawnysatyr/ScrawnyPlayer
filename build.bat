@echo off
setlocal
cd /d "%~dp0"

echo Building ScrawnyPlayer (release)...
cargo build --release
if errorlevel 1 (
    echo Build failed.
    pause
    exit /b 1
)

if not exist "dist" mkdir "dist"
copy /Y "target\release\scrawny-player.exe" "dist\ScrawnyPlayer.exe" >nul
if errorlevel 1 (
    echo Failed to copy executable to dist\ScrawnyPlayer.exe.
    pause
    exit /b 1
)

echo Portable executable ready: %~dp0dist\ScrawnyPlayer.exe
endlocal
