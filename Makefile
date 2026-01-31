.PHONY: all certs server client clean help

# Default target
all: help

help:
	@echo "Socket.IO WebTransport Issue #133 - Minimal Reproduction"
	@echo "========================================================="
	@echo ""
	@echo "Usage:"
	@echo "  make certs    - Generate self-signed TLS certificates"
	@echo "  make server   - Build and run the Go server"
	@echo "  make client   - Build and run the Rust client"
	@echo "  make clean    - Remove generated files"
	@echo ""
	@echo "Quick Start:"
	@echo "  1. make certs"
	@echo "  2. make server   (in one terminal)"
	@echo "  3. make client   (in another terminal)"
	@echo ""

# Generate self-signed certificates
certs:
	@chmod +x generate-certs.sh && ./generate-certs.sh

# Build and run the Go server
server:
	@echo "Starting Go server..."
	cd server && go mod tidy && go run main.go

# Build and run the Rust client
client:
	@echo "Building and running Rust client..."
	cd client && cargo run --release

# Clean generated files
clean:
	rm -rf server/certs
	rm -rf client/target
	@echo "Cleaned up generated files"
