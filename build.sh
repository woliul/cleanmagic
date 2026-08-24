#!/bin/bash
# CleanMagic Build and Release Script

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

echo -e "${YELLOW}CleanMagic Build Script${NC}"

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    echo -e "${RED}Error: Rust is not installed${NC}"
    echo "Please install Rust from https://rustup.rs/"
    exit 1
fi

# Clean previous builds
echo -e "${YELLOW}Cleaning previous builds...${NC}"
cargo clean

# Run tests
echo -e "${YELLOW}Running tests...${NC}"
cargo test --release
if [ $? -ne 0 ]; then
    echo -e "${RED}Tests failed${NC}"
    exit 1
fi

# Run clippy
echo -e "${YELLOW}Running clippy...${NC}"
cargo clippy --all-targets --all-features -- -D warnings
if [ $? -ne 0 ]; then
    echo -e "${RED}Clippy found warnings${NC}"
    exit 1
fi

# Format code
echo -e "${YELLOW}Formatting code...${NC}"
cargo fmt --all

# Build release
echo -e "${YELLOW}Building release...${NC}"
cargo build --release
if [ $? -ne 0 ]; then
    echo -e "${RED}Build failed${NC}"
    exit 1
fi

echo -e "${GREEN}Build successful!${NC}"
echo -e "${GREEN}Binary location: target/release/cleanmagic${NC}"
