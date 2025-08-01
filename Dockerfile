# Use the official Rust image as base
FROM rust:1.75 as builder

# Set working directory
WORKDIR /app

# Copy Cargo files first for better layer caching
COPY Cargo.toml Cargo.lock ./

# Create a dummy main.rs to build dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs

# Build dependencies
RUN cargo build --release

# Remove the dummy source
RUN rm -rf src

# Copy the actual source code
COPY src ./src

# Build the actual application
RUN cargo build --release

# Runtime stage - use a minimal base image
FROM debian:bookworm-slim

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Create app user
RUN useradd -r -s /bin/false appuser

# Copy the binary from builder stage
COPY --from=builder /app/target/release/rust-api-docs /usr/local/bin/rust-api-docs

# Change ownership to app user
RUN chown appuser:appuser /usr/local/bin/rust-api-docs

# Switch to app user
USER appuser

# Expose port
EXPOSE 3000

# Set the startup command
CMD ["rust-api-docs"]
