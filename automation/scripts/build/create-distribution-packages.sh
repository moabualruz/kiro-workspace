#!/bin/bash
# Distribution Package Creation Script for workspace-tools
# This script creates distribution packages (.tar.gz, .zip) with checksums and signatures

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
SOURCE_DIR="${1:-./target}"
OUTPUT_DIR="${2:-./dist}"
VERSION="${3:-1.0.0}"

# Define package configurations
declare -a PACKAGES=(
    "linux-x86_64:x86_64-unknown-linux-gnu:wst:tar.gz"
    "linux-aarch64:aarch64-unknown-linux-gnu:wst:tar.gz"
    "macos-x86_64:x86_64-apple-darwin:wst:tar.gz"
    "macos-aarch64:aarch64-apple-darwin:wst:tar.gz"
    "windows-x86_64:x86_64-pc-windows-msvc:wst.exe:zip"
)

# Create output directory
mkdir -p "$OUTPUT_DIR"
mkdir -p "$OUTPUT_DIR/checksums"
write_success "Output directory: $OUTPUT_DIR"

# Track results
CREATED_PACKAGES=()
FAILED_PACKAGES=()

# Create packages
for PACKAGE_CONFIG in "${PACKAGES[@]}"; do
    IFS=':' read -r PACKAGE_NAME TARGET BINARY FORMAT <<< "$PACKAGE_CONFIG"
    
    write_info "Creating package for $PACKAGE_NAME..."
    
    # Find binary
    BINARY_PATH="$SOURCE_DIR/$TARGET/release/$BINARY"
    if [ ! -f "$BINARY_PATH" ]; then
        write_error "Binary not found: $BINARY_PATH"
        FAILED_PACKAGES+=("$PACKAGE_NAME")
        continue
    fi
    
    # Create temporary directory for packaging
    TEMP_DIR="$OUTPUT_DIR/temp-$PACKAGE_NAME"
    rm -rf "$TEMP_DIR"
    mkdir -p "$TEMP_DIR"
    
    # Copy binary
    cp "$BINARY_PATH" "$TEMP_DIR/$BINARY"
    chmod +x "$TEMP_DIR/$BINARY"
    
    # Create README for package
    cat > "$TEMP_DIR/README.md" << EOF
# workspace-tools $VERSION - $PACKAGE_NAME

## Installation

1. Extract the archive:
   - Linux/macOS: tar -xzf workspace-tools-$VERSION-$PACKAGE_NAME.tar.gz
   - Windows: Unzip workspace-tools-$VERSION-$PACKAGE_NAME.zip

2. Move the binary to a location in your PATH:
   - Linux/macOS: sudo mv wst /usr/local/bin/
   - Windows: Move wst.exe to a directory in your PATH

3. Verify installation:
   wst --version

## Usage

For detailed usage information, run:
  wst --help

## Documentation

- README: https://github.com/workspace-tools/workspace-tools/blob/main/README.md
- Installation Guide: https://github.com/workspace-tools/workspace-tools/blob/main/docs/installation.md
- CLI Reference: https://github.com/workspace-tools/workspace-tools/blob/main/docs/cli-reference.md

## License

workspace-tools is licensed under the MIT License.
See LICENSE file for details.

## Support

For issues and questions, visit:
https://github.com/workspace-tools/workspace-tools/issues
EOF
    
    # Create package
    PACKAGE_FILENAME="workspace-tools-$VERSION-$PACKAGE_NAME"
    
    if [ "$FORMAT" = "tar.gz" ]; then
        # Create tar.gz package
        PACKAGE_PATH="$OUTPUT_DIR/$PACKAGE_FILENAME.tar.gz"
        tar -czf "$PACKAGE_PATH" -C "$TEMP_DIR" .
        write_success "Created: $PACKAGE_PATH"
    else
        # Create zip package
        PACKAGE_PATH="$OUTPUT_DIR/$PACKAGE_FILENAME.zip"
        cd "$TEMP_DIR"
        zip -r "$PACKAGE_PATH" .
        cd - > /dev/null
        write_success "Created: $PACKAGE_PATH"
    fi
    
    # Calculate checksums
    SHA256=$(sha256sum "$PACKAGE_PATH" | awk '{print $1}')
    SHA512=$(sha512sum "$PACKAGE_PATH" | awk '{print $1}')
    MD5=$(md5sum "$PACKAGE_PATH" | awk '{print $1}')
    
    # Save checksums
    CHECKSUM_FILE="$OUTPUT_DIR/checksums/$PACKAGE_FILENAME.sha256"
    echo "$SHA256  $PACKAGE_FILENAME.$FORMAT" > "$CHECKSUM_FILE"
    write_success "Created checksum: $CHECKSUM_FILE"
    
    # Save all checksums to a single file
    ALL_CHECKSUMS_FILE="$OUTPUT_DIR/checksums/CHECKSUMS.txt"
    echo "$SHA256  $PACKAGE_FILENAME.$FORMAT" >> "$ALL_CHECKSUMS_FILE"
    
    # Create version metadata
    METADATA_FILE="$OUTPUT_DIR/$PACKAGE_FILENAME.json"
    cat > "$METADATA_FILE" << EOF
{
  "name": "workspace-tools",
  "version": "$VERSION",
  "platform": "$PACKAGE_NAME",
  "filename": "$PACKAGE_FILENAME.$FORMAT",
  "size": $(stat -f%z "$PACKAGE_PATH" 2>/dev/null || stat -c%s "$PACKAGE_PATH"),
  "sha256": "$SHA256",
  "sha512": "$SHA512",
  "md5": "$MD5",
  "created": "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
}
EOF
    write_success "Created metadata: $METADATA_FILE"
    
    # Clean up temporary directory
    rm -rf "$TEMP_DIR"
    
    CREATED_PACKAGES+=("$PACKAGE_NAME")
done

# Create manifest file
MANIFEST_FILE="$OUTPUT_DIR/MANIFEST.json"
cat > "$MANIFEST_FILE" << EOF
{
  "name": "workspace-tools",
  "version": "$VERSION",
  "created": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "packages": [
EOF

FIRST=true
for PACKAGE_CONFIG in "${PACKAGES[@]}"; do
    IFS=':' read -r PACKAGE_NAME TARGET BINARY FORMAT <<< "$PACKAGE_CONFIG"
    PACKAGE_FILENAME="workspace-tools-$VERSION-$PACKAGE_NAME"
    PACKAGE_PATH="$OUTPUT_DIR/$PACKAGE_FILENAME.$FORMAT"
    
    if [ -f "$PACKAGE_PATH" ]; then
        if [ "$FIRST" = true ]; then
            FIRST=false
        else
            echo "," >> "$MANIFEST_FILE"
        fi
        
        SHA256=$(sha256sum "$PACKAGE_PATH" | awk '{print $1}')
        SIZE=$(stat -f%z "$PACKAGE_PATH" 2>/dev/null || stat -c%s "$PACKAGE_PATH")
        
        cat >> "$MANIFEST_FILE" << EOF
    {
      "platform": "$PACKAGE_NAME",
      "filename": "$PACKAGE_FILENAME.$FORMAT",
      "size": $SIZE,
      "sha256": "$SHA256"
    }
EOF
    fi
done

cat >> "$MANIFEST_FILE" << EOF

  ]
}
EOF

write_success "Created manifest: $MANIFEST_FILE"

# Print summary
echo ""
write_info "Distribution Package Summary:"
write_info "============================="

if [ ${#CREATED_PACKAGES[@]} -gt 0 ]; then
    write_success "Successfully created ${#CREATED_PACKAGES[@]} package(s):"
    for PACKAGE in "${CREATED_PACKAGES[@]}"; do
        echo "  - $PACKAGE"
    done
fi

if [ ${#FAILED_PACKAGES[@]} -gt 0 ]; then
    write_error "Failed to create ${#FAILED_PACKAGES[@]} package(s):"
    for PACKAGE in "${FAILED_PACKAGES[@]}"; do
        echo "  - $PACKAGE"
    done
    exit 1
fi

write_success "All packages created successfully!"
write_info "Packages location: $OUTPUT_DIR"
write_info "Checksums location: $OUTPUT_DIR/checksums"
exit 0
