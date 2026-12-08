@echo off
title HAI Mr B.id - Portal Berita Multiplatform (Rust Server)
echo ====================================================================
echo   HAI Mr B.id - PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)
echo   Starting Pure Rust Portal Server (WASM + Axum) on port 8080...
echo ====================================================================
setlocal
set PORT=8080
if exist "%USERPROFILE%\.devtools\w64devkit\bin" set "PATH=%USERPROFILE%\.devtools\w64devkit\bin;%USERPROFILE%\.cargo\bin;%PATH%"

if exist "target\release\haimrb-server.exe" (
    "target\release\haimrb-server.exe"
) else (
    cargo run --release -p haimrb-server
)
pause
