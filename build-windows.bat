@echo off
setlocal
cd /d "%~dp0"

rem Usage: build-windows.bat [output-name.exe]
set "OUTPUT=%~1"
if "%OUTPUT%"=="" set "OUTPUT=KarinaWidget.exe"

where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust/Cargo was not found in PATH.
  echo Install Rust from https://rustup.rs/ and run this file again.
  pause
  exit /b 1
)

cargo build --release
if errorlevel 1 (
  echo.
  echo Build failed.
  echo With the default MSVC toolchain, install Visual Studio Build Tools
  echo and select "Desktop development with C++", then run this file again.
  pause
  exit /b 1
)

copy /y "target\release\karinawidget.exe" "%OUTPUT%" >nul
if errorlevel 1 (
  echo Could not copy target\release\karinawidget.exe to %OUTPUT%.
  pause
  exit /b 1
)

echo Done: %OUTPUT%
echo Run it by double-clicking the file. Alt+K hides/shows it.
pause
