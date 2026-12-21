@echo off
chcp 65001 >nul
setlocal
cd /d "%~dp0"
set "PYTHONUTF8=1"
where python >nul 2>nul
if not errorlevel 1 (
    python tools\serve.py --open
) else (
    where py >nul 2>nul
    if errorlevel 1 (
        echo 未找到 Python 3，请先安装 Python，或运行：python tools\serve.py --open
        pause
        exit /b 1
    )
    py -3 tools\serve.py --open
)
if errorlevel 1 pause
endlocal
