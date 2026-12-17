@echo off
rem Portable package: the diagnostics script is embedded in xiyu.exe.
start "" "%~dp0xiyu.exe" --collect-diagnostics
