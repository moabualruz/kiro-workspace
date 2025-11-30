# Packaging and Distribution Guide for workspace-tools

This guide explains how to create distribution packages for workspace-tools.

## Overview

Distribution packages are created for each supported platform:

- **Linux x86_64**: `.tar.gz` format
- **Linux aarch64**: `.tar.gz` format
- **macOS x86_64**: `.tar.gz` format
- **macOS aarch64**: `.tar.gz` format
- **Windows x86_64**: `.zip` format

Each package includes:

- Compiled binary
- README with installation instructions
- Version metadata (JSON)
- Checksums (SHA256, SHA512, MD5)

## Prerequisites

### Required Tools

1. **Rust Toolchain** (1.70+)
2. **Compression Tools**:
   - `tar` and `gzip` (for .tar.gz)
   - `zip` (for .zip files)
3. **Checksum Tools**:
   - `sha256sum` / `shasum`
   - `sha512sum`
   - `md5sum`

### Build Binaries First

Before creating packages, build binaries for all platforms:

```bash
# Build all platforms
make build-release

# Or use the build script
./scripts/build/build-all-platforms.sh --release
```

## Creating Distribution Packages

### Using PowerShell (Windows)

```powershell
# Create packages with default settings
.\scripts\build\create-distribution-packages.ps1

# Create packages with custom version
.\scripts\build\create-distribution-packages.ps1 -Version 1.0.0

# Create packages with custom output directory
.\scripts\build\create-distribution-packages.ps1 -OutputDir ./releases

# Include signatures (requires GPG)
.\scripts\build\create-distribution-packages.ps1 -IncludeSignatures
```

### Using Shell Script (Unix-like)

```bash
# Create packages with default settings
./scripts/build/create-distribution-packages.sh

# Create packages with custom version
./scripts/build/create-distribution-packages.sh ./target ./dist 1.0.0

# Create packages with custom output directory
./scripts/build/create-distribution-packages.sh ./target ./releases 1.0.0
```

### Using Make

```bash
# Create packages (requires binaries to be built first)
make package-all
```

## Package Structure

### Linux/macOS (.tar.gz)

```
workspace-tools-1.0.0-linux-x86_64.tar.gz
├── wst                    # Executable binary
└── README.md             # Installation instructions
```

### Windows (.zip)

```
workspace-tools-1.0.0-windows-x86_64.zip
├── wst.exe               # Executable binary
└── README.md             # Installation instructions
```

## Output Files

After running the packaging script, the following files are created:

```
dist/
├── workspace-tools-1.0.0-linux-x86_64.tar.gz
├── workspace-tools-1.0.0-linux-x86_64.json
├── workspace-tools-1.0.0-linux-aarch64.tar.gz
├── workspace-tools-1.0.0-linux-aarch64.json
├── workspace-tools-1.0.0-macos-x86_64.tar.gz
├── workspace-tools-1.0.0-macos-x86_64.json
├── workspace-tools-1.0.0-macos-aarch64.tar.gz
├── workspace-tools-1.0.0-macos-aarch64.json
├── workspace-tools-1.0.0-windows-x86_64.zip
├── workspace-tools-1.0.0-windows-x86_64.json
├── MANIFEST.json
└── checksums/
    ├── CHECKSUMS.txt
    ├── workspace-tools-1.0.0-linux-x86_64.sha256
    ├── workspace-tools-1.0.0-linux-aarch64.sha256
    ├── workspace-tools-1.0.0-macos-x86_64.sha256
    ├── workspace-tools-1.0.0-macos-aarch64.sha256
    └── workspace-tools-1.0.0-windows-x86_64.sha256
```

## Metadata Files

### Package Metadata (JSON)

Each package has an associated `.json` file with metadata:

```json
{
  "name": "workspace-tools",
  "version": "1.0.0",
  "platform": "linux-x86_64",
  "filename": "workspace-tools-1.0.0-linux-x86_64.tar.gz",
  "size": 15728640,
  "sha256": "abc123...",
  "sha512": "def456...",
  "md5": "ghi789...",
  "created": "2025-01-15T10:30:45Z"
}
```

### Manifest File

The `MANIFEST.json` file contains information about all packages:

```json
{
  "name": "workspace-tools",
  "version": "1.0.0",
  "created": "2025-01-15T10:30:45Z",
  "packages": [
    {
      "platform": "linux-x86_64",
      "filename": "workspace-tools-1.0.0-linux-x86_64.tar.gz",
      "size": 15728640,
      "sha256": "abc123..."
    },
    ...
  ]
}
```

## Checksums

### Verifying Checksums

After downloading a package, verify its integrity:

```bash
# Verify SHA256 checksum
sha256sum -c workspace-tools-1.0.0-linux-x86_64.sha256

# Or using shasum (macOS)
shasum -a 256 -c workspace-tools-1.0.0-linux-x86_64.sha256

# Verify all checksums
sha256sum -c checksums/CHECKSUMS.txt
```

### Checksum Formats

**SHA256** (Primary):
```
abc123def456...  workspace-tools-1.0.0-linux-x86_64.tar.gz
```

**All Checksums** (CHECKSUMS.txt):
```
abc123def456...  workspace-tools-1.0.0-linux-x86_64.tar.gz
def456ghi789...  workspace-tools-1.0.0-linux-aarch64.tar.gz
...
```

## Reproducible Builds

To ensure reproducible builds:

1. Use the same Rust version:
   ```bash
   rustup install 1.91.1
   rustup default 1.91.1
   ```

2. Build with release profile:
   ```bash
   cargo build --release
   ```

3. Create packages with the same version:
   ```bash
   ./scripts/build/create-distribution-packages.sh ./target ./dist 1.0.0
   ```

4. Verify checksums match across builds:
   ```bash
   sha256sum dist/workspace-tools-1.0.0-*.tar.gz
   ```

## Digital Signatures (Optional)

For additional security, packages can be signed with GPG:

```bash
# Sign a package
gpg --detach-sign --armor workspace-tools-1.0.0-linux-x86_64.tar.gz

# Verify signature
gpg --verify workspace-tools-1.0.0-linux-x86_64.tar.gz.asc
```

## Distribution

### GitHub Releases

1. Create a release on GitHub
2. Upload packages and checksums
3. Add release notes
4. Publish release

### Package Managers

#### Homebrew (macOS)

```bash
# Create formula
brew create workspace-tools-1.0.0-macos-x86_64.tar.gz

# Test formula
brew install --build-from-source workspace-tools

# Submit to Homebrew
```

#### Cargo (Rust)

```bash
# Publish to crates.io
cargo publish
```

#### Linux Package Managers

- **Debian/Ubuntu**: Create `.deb` package
- **Fedora/RHEL**: Create `.rpm` package
- **Arch**: Create PKGBUILD

## Continuous Integration

### GitHub Actions

```yaml
- name: Create distribution packages
  run: ./scripts/build/create-distribution-packages.sh ./target ./dist ${{ github.ref_name }}

- name: Upload packages
  uses: actions/upload-artifact@v3
  with:
    name: distribution-packages
    path: dist/
```

### GitLab CI

```yaml
package:
  script:
    - ./scripts/build/create-distribution-packages.sh ./target ./dist $CI_COMMIT_TAG
  artifacts:
    paths:
      - dist/
```

## Troubleshooting

### "Binary not found" Error

**Solution**: Build binaries first:

```bash
make build-release
```

### "Compression tool not found" Error

**Solution**: Install required tools:

```bash
# Ubuntu/Debian
sudo apt-get install tar gzip zip

# macOS
brew install gnu-tar gzip zip

# Windows (PowerShell)
# Use built-in Compress-Archive cmdlet
```

### Checksum Mismatch

**Solution**: Rebuild packages:

```bash
# Clean and rebuild
cargo clean
make build-release
./scripts/build/create-distribution-packages.sh
```

## See Also

- [Cross-Platform Build Guide](./cross-platform-build-guide.md)
- [Installation Guide](./installation-guide.md)
- [Release Process](./release-process.md)
- [Reproducible Builds](https://reproducible-builds.org/)
