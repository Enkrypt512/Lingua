
@echo off
setlocal EnableExtensions

REM Lingua: run the desktop app in development or release mode.

REM Show usage information
:Show_Help
if "%~1"=="HELP" (
    echo Usage: Run App (Windows).bat [OPTION]
    echo.
    echo Options:
    echo   --Release, -r, -R    Run the app in release mode
    echo   --Dev, -d, -D        Run the app in development mode
    echo   --help, -h           Show this help message
    echo.
    echo Examples:
    echo   "Run App (Windows).bat" --Release
    echo   "Run App (Windows).bat" -d
    echo   "Run App (Windows).bat" --help
    exit /b 0
)

REM Default mode
set "Mode=Dev"

REM Parse arguments
if not "%~2"=="" (
    echo Error: Only one argument is allowed.
    echo.
    call :Show_Help HELP
    exit /b 1
)

if "%~1"=="" goto Run_App

if /I "%~1"=="--Release" set "Mode=Release" & goto Run_App
if /I "%~1"=="-r" set "Mode=Release" & goto Run_App
if /I "%~1"=="-R" set "Mode=Release" & goto Run_App

if /I "%~1"=="--Dev" set "Mode=Dev" & goto Run_App
if /I "%~1"=="-d" set "Mode=Dev" & goto Run_App
if /I "%~1"=="-D" set "Mode=Dev" & goto Run_App

if /I "%~1"=="--help" call :Show_Help HELP
if /I "%~1"=="-h" call :Show_Help HELP

echo Error: Unknown argument "%~1"
echo.
call :Show_Help HELP
exit /b 1

REM Run the app
:Run_App
if "%Mode%"=="Release" (
    echo Starting Tauri in RELEASE mode...
    pnpm exec tauri build
    exit /b %ERRORLEVEL%
)

if "%Mode%"=="Dev" (
    echo Starting Tauri in DEVELOPMENT mode...
    pnpm exec tauri dev
    exit /b %ERRORLEVEL%
)

endlocal
