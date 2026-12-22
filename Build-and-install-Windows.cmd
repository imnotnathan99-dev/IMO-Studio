@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>&1 || goto requirements
set CARGO_PROFILE_RELEASE_LTO=false
set CARGO_PROFILE_RELEASE_CODEGEN_UNITS=32
set CARGO_PROFILE_RELEASE_OPT_LEVEL=2
set CARGO_BUILD_JOBS=3
set CARGO_TARGET_DIR=%CD%\target
echo Building IMO Studio from source. This needs internet and may take a while.
cargo build --release --locked -p rustudio --bin rustudio
if errorlevel 1 goto failed
set "BUNDLE=%CD%\dist\rustudio-windows-x64"
if not exist "%BUNDLE%" mkdir "%BUNDLE%"
for %%F in (target\release\rustudio.exe api-dump.json README.md LICENSE CREDITS.md IMO-STUDIO.md tools\windows\install.ps1 tools\windows\install.cmd tools\windows\uninstall.cmd) do (
  copy /Y "%%F" "%BUNDLE%\" >nul
  if errorlevel 1 goto failed
)
xcopy plugins "%BUNDLE%\plugins\" /E /I /Y /Q
if errorlevel 1 goto failed
call "%BUNDLE%\install.cmd"
exit /b %errorlevel%
:requirements
echo Install stable Rust from https://rustup.rs and Visual Studio C++ Build Tools with the Windows SDK.
echo Open this file again after installation.
pause
exit /b 1
:failed
echo Build failed. Check the messages above and the prerequisites in README.md.
pause
exit /b 1
