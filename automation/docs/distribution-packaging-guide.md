# Distribution Packaging Guide

## Overview

The Distribution Packaging feature (F26) provides a comprehensive system for creating platform-specific binary packages, generating integrity checksums, and verifying build reproducibility. This guide covers all aspects of the packaging system.

## Table of Contents

1. [Distribution Directory Structure](#distribution-directory-structure)
2. [Package Generation](#package-generation)
3. [Checksum Generation and Verification](#checksum-generation-and-verification)
4. [Reproducibility Verification](#reproducibility-verification)
5. [CLI Commands](#cli-commands)
6. [Error Handling](#error-handling)
7. [Troubleshooting](#troubleshooting)

## Distribution Directory Structure

### Overview

The distribution directory is organized into platform-specific subdirectories, with separate areas for checksums and metadata:

```
dist/
├── linux/
│   ├── automation-x86_64-linux.tar.gz
│   └── automation-aarch64-linux.tar.gz
├── macos/
│   ├── automation-x86_64-macos.tar.gz
│   └── automation-aarch64-macos.tar.gz
├── windows/
│   ├── automation-x86_64-windows.zip
│   └── automation-aarch64-windows.zip
├── checksums/
│   └── SHA256SUMS
└── metadata/
    ├── release-info.json
    └── build-manifest.json
```

### Directory Initialization

Before packaging begins, the distribution directory must be initialized with the required structure:

```bash
wst package init ./dist
```

This creates:
- `linux/` - Linux packages (tar.gz format)
- `macos/` - macOS packages (tar.gz format)
- `windows/` - Windows packages (zip format)
- `checksums/` - SHA256 checksum files
- `metadata/` - Release metadata and manifests

### Directory Validation

The system validates that:
- All required subdirectories exist
- Directories are empty and writable
- Proper permissions are set for file operations

## Package Generation

### Supported Platforms

The packaging system supports the following platforms:

| Platform | Format | Extension |
|----------|--------|-----------|
| Linux x86_64 | tar.gz | .tar.gz |
| Linux ARM64 | tar.gz | .tar.gz |
| macOS x86_64 | tar.gz | .tar.gz |
| macOS ARM64 | tar.gz | .tar.gz |
| Windows x86_64 | zip | .zip |
| Windows ARM64 | zip | .zip |

### Package Generation Process

1. **Artifact Collection**: Gather all binaries and required assets
2. **Platform-Specific Packaging**: Create archives in appropriate format
3. **Metadata Recording**: Store package information (size, timestamp, platform)
4. **Verification**: Ensure packages are created successfully and non-empty

### Creating Packages

```bash
wst package create ./dist ./artifacts --platforms linux-x86_64,macos-x86_64,windows-x86_64
```

**Options:**
- `--platforms`: Comma-separated list of platforms (default: all supported)
- `--skip-metadata`: Skip metadata recording (not recommended)

**Example Output:**
```
✓ Created package: automation-x86_64-linux.tar.gz (5242880 bytes)
✓ Created package: automation-x86_64-macos.tar.gz (5242880 bytes)
✓ Created package: automation-x86_64-windows.zip (5242880 bytes)
✓ Recorded metadata for 3 packages
```

### Package Naming Convention

Packages follow the naming convention:
```
automation-{arch}-{platform}.{extension}
```

Examples:
- `automation-x86_64-linux.tar.gz`
- `automation-aarch64-macos.tar.gz`
- `automation-x86_64-windows.zip`

### Package Contents

Each package contains:
- Compiled binary executable
- Configuration files
- Documentation (README, LICENSE)
- Required assets and resources

## Checksum Generation and Verification

### Checksum Format

Checksums are stored in standard format compatible with `sha256sum`:

```
<hash> <filename>
```

Example:
```
abc123def456... automation-x86_64-linux.tar.gz
def456ghi789... automation-x86_64-macos.tar.gz
ghi789jkl012... automation-x86_64-windows.zip
```

### Generating Checksums

```bash
wst package checksum ./dist
```

**Options:**
- `--format`: Output format (text or json, default: text)
- Specific packages can be checksummed by providing paths

**Example Output:**
```
✓ Generated checksums for 3 packages
✓ Checksums saved to: ./dist/checksums/SHA256SUMS
```

### Verifying Checksums

```bash
wst package verify ./dist --checksums
```

**Verification Report:**
```
Checksum Verification Report
Total: 3
Passed: 3
Failed: 0
```

### Using Standard Tools

Checksums can be verified with standard tools:

```bash
cd dist/checksums
sha256sum -c SHA256SUMS
```

### Checksum Verification Process

1. Read checksum file (SHA256SUMS)
2. Compute hash for each package file
3. Compare computed hash with stored hash
4. Report pass/fail status for each package
5. Generate verification report

## Reproducibility Verification

### Overview

Reproducibility verification ensures that builds are deterministic and produce identical outputs when run with the same inputs. This is critical for security and consistency.

### Reproducibility Verification Process

1. **Build Repetition**: Rebuild with identical inputs
2. **Hash Comparison**: Compare checksums from multiple builds
3. **Difference Detection**: Log specific differences (size, content, timestamps)
4. **Report Generation**: Document reproducibility status per package

### Verifying Reproducibility

```bash
wst package reproducibility ./build1 ./build2 --build1-id "build-1.0.0" --build2-id "build-1.0.0-rebuild"
```

**Options:**
- `--build1-id`: Build ID for first build (default: build1)
- `--build2-id`: Build ID for second build (default: build2)
- `--format`: Output format (text or json, default: text)

**Example Output:**
```
✓ Reproducibility: REPRODUCIBLE
```

### Reproducibility Report

The reproducibility report includes:
- Build IDs
- Overall reproducibility status
- Per-package reproducibility status
- Detailed differences (if any)

Example JSON output:
```json
{
  "build1_id": "build-1.0.0",
  "build2_id": "build-1.0.0-rebuild",
  "reproducible": true,
  "differences": []
}
```

### Difference Categorization

Differences are categorized as:

| Category | Severity | Example |
|----------|----------|---------|
| Critical | High | Content hash mismatch |
| Informational | Low | Timestamp difference |

Critical differences indicate potential issues with reproducibility, while informational differences may be acceptable depending on build configuration.

## CLI Commands

### Command Structure

All packaging commands follow the pattern:
```bash
wst package <subcommand> [OPTIONS] [ARGS]
```

### Available Commands

#### 1. Initialize Distribution Directory

```bash
wst package init <DIST_DIR> [--force]
```

**Arguments:**
- `DIST_DIR`: Path to distribution directory

**Options:**
- `--force`: Force initialization even if directory exists

**Example:**
```bash
wst package init ./dist --force
```

#### 2. Create Packages

```bash
wst package create <DIST_DIR> <ARTIFACTS_DIR> [--platforms PLATFORMS] [--skip-metadata]
```

**Arguments:**
- `DIST_DIR`: Path to distribution directory
- `ARTIFACTS_DIR`: Path to artifacts directory

**Options:**
- `--platforms`: Comma-separated platforms (default: linux-x86_64,macos-x86_64,windows-x86_64)
- `--skip-metadata`: Skip metadata recording

**Example:**
```bash
wst package create ./dist ./artifacts --platforms linux-x86_64,macos-x86_64
```

#### 3. Generate Checksums

```bash
wst package checksum <DIST_DIR> [PACKAGES...] [--format FORMAT]
```

**Arguments:**
- `DIST_DIR`: Path to distribution directory
- `PACKAGES`: Optional specific package files

**Options:**
- `--format`: Output format (text or json)

**Example:**
```bash
wst package checksum ./dist --format json
```

#### 4. Verify Packages

```bash
wst package verify <DIST_DIR> [--checksums] [--integrity] [--format FORMAT]
```

**Arguments:**
- `DIST_DIR`: Path to distribution directory

**Options:**
- `--checksums`: Verify checksums against stored values
- `--integrity`: Verify archive integrity
- `--format`: Output format (text or json)

**Example:**
```bash
wst package verify ./dist --checksums --integrity
```

#### 5. Verify Reproducibility

```bash
wst package reproducibility <BUILD1_DIR> <BUILD2_DIR> [--build1-id ID] [--build2-id ID] [--format FORMAT]
```

**Arguments:**
- `BUILD1_DIR`: First build directory
- `BUILD2_DIR`: Second build directory

**Options:**
- `--build1-id`: Build ID for first build
- `--build2-id`: Build ID for second build
- `--format`: Output format (text or json)

**Example:**
```bash
wst package reproducibility ./build1 ./build2 --build1-id "v1.0.0" --build2-id "v1.0.0-rebuild"
```

## Error Handling

### Common Errors

#### Directory Not Found

**Error:**
```
Distribution directory does not exist: ./dist
```

**Solution:**
Initialize the distribution directory first:
```bash
wst package init ./dist
```

#### No Artifacts Found

**Error:**
```
No artifacts found in ./artifacts
```

**Solution:**
Ensure the artifacts directory contains binary files and assets.

#### Checksum File Not Found

**Error:**
```
Checksum file not found: ./dist/checksums/SHA256SUMS
```

**Solution:**
Generate checksums first:
```bash
wst package checksum ./dist
```

#### Package Verification Failed

**Error:**
```
Package verification failed: archive integrity check failed
```

**Solution:**
- Verify the package file is not corrupted
- Regenerate the package
- Check file permissions

### Error Types

| Error Type | Cause | Resolution |
|-----------|-------|-----------|
| DirectoryError | Directory operations failed | Check permissions and paths |
| PackageCreationError | Failed to create package | Verify artifacts exist |
| ChecksumError | Checksum computation failed | Verify file access |
| ReproducibilityError | Reproducibility check failed | Rebuild and compare |
| ValidationError | Validation failed | Check input parameters |
| SerializationError | JSON serialization failed | Check data format |

## Troubleshooting

### Packages Not Created

**Symptoms:**
- No packages appear in platform directories
- Error message about missing artifacts

**Solutions:**
1. Verify artifacts directory exists and contains files
2. Check file permissions on artifacts
3. Ensure sufficient disk space
4. Check platform support

### Checksum Verification Fails

**Symptoms:**
- Verification report shows failed packages
- Hash mismatch errors

**Solutions:**
1. Verify packages haven't been modified
2. Regenerate checksums
3. Check file integrity
4. Verify checksum file format

### Reproducibility Issues

**Symptoms:**
- Builds produce different checksums
- Reproducibility verification fails

**Solutions:**
1. Ensure identical build inputs
2. Check for timestamp differences
3. Verify build environment consistency
4. Review difference categorization

### Performance Issues

**Symptoms:**
- Slow package generation
- Slow checksum computation

**Solutions:**
1. Check disk I/O performance
2. Verify sufficient memory
3. Check for antivirus interference
4. Use SSD for better performance

## Best Practices

### Release Process

1. **Initialize Distribution Directory**
   ```bash
   wst package init ./dist
   ```

2. **Create Packages**
   ```bash
   wst package create ./dist ./artifacts
   ```

3. **Generate Checksums**
   ```bash
   wst package checksum ./dist
   ```

4. **Verify Packages**
   ```bash
   wst package verify ./dist --checksums --integrity
   ```

5. **Verify Reproducibility** (optional but recommended)
   ```bash
   wst package reproducibility ./build1 ./build2
   ```

### Security Considerations

- Always verify checksums before distribution
- Use HTTPS for checksum distribution
- Implement checksum signing for additional security
- Regularly verify reproducibility
- Maintain audit logs of all packaging operations

### Performance Optimization

- Use parallel processing for multi-platform builds
- Cache intermediate artifacts
- Use incremental builds when possible
- Monitor disk space during packaging

## Integration with CI/CD

### GitHub Actions Example

```yaml
- name: Initialize distribution directory
  run: wst package init ./dist

- name: Create packages
  run: wst package create ./dist ./artifacts

- name: Generate checksums
  run: wst package checksum ./dist

- name: Verify packages
  run: wst package verify ./dist --checksums --integrity

- name: Upload artifacts
  uses: actions/upload-artifact@v2
  with:
    name: packages
    path: dist/
```

### GitLab CI Example

```yaml
package:
  stage: package
  script:
    - wst package init ./dist
    - wst package create ./dist ./artifacts
    - wst package checksum ./dist
    - wst package verify ./dist --checksums --integrity
  artifacts:
    paths:
      - dist/
```

## Related Documentation

- [Requirements: M8.F26 - Distribution Packaging](../../.kiro/specs/automation-refactor/milestones/m8-distribution/features/f26-packaging/requirements.md)
- [Design: M8.F26 - Distribution Packaging](../../.kiro/specs/automation-refactor/milestones/m8-distribution/features/f26-packaging/design.md)
- [Cross-Platform Builds Guide](./cross-platform-builds-guide.md)
- [CI/CD Integration Guide](./ci-cd-integration-guide.md)
