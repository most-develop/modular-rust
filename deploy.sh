#!/bin/bash

# Production deployment script
set -e

echo "🚀 Production Deployment Script"
echo "==============================="

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m'

print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

# Configuration
APP_NAME="rust-api-docs"
BUILD_DIR="./target/release"
DEPLOY_DIR="/usr/local/bin"
SERVICE_USER="app"
PORT="3000"

# Build the application
print_status "Building release version..."
make build-release

# Check if binary exists
if [ ! -f "$BUILD_DIR/$APP_NAME" ]; then
    echo "❌ Build failed! Binary not found."
    exit 1
fi

print_success "Build completed successfully!"

# Show binary information
print_status "Binary information:"
ls -la "$BUILD_DIR/$APP_NAME"
echo "Size: $(du -h "$BUILD_DIR/$APP_NAME" | cut -f1)"

# Optional: Copy to system location (requires sudo)
read -p "🤔 Copy binary to system location ($DEPLOY_DIR)? [y/N]: " -r
if [[ $REPLY =~ ^[Yy]$ ]]; then
    print_status "Copying binary to $DEPLOY_DIR..."
    sudo cp "$BUILD_DIR/$APP_NAME" "$DEPLOY_DIR/"
    sudo chmod +x "$DEPLOY_DIR/$APP_NAME"
    print_success "Binary copied to $DEPLOY_DIR/$APP_NAME"
fi

# Optional: Create systemd service
read -p "🤔 Create systemd service? [y/N]: " -r
if [[ $REPLY =~ ^[Yy]$ ]]; then
    print_status "Creating systemd service..."
    
    SERVICE_FILE="/etc/systemd/system/$APP_NAME.service"
    
    sudo tee "$SERVICE_FILE" > /dev/null << EOF
[Unit]
Description=Rust API Documentation Server
After=network.target

[Service]
Type=simple
User=$SERVICE_USER
WorkingDirectory=/home/$SERVICE_USER
ExecStart=$DEPLOY_DIR/$APP_NAME
Restart=always
RestartSec=5
Environment=RUST_LOG=info

[Install]
WantedBy=multi-user.target
EOF

    sudo systemctl daemon-reload
    sudo systemctl enable "$APP_NAME"
    
    print_success "Systemd service created: $SERVICE_FILE"
    print_status "Start with: sudo systemctl start $APP_NAME"
    print_status "Check logs: sudo journalctl -u $APP_NAME -f"
fi

print_success "Deployment preparation completed!"
echo
echo "🚀 Manual deployment options:"
echo "  Local run:  ./target/release/$APP_NAME"
echo "  System run: $DEPLOY_DIR/$APP_NAME (if copied)"
echo "  Service:    sudo systemctl start $APP_NAME (if created)"
echo
echo "📡 Server will be available at:"
echo "  API: http://localhost:$PORT/hello"
echo "  Docs: http://localhost:$PORT/docs"
