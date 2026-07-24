@echo off
setlocal EnableExtensions

set "SCRIPT_DIR=%~dp0"
for %%I in ("%SCRIPT_DIR%..\..\..") do set "REPO_ROOT=%%~fI"

set "DIST_DIR=%REPO_ROOT%\dist\typst-ffi"
set "INCLUDE_DIR=%DIST_DIR%\inc\typst_ffi"
set "LIB_DIR=%DIST_DIR%\libs"
set "LIB_SOURCE_DIR=%REPO_ROOT%\target\release-ffi"

where cargo >nul 2>nul
if errorlevel 1 (
    echo cargo not found in PATH 1>&2
    exit /b 1
)

if not exist "%INCLUDE_DIR%" mkdir "%INCLUDE_DIR%"
if not exist "%LIB_DIR%" mkdir "%LIB_DIR%"

cargo build --manifest-path "%REPO_ROOT%\Cargo.toml" -p typst-ffi --profile release-ffi

copy /Y "%REPO_ROOT%\crates\typst-ffi\include\typst_ffi.h" "%INCLUDE_DIR%\typst_ffi.h" >nul
copy /Y "%LIB_SOURCE_DIR%\typst_ffi.dll" "%LIB_DIR%\typst_ffi.dll" >nul
if exist "%LIB_SOURCE_DIR%\typst_ffi.dll.lib" (
    copy /Y "%LIB_SOURCE_DIR%\typst_ffi.dll.lib" "%LIB_DIR%\typst_ffi.lib" >nul
) else (
    copy /Y "%LIB_SOURCE_DIR%\typst_ffi.lib" "%LIB_DIR%\typst_ffi.lib" >nul
)

dir /b /s "%DIST_DIR%"
