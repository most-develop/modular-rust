# Rust API Documentation Server - Multi-target Deployment
.PHONY: help build run test clean build-lambda build-server deploy deploy-lambda deploy-server dev install-deps

# Variables
STACK_NAME ?= rust-api-docs
REGION ?= us-east-1
PROFILE ?= default

# Default target
help: ## Show this help message
	@echo "🦀 Rust API Documentation Server"
	@echo "================================"
	@echo ""
	@echo "📦 Build Commands:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*Build.*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'
	@echo ""
	@echo "🚀 Deploy Commands:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*Deploy.*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'
	@echo ""
	@echo "🔧 Development Commands:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*Dev.*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'
	@echo ""
	@echo "🧹 Maintenance Commands:"
	@grep -E '^[a-zA-Z_-]+:.*?## .*(Clean|Format|Test|Check).*$$' $(MAKEFILE_LIST) | sort | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-20s\033[0m %s\n", $$1, $$2}'
	@echo ""
	@echo "Current Configuration:"
	@echo "  Stack Name: $(STACK_NAME)"
	@echo "  Region: $(REGION)"
	@echo "  Profile: $(PROFILE)"

# Build commands
build: ## Build the regular server application in debug mode
	@echo "Building in debug mode..."
	cargo build

build-release: ## Build the regular server in release mode (optimized)
	@echo "Building in release mode..."
	cargo build --release

build-lambda: ## Build for AWS Lambda deployment
	@echo "Building Lambda version..."
	@cp Cargo.toml Cargo.toml.backup
	@cp Cargo-lambda.toml Cargo.toml
	cargo build --release --bin bootstrap
	@mv Cargo.toml.backup Cargo.toml
	@echo "✅ Lambda build complete"

build-server: ## Build the regular server version (alias for build-release)
	@echo "Building server version..."
	@echo "Ensuring regular Cargo.toml is in place..."
	cargo build --release
	@echo "✅ Server build complete"

# Run commands
run: ## Run the development server locally
	@echo "Starting development server..."
	cargo run

dev: install-dev-deps ## Dev - Run with file watching for development
	@echo "Starting development server with auto-reload..."
	cargo watch -x run

dev-local: ## Dev - Quick start local server (no dependencies check)
	@echo "🚀 Starting local server quickly..."
	cargo run

dev-lambda: ## Dev - Quick start Lambda locally (no dependencies check)
	@echo "⚡ Starting Lambda service locally..."
	@cp Cargo.toml Cargo.toml.backup 2>/dev/null || true
	@cp Cargo-lambda.toml Cargo.toml
	@echo "Building Lambda binary..."
	@cargo build --bin bootstrap --quiet
	@mv Cargo.toml.backup Cargo.toml 2>/dev/null || true
	@echo "🌐 Lambda service starting on http://localhost:3000"
	@./target/debug/bootstrap

stop: ## Stop all running services (server and Lambda)
	@echo "🛑 Stopping all services..."
	@pkill -f "rust-api-docs" 2>/dev/null || true
	@pkill -f "bootstrap" 2>/dev/null || true
	@echo "✅ All services stopped"

# Development dependencies
install-dev-deps:
	@echo "Installing development dependencies..."
	@which cargo-watch > /dev/null || cargo install cargo-watch

# Lambda/SAM dependencies
install-lambda-deps: ## Install required dependencies for Lambda build
	@echo "Installing cargo-lambda..."
	cargo install cargo-lambda

# Quick development setup
setup: install-deps install-dev-deps ## Set up development environment
	@echo "Project setup completed!"
	@echo "Run 'make dev' to start development server with auto-reload"
	@echo "Run 'make dev-local' to start server quickly"
	@echo "Run 'make dev-lambda' to test Lambda version locally"

# Quick test everything
test-all: ## Test both server and Lambda configurations
	@echo "🧪 Testing both server and Lambda configurations..."
	@echo ""
	@echo "📋 1. Running code checks..."
	$(MAKE) check
	@echo ""
	@echo "🧪 2. Running unit tests..."
	$(MAKE) test
	@echo ""
	@echo "🏗️  3. Testing server build..."
	$(MAKE) build-server
	@echo ""
	@echo "⚡ 4. Testing Lambda build..."
	$(MAKE) build-lambda
	@echo ""
	@echo "✅ All tests passed! Both configurations work correctly."

# CI/CD pipeline simulation
ci: ## Simulate CI/CD pipeline (format, lint, test, build)
	@echo "🤖 Simulating CI/CD pipeline..."
	@echo ""
	@echo "🎨 1. Code formatting check..."
	cargo fmt --check || (echo "❌ Code needs formatting. Run 'make fmt'" && exit 1)
	@echo ""
	@echo "🔍 2. Linting..."
	$(MAKE) clippy
	@echo ""
	@echo "🧪 3. Running tests..."
	$(MAKE) test
	@echo ""
	@echo "🏗️  4. Building server..."
	$(MAKE) build-server
	@echo ""
	@echo "⚡ 5. Building Lambda..."
	$(MAKE) build-lambda
	@echo ""
	@echo "✅ CI pipeline completed successfully!"

# Code quality
check: ## Check code without building
	@echo "Checking code..."
	cargo check

test: ## Test - Run all tests
	@echo "Running tests..."
	cargo test

fmt: ## Format code with rustfmt
	@echo "Formatting code..."
	cargo fmt

clippy: ## Run clippy linter with warnings as errors
	@echo "Running clippy linter..."
	cargo clippy -- -D warnings

lint: clippy ## Alias for clippy

# Maintenance
clean: ## Clean build artifacts
	@echo "Cleaning build artifacts..."
	cargo clean
	rm -rf target/

# Dependency management
install-deps: ## Install project dependencies
	@echo "Installing dependencies..."
	cargo fetch

# Lambda build with cargo-lambda
lambda-build: install-lambda-deps ## Build for AWS Lambda using cargo-lambda
	@echo "Building for Lambda with cargo-lambda..."
	@cp Cargo.toml Cargo.toml.backup
	@cp Cargo-lambda.toml Cargo.toml
	cargo lambda build --release
	@mv Cargo.toml.backup Cargo.toml
	@echo "✅ Lambda build with cargo-lambda complete"

# SAM commands
sam-build: lambda-build ## Build SAM application
	sam build

sam-local-start: sam-build ## Start SAM local API
	sam local start-api

sam-local-invoke: sam-build ## Invoke Lambda function locally
	sam local invoke RustApiFunction

sam-validate: ## Validate SAM template
	sam validate

# Deployment commands
deploy-lambda-dev: sam-build ## Deploy Lambda to development environment
	sam deploy \
		--stack-name $(STACK_NAME)-lambda-dev \
		--region $(REGION) \
		--profile $(PROFILE) \
		--capabilities CAPABILITY_IAM \
		--no-confirm-changeset \
		--no-fail-on-empty-changeset \
		--parameter-overrides Environment=dev

deploy-lambda-prod: sam-build ## Deploy Lambda to production environment
	sam deploy \
		--stack-name $(STACK_NAME)-lambda-prod \
		--region $(REGION) \
		--profile $(PROFILE) \
		--capabilities CAPABILITY_IAM \
		--no-confirm-changeset \
		--no-fail-on-empty-changeset \
		--parameter-overrides Environment=prod

deploy-lambda: deploy-lambda-dev ## Deploy Lambda (default to development)

deploy-server: build-server ## Deploy to regular server (Docker)
	@echo "Building Docker image for server deployment..."
	docker build -t rust-api-docs-server .
	@echo "✅ Server image ready for deployment"
	@echo "To deploy: docker run -p 3000:3000 rust-api-docs-server"

# Production build
release: clean fmt clippy test build-release ## Build production release
	@echo "Production build completed!"
	@echo "Binary location: ./target/release/rust-api-docs"
	@ls -la ./target/release/rust-api-docs

# Switch commands for multi-target builds
switch-to-lambda: ## Switch to Lambda configuration
	@cp Cargo.toml Cargo.toml.backup
	@cp Cargo-lambda.toml Cargo.toml
	@echo "✅ Switched to Lambda configuration"

switch-to-server: ## Switch back to server configuration
	@if [ -f Cargo.toml.backup ]; then mv Cargo.toml.backup Cargo.toml; fi
	@echo "✅ Switched to server configuration"

restore-cargo: ## Restore original Cargo.toml if something goes wrong
	@if [ -f Cargo.toml.backup ]; then mv Cargo.toml.backup Cargo.toml; echo "✅ Cargo.toml restored"; else echo "❌ No backup found"; fi

# Docker commands
docker-build: ## Build Docker image
	@echo "🐳 Building Docker image..."
	docker build -t rust-api-docs .
	@echo "✅ Docker image 'rust-api-docs' built successfully"

docker-run: docker-build ## Build and run Docker container
	@echo "🚀 Running Docker container..."
	docker run -p 3000:3000 -e RUST_LOG=info rust-api-docs

docker-stop: ## Stop all Docker containers for this project
	@echo "🛑 Stopping Docker containers..."
	@docker stop $$(docker ps -q --filter ancestor=rust-api-docs) 2>/dev/null || true
	@docker stop $$(docker ps -q --filter ancestor=rust-api-docs-server) 2>/dev/null || true
	@echo "✅ Docker containers stopped"

docker-clean: ## Remove Docker images and containers
	@echo "🧹 Cleaning Docker images..."
	@docker rmi rust-api-docs rust-api-docs-server 2>/dev/null || true
	@echo "✅ Docker cleanup complete"

docker-logs: ## Show Docker container logs
	@echo "📋 Docker container logs:"
	@docker logs $$(docker ps -q --filter ancestor=rust-api-docs) 2>/dev/null || echo "No running containers found"

# Monitoring
logs-lambda: ## Tail Lambda logs
	sam logs --stack-name $(STACK_NAME)-lambda-dev --region $(REGION) --profile $(PROFILE) --tail

# Cleanup
delete-lambda-dev: ## Delete Lambda development stack
	sam delete --stack-name $(STACK_NAME)-lambda-dev --region $(REGION) --profile $(PROFILE) --no-prompts

# Prerequisites check
check-prereqs: ## Check if required tools are installed
	@echo "Checking prerequisites..."
	@command -v cargo >/dev/null 2>&1 || { echo "cargo is required but not installed. Aborting." >&2; exit 1; }
	@command -v docker >/dev/null 2>&1 || { echo "Docker is required but not installed. Aborting." >&2; exit 1; }
	@echo "✅ Basic prerequisites are installed!"

check-lambda-prereqs: check-prereqs ## Check Lambda-specific prerequisites
	@command -v sam >/dev/null 2>&1 || { echo "SAM CLI is required for Lambda deployment. Install: brew install aws-sam-cli" >&2; exit 1; }
	@command -v aws >/dev/null 2>&1 || { echo "AWS CLI is required for Lambda deployment. Install: brew install awscli" >&2; exit 1; }
	@echo "✅ Lambda prerequisites are installed!"

# Binary information
binary-info: ## Show information about built binaries
	@echo "Debug binary:"
	@ls -la ./target/debug/rust-api-docs 2>/dev/null || echo "  Debug binary not found. Run 'make build' first."
	@echo "Release binary:"
	@ls -la ./target/release/rust-api-docs 2>/dev/null || echo "  Release binary not found. Run 'make build-release' first."
	@echo "Lambda binary:"
	@ls -la ./target/release/bootstrap 2>/dev/null || echo "  Lambda binary not found. Run 'make build-lambda' first."

# Quick info
info: ## Show project information and available commands
	@echo "🦀 Rust API Documentation Server"
	@echo "================================"
	@echo ""
	@echo "📦 Build Options:"
	@echo "  make build-server     - Build for regular server deployment"
	@echo "  make build-lambda     - Build for AWS Lambda deployment"
	@echo ""
	@echo "🚀 Deploy Options:"
	@echo "  make deploy-server    - Deploy as Docker container"
	@echo "  make deploy-lambda    - Deploy to AWS Lambda"
	@echo ""
	@echo "🔧 Development (Quick Start):"
	@echo "  make dev-local        - Quick start local server"
	@echo "  make dev-lambda       - Quick start Lambda locally"
	@echo "  make dev              - Run server with auto-reload"
	@echo "  make run              - Run server once"
	@echo ""
	@echo "Current Configuration:"
	@echo "  Stack Name: $(STACK_NAME)"
	@echo "  Region: $(REGION)"
	@echo "  Profile: $(PROFILE)"
