
@echo off
setlocal EnableExtensions

REM Lingua: build the desktop app in release or debug mode.

REM Show usage information
:Show_Help
if "%~1"=="HELP" (
    echo Usage: Build App (Windows).bat [OPTION]
    echo.
    echo Options:
    echo   --Release, -r, -R    Build the release version
    echo   --Debug, -d, -D      Build the debug version
    echo   --help, -h           Show this help message
    echo.
    echo Examples:
    echo   "Build App (Windows).bat" --Release
    echo   "Build App (Windows).bat" -d
    echo   "Build App (Windows).bat" --help
    exit /b 0
)

REM Default mode
set "Mode=Release"

REM Parse arguments
if not "%~2"=="" (
    echo Error: Only one argument is allowed.
    echo.
    call :Show_Help HELP
    exit /b 1
)

if "%~1"=="" goto Build_App

if /I "%~1"=="--Release" set "Mode=Release" & goto Build_App
if /I "%~1"=="-r" set "Mode=Release" & goto Build_App
if /I "%~1"=="-R" set "Mode=Release" & goto Build_App

if /I "%~1"=="--Debug" set "Mode=Debug" & goto Build_App
if /I "%~1"=="-d" set "Mode=Debug" & goto Build_App
if /I "%~1"=="-D" set "Mode=Debug" & goto Build_App

if /I "%~1"=="--help" call :Show_Help HELP
if /I "%~1"=="-h" call :Show_Help HELP

echo Error: Unknown argument "%~1"
echo.
call :Show_Help HELP
exit /b 1

REM Build the app
:Build_App
echo Building Tauri app in %Mode% mode...

if "%Mode%"=="Release" (
    pnpm exec tauri build
    exit /b %ERRORLEVEL%
)

if "%Mode%"=="Debug" (
    pnpm exec tauri build --debug
    exit /b %ERRORLEVEL%
)

endlocal
