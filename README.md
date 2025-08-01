# Rust API Documentation Project

A simple REST API built with Rust using Axum framework, featuring automatic OpenAPI documentation with Swagger UI.

## Features

- 🦀 Built with Rust and Axum
- 📖 Automatic OpenAPI/Swagger documentation
- 🚀 Fast and memory-safe
- 🔧 Easy to build and deploy

## Prerequisites

- Rust 1.70+ 
- Cargo (comes with Rust)
- Make (optional, for convenience)

## Quick Start

### Using Make (Recommended)

```bash
# Build and run in one command
make run

# Development with auto-reload
make dev

# Build release binary
make build-release

# View all available commands
make help
```

### Using Cargo directly

```bash
# Run development server
cargo run

# Build release binary
cargo build --release
```

### Using the build script

```bash
# Debug build
./build.sh debug

# Release build
./build.sh release

# Docker build
./build.sh docker
```

## API Endpoints

- `GET /hello` - Simple hello endpoint
- `GET /docs` - Swagger UI documentation
- `GET /api-doc/openapi.json` - OpenAPI specification

## Building

### Debug Build
```bash
make build
# or
cargo build
```
Binary location: `./target/debug/rust-api-docs`

### Release Build (Optimized)
```bash
make build-release
# or
cargo build --release
```
Binary location: `./target/release/rust-api-docs`

## Running

### Development Server
```bash
make run
# or
cargo run
```

### Production Binary
```bash
# After building
./target/release/rust-api-docs
```

The server will start on `http://localhost:3000`

- API: http://localhost:3000/hello
- Swagger UI: http://localhost:3000/docs

## Docker

### Build Docker Image
```bash
make docker-build
# or
docker build -t rust-api-docs .
```

### Run Docker Container
```bash
make docker-run
# or
docker run -p 3000:3000 rust-api-docs
```

## Development

### Install Development Dependencies
```bash
make install-dev-deps
```

### Code Quality
```bash
make check    # Check code without building
make test     # Run tests
make fmt      # Format code
make lint     # Run clippy linter
```

### Auto-reload Development
```bash
make dev      # Requires cargo-watch
```

## Project Structure

```
.
├── Cargo.toml          # Rust dependencies and metadata
├── Cargo.lock          # Locked dependency versions
├── Makefile            # Build automation
├── Dockerfile          # Container image definition
├── build.sh            # Build script
├── src/
│   └── main.rs         # Main application code
└── target/             # Build output directory
    ├── debug/          # Debug builds
    └── release/        # Release builds (optimized)
```

## Binary Information

After building, you can check binary information:

```bash
make binary-info
```

## Available Make Commands

- `make build` - Build in debug mode
- `make build-release` - Build optimized release
- `make run` - Run development server
- `make dev` - Run with auto-reload
- `make test` - Run tests
- `make check` - Check code
- `make fmt` - Format code
- `make lint` - Run linter
- `make clean` - Clean build artifacts
- `make release` - Full production build with checks
- `make docker-build` - Build Docker image
- `make docker-run` - Run Docker container

## Performance

The release build is optimized for performance:
- Static linking
- LTO (Link Time Optimization)
- Stripped debug symbols
- Small binary size

## License

This project is open source and available under the MIT License.
