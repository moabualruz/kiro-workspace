#!/bin/bash
# Cross-Platform Build Automation Script for workspace-tools
# This script builds binaries for all supported platforms
# Supports: Linux (x86_64, aarch64), macOS (x86_64, aarch64), Windows (x86_64)

set -e

# Color output helpers
RED='\033[0;31m'
GREEN='\033[0;32m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

write_success() {
    echo -e "${GREEN}✓ $1${NC}"
}

write_error() {
    echo -e "${RED}✗ $1${NC}"
}

write_info() {
    echo -e "${CYAN}ℹ $1${NC}"
}

# Parse arguments
TARGET="${1:-all}"
RELEASE="${2:-}"
VERBOSE="${3:-}"
OUTPUT_DIR="${OUTPUT_DIR:-./dist}"

# Define all supported targets
declare -A TARGETS=(
    [linux-x86_64]="x86_64-unknown-linux-gnu"
    [linux-aarch64]="aarch64-unknown-linux-gnu"
    [macos-x86_64]="x86_64-apple-darwin"
    [macos-aarch64]="aarch64-apple-darwin"
    [windows-x86_64]="x86_64-pc-windows-msvc"
)

# Validate target
if [ "$TARGET" != "all" ] && [ -z "${TARGETS[$TARGET]}" ]; then
    write_error "Unknown target: $TARGET"
    write_info "Available targets: $(echo ${!TARGETS[@]} | tr ' ' ', ')"
    exit 1
fi

# Create output directory
mkdir -p "$OUTPUT_DIR"
write_success "Output directory: $OUTPUT_DIR"

# Determine which targets to build
if [ "$TARGET" = "all" ]; then
    TARGETS_TO_BUILD=($(echo ${!TARGETS[@]} | tr ' ' '\n' | sort))
else
    TARGETS_TO_BUILD=("$TARGET")
fi

# Build configuration
BUILD_ARGS=("build")
if [ "$RELEASE" = "--release" ]; then
    BUILD_ARGS+=("--release")
fi
if [ "$VERBOSE" = "--verbose" ]; then
    BUILD_ARGS+=("--verbose")
fi

# Track build results
SUCCESSFUL_BUILDS=()
FAILED_BUILDS=()

# Build each target
for TARGET_NAME in "${TARGETS_TO_BUILD[@]}"; do
    TRIPLE="${TARGETS[$TARGET_NAME]}"
    
    write_info "Building for $TARGET_NAME ($TRIPLE)..."
    
    # Check if target is installed
    if ! rustup target list | grep -q "$TRIPLE (installed)"; then
        write_info "Installing target: $TRIPLE"
        rustup target add "$TRIPLE"
        if [ $? -ne 0 ]; then
            write_error "Failed to install target: $TRIPLE"
            FAILED_BUILDS+=("$TARGET_NAME")
            continue
        fi
    fi
    
    # Build for target
    if [ "$VERBOSE" = "--verbose" ]; then
        write_info "Running: cargo ${BUILD_ARGS[@]} --target $TRIPLE"
    fi
    
    cargo "${BUILD_ARGS[@]}" --target "$TRIPLE"
    if [ $? -ne 0 ]; then
        write_error "Build failed for $TARGET_NAME"
        FAILED_BUILDS+=("$TARGET_NAME")
        continue
    fi
    
    # Copy binary to output directory
    PROFILE_DIR="release"
    if [ -z "$RELEASE" ]; then
        PROFILE_DIR="debug"
    fi
    
    BINARY_NAME="wst"
    SOURCE_BINARY="./target/$TRIPLE/$PROFILE_DIR/$BINARY_NAME"
    DEST_BINARY="$OUTPUT_DIR/wst-$TARGET_NAME"
    
    if [ -f "$SOURCE_BINARY" ]; then
        cp "$SOURCE_BINARY" "$DEST_BINARY"
        chmod +x "$DEST_BINARY"
        SIZE=$(du -h "$DEST_BINARY" | cut -f1)
        write_success "Built: $DEST_BINARY ($SIZE)"
        SUCCESSFUL_BUILDS+=("$TARGET_NAME")
    else
        write_error "Binary not found: $SOURCE_BINARY"
        FAILED_BUILDS+=("$TARGET_NAME")
    fi
done

# Print summary
echo ""
write_info "Build Summary:"
write_info "=============="

if [ ${#SUCCESSFUL_BUILDS[@]} -gt 0 ]; then
    write_success "Successfully built ${#SUCCESSFUL_BUILDS[@]} target(s):"
    for BUILD in "${SUCCESSFUL_BUILDS[@]}"; do
        echo "  - $BUILD"
    done
fi

if [ ${#FAILED_BUILDS[@]} -gt 0 ]; then
    write_error "Failed to build ${#FAILED_BUILDS[@]} target(s):"
    for BUILD in "${FAILED_BUILDS[@]}"; do
        echo "  - $BUILD"
    done
    exit 1
fi

write_success "All builds completed successfully!"
exit 0
