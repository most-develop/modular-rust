#!/bin/bash

# Build script for Rust API Documentation
set -e

echo "🦀 Rust API Build Script"
echo "========================"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if Rust is installed
if ! command -v cargo &> /dev/null; then
    print_error "Cargo not found. Please install Rust first."
    exit 1
fi

# Build mode
BUILD_MODE=${1:-debug}

case $BUILD_MODE in
    "debug"|"dev")
        print_status "Building in debug mode..."
        cargo build
        BINARY_PATH="./target/debug/rust-api-docs"
        ;;
    "release"|"prod")
        print_status "Building in release mode..."
        cargo build --release
        BINARY_PATH="./target/release/rust-api-docs"
        ;;
    "docker")
        print_status "Building Docker image..."
        docker build -t rust-api-docs .
        print_success "Docker image built successfully!"
        echo "Run with: docker run -p 3000:3000 rust-api-docs"
        exit 0
        ;;
    *)
        print_error "Invalid build mode. Use: debug, release, or docker"
        exit 1
        ;;
esac

# Check if build was successful
if [ -f "$BINARY_PATH" ]; then
    print_success "Build completed successfully!"
    echo
    print_status "Binary information:"
    ls -la "$BINARY_PATH"
    echo
    print_status "Binary size: $(du -h "$BINARY_PATH" | cut -f1)"
    echo
    print_success "To run the server:"
    echo "  $BINARY_PATH"
    echo "  or"
    echo "  make run"
else
    print_error "Build failed!"
    exit 1
fi
