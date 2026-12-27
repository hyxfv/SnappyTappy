@echo off
setlocal
cd /d "%~dp0"
echo [1/4] Creating dist folders...
if not exist "dist\portable" mkdir "dist\portable"
if not exist "dist\installer_bin" mkdir "dist\installer_bin"
if not exist "dist\installer" mkdir "dist\installer"

echo [2/4] Building Portable version (with embedded icon)...
cargo build --release --features portable
if errorlevel 1 goto :error
copy /Y "target\release\snappytappy.exe" "dist\portable\snappytappy.exe" >nul
copy /Y "portable_template\config.toml" "dist\portable\config.toml" >nul
copy /Y "portable_template\portable.flag" "dist\portable\portable.flag" >nul
powershell -NoProfile -Command "Compress-Archive -Path 'dist\portable\*' -DestinationPath 'dist\SnappyTappy-Portable-0.1.0.zip' -Force"

echo [3/4] Building Installer binary (with embedded icon)...
cargo build --release
if errorlevel 1 goto :error
copy /Y "target\release\snappytappy.exe" "dist\installer_bin\snappytappy.exe" >nul

echo [4/4] Compiling Inno Setup Installer...
set "ISCC="
where iscc >nul 2>nul && set "ISCC=iscc"
if "%ISCC%"=="" if exist "%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles(x86)%\Inno Setup 6\ISCC.exe"
if "%ISCC%"=="" if exist "%ProgramFiles%\Inno Setup 6\ISCC.exe" set "ISCC=%ProgramFiles%\Inno Setup 6\ISCC.exe"
if not "%ISCC%"=="" (
    "%ISCC%" "installer\snappytappy.iss"
    if errorlevel 1 goto :error
    echo Done! Created:
    echo   - dist\SnappyTappy-Portable-0.1.0.zip
    echo   - dist\installer\SnappyTappy-Setup-0.1.0.exe
) else (
    echo Portable ZIP built at dist\SnappyTappy-Portable-0.1.0.zip
    echo Inno Setup 6 not found. Install Inno Setup 6 and re-run build_all.bat to generate SnappyTappy-Setup-0.1.0.exe.
)
pause
exit /b 0
:error
echo Build failed.
pause
exit /b 1
