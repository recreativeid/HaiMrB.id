@echo off
title HAI Mr B.id Server - PT. Haji Abdullah Iman Cirebon (Golang + Vue 3)
echo ====================================================
echo   HAI Mr B.id - MEDIA MULTIPLATFORM HAI MR B NEWS
echo   PT. Haji Abdullah Iman Cirebon (PT HAI Cirebon)
echo   Aktual * Terpercaya * Berbudaya * Multiplatform
echo ====================================================
echo.
echo Menjalankan server di http://localhost:8080 ...
echo Login Admin: http://localhost:8080/admin/login
echo.
cd /d "%~dp0backend"
if exist "haimrb-server.exe" (
  haimrb-server.exe
) else (
  "C:\Program Files\Go\bin\go.exe" run .
)
pause
