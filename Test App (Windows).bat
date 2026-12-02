@echo off
setlocal EnableExtensions

REM Lingua: run the unit tests, optionally watching for changes.

REM Show usage information
:Show_Help
if "%~1"=="HELP" (
    echo Usage: Test App (Windows).bat [OPTION]
    echo.
    echo Options:
    echo   --Watch, -w    Run the unit tests and rerun them when files change
    echo   --help, -h     Show this help message
    echo.
    echo Examples:
    echo   "Test App (Windows).bat"
    echo   "Test App (Windows).bat" --Watch
    echo   "Test App (Windows).bat" --help
    exit /b 0
)

REM Default mode
set "Mode=Run"

REM Parse arguments
if not "%~2"=="" (
    echo Error: Only one argument is allowed.
    echo.
    call :Show_Help HELP
    exit /b 1
)

if "%~1"=="" goto Run_Tests

if /I "%~1"=="--Watch" set "Mode=Watch" & goto Run_Tests
if /I "%~1"=="-w" set "Mode=Watch" & goto Run_Tests

if /I "%~1"=="--help" call :Show_Help HELP
if /I "%~1"=="-h" call :Show_Help HELP

echo Error: Unknown argument "%~1"
echo.
call :Show_Help HELP
exit /b 1

REM Run the unit tests
:Run_Tests
if "%Mode%"=="Watch" (
    echo Running unit tests in WATCH mode...
    call pnpm run test:watch
    exit /b %ERRORLEVEL%
)

echo Running unit tests...
call pnpm test
exit /b %ERRORLEVEL%
