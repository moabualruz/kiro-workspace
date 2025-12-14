.PHONY: help build-all build-linux build-macos build-windows build-release clean install-targets

# Default target
help:
	@echo "Cross-Platform Build Targets for workspace-tools"
	@echo "================================================"
	@echo ""
	@echo "Available targets:"
	@echo "  make build-all          - Build for all platforms (debug)"
	@echo "  make build-release      - Build for all platforms (release)"
	@echo "  make build-linux        - Build for Linux (x86_64, aarch64)"
	@echo "  make build-macos        - Build for macOS (x86_64, aarch64)"
	@echo "  make build-windows      - Build for Windows (x86_64)"
	@echo "  make install-targets    - Install all cross-compilation targets"
	@echo "  make clean              - Clean build artifacts"
	@echo ""
	@echo "Examples:"
	@echo "  make build-all          # Build debug binaries for all platforms"
	@echo "  make build-release      # Build release binaries for all platforms"
	@echo "  make build-linux        # Build Linux binaries only"

# Install all cross-compilation targets
install-targets:
	@echo "Installing cross-compilation targets..."
	rustup target add x86_64-unknown-linux-gnu
	rustup target add aarch64-unknown-linux-gnu
	rustup target add x86_64-apple-darwin
	rustup target add aarch64-apple-darwin
	rustup target add x86_64-pc-windows-msvc
	@echo "All targets installed successfully!"

# Build for all platforms (debug)
build-all: install-targets
	@echo "Building for all platforms (debug)..."
	cargo build --target x86_64-unknown-linux-gnu
	cargo build --target aarch64-unknown-linux-gnu
	cargo build --target x86_64-apple-darwin
	cargo build --target aarch64-apple-darwin
	cargo build --target x86_64-pc-windows-msvc
	@echo "All debug builds completed!"

# Build for all platforms (release)
build-release: install-targets
	@echo "Building for all platforms (release)..."
	cargo build --release --target x86_64-unknown-linux-gnu
	cargo build --release --target aarch64-unknown-linux-gnu
	cargo build --release --target x86_64-apple-darwin
	cargo build --release --target aarch64-apple-darwin
	cargo build --release --target x86_64-pc-windows-msvc
	@echo "All release builds completed!"

# Build for Linux only
build-linux: install-targets
	@echo "Building for Linux (x86_64, aarch64)..."
	cargo build --release --target x86_64-unknown-linux-gnu
	cargo build --release --target aarch64-unknown-linux-gnu
	@echo "Linux builds completed!"

# Build for macOS only
build-macos: install-targets
	@echo "Building for macOS (x86_64, aarch64)..."
	cargo build --release --target x86_64-apple-darwin
	cargo build --release --target aarch64-apple-darwin
	@echo "macOS builds completed!"

# Build for Windows only
build-windows: install-targets
	@echo "Building for Windows (x86_64)..."
	cargo build --release --target x86_64-pc-windows-msvc
	@echo "Windows build completed!"

# Clean build artifacts
clean:
	@echo "Cleaning build artifacts..."
	cargo clean
	rm -rf dist/
	@echo "Clean completed!"
