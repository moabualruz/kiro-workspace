#!/bin/bash
# Build script for cross-platform compilation

set -e

echo "Building workspace-tools for multiple platforms..."

# Ensure we're in the automation directory
cd "$(dirname "$0")"

# Build for current platform
echo "Building for current platform..."
cargo build --release

# Cross-compilation targets (requires cross-compilation toolchains)
TARGETS=(
    "x86_64-unknown-linux-gnu"
    "x86_64-apple-darwin"
    "aarch64-apple-darwin"
    "x86_64-pc-windows-gnu"
    "aarch64-unknown-linux-gnu"
)

echo ""
echo "To build for other platforms, install the targets:"
for target in "${TARGETS[@]}"; do
    echo "  rustup target add $target"
done

echo ""
echo "Then run:"
for target in "${TARGETS[@]}"; do
    echo "  cargo build --release --target $target"
done

echo ""
echo "Build complete! Binary location:"
echo "  target/release/wst (or wst.exe on Windows)"
echo ""
echo "To install globally:"
echo "  cargo install --path ."
