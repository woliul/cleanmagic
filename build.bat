@echo off
REM CleanMagic Build and Release Script for Windows

setlocal enabledelayedexpansion

echo.
echo ===============================================
echo CleanMagic Build Script
echo ===============================================
echo.

REM Check if Rust is installed
cargo --version >nul 2>&1
if errorlevel 1 (
    echo Error: Rust is not installed
    echo Please install Rust from https://rustup.rs/
    exit /b 1
)

REM Clean previous builds
echo [1/4] Cleaning previous builds...
cargo clean
if errorlevel 1 goto :error

REM Run tests
echo [2/4] Running tests...
cargo test --release
if errorlevel 1 goto :error

REM Run clippy
echo [3/4] Running clippy...
cargo clippy --all-targets --all-features -- -D warnings
if errorlevel 1 goto :error

REM Build release
echo [4/4] Building release...
cargo build --release
if errorlevel 1 goto :error

echo.
echo ===============================================
echo Build successful!
echo Binary location: target\release\cleanmagic.exe
echo ===============================================
echo.
goto :end

:error
echo.
echo ===============================================
echo Build failed!
echo ===============================================
echo.
exit /b 1

:end
endlocal
