@echo off
title Put the billboards in
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0billboards.ps1"
echo.
pause
