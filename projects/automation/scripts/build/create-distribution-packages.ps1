# Distribution Package Creation Script for workspace-tools
# This script creates distribution packages (.tar.gz, .zip) with checksums and signatures

param(
    [string]$SourceDir = "./target",
    [string]$OutputDir = "./dist",
    [string]$Version = "1.0.0",
    [switch]$IncludeSignatures = $false,
    [switch]$Verbose = $false
)

# Color output helpers
function Write-Success {
    param([string]$Message)
    Write-Host "✓ $Message" -ForegroundColor Green
}

function Write-Error-Custom {
    param([string]$Message)
    Write-Host "✗ $Message" -ForegroundColor Red
}

function Write-Info {
    param([string]$Message)
    Write-Host "ℹ $Message" -ForegroundColor Cyan
}

# Define package configurations
$Packages = @(
    @{
        name = "linux-x86_64"
        target = "x86_64-unknown-linux-gnu"
        binary = "wst"
        format = "tar.gz"
    }
    @{
        name = "linux-aarch64"
        target = "aarch64-unknown-linux-gnu"
        binary = "wst"
        format = "tar.gz"
    }
    @{
        name = "macos-x86_64"
        target = "x86_64-apple-darwin"
        binary = "wst"
        format = "tar.gz"
    }
    @{
        name = "macos-aarch64"
        target = "aarch64-apple-darwin"
        binary = "wst"
        format = "tar.gz"
    }
    @{
        name = "windows-x86_64"
        target = "x86_64-pc-windows-msvc"
        binary = "wst.exe"
        format = "zip"
    }
)

# Create output directory
if (-not (Test-Path $OutputDir)) {
    New-Item -ItemType Directory -Path $OutputDir | Out-Null
    Write-Success "Created output directory: $OutputDir"
}

# Create checksums directory
$ChecksumsDir = "$OutputDir/checksums"
if (-not (Test-Path $ChecksumsDir)) {
    New-Item -ItemType Directory -Path $ChecksumsDir | Out-Null
}

# Track results
$CreatedPackages = @()
$FailedPackages = @()

# Create packages
foreach ($Package in $Packages) {
    $PackageName = $Package.name
    $Target = $Package.target
    $Binary = $Package.binary
    $Format = $Package.format
    
    Write-Info "Creating package for $PackageName..."
    
    # Find binary
    $BinaryPath = "$SourceDir/$Target/release/$Binary"
    if (-not (Test-Path $BinaryPath)) {
        Write-Error-Custom "Binary not found: $BinaryPath"
        $FailedPackages += $PackageName
        continue
    }
    
    # Create temporary directory for packaging
    $TempDir = "$OutputDir/temp-$PackageName"
    if (Test-Path $TempDir) {
        Remove-Item -Recurse -Force $TempDir
    }
    New-Item -ItemType Directory -Path $TempDir | Out-Null
    
    # Copy binary and documentation
    Copy-Item -Path $BinaryPath -Destination "$TempDir/$Binary"
    
    # Create README for package
    $ReadmeContent = @"
# workspace-tools $Version - $PackageName

## Installation

1. Extract the archive:
   - Linux/macOS: tar -xzf workspace-tools-$Version-$PackageName.tar.gz
   - Windows: Unzip workspace-tools-$Version-$PackageName.zip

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
"@
    
    $ReadmeContent | Out-File -FilePath "$TempDir/README.md" -Encoding UTF8
    
    # Create package
    $PackageFileName = "workspace-tools-$Version-$PackageName"
    
    if ($Format -eq "tar.gz") {
        # Create tar.gz package
        $PackagePath = "$OutputDir/$PackageFileName.tar.gz"
        
        # Use tar command if available, otherwise use PowerShell
        try {
            Push-Location $OutputDir
            tar -czf "$PackageFileName.tar.gz" -C temp-$PackageName .
            Pop-Location
            Write-Success "Created: $PackagePath"
        } catch {
            Write-Error-Custom "Failed to create tar.gz: $_"
            $FailedPackages += $PackageName
            Remove-Item -Recurse -Force $TempDir
            continue
        }
    } else {
        # Create zip package
        $PackagePath = "$OutputDir/$PackageFileName.zip"
        
        try {
            Compress-Archive -Path "$TempDir/*" -DestinationPath $PackagePath -Force
            Write-Success "Created: $PackagePath"
        } catch {
            Write-Error-Custom "Failed to create zip: $_"
            $FailedPackages += $PackageName
            Remove-Item -Recurse -Force $TempDir
            continue
        }
    }
    
    # Calculate checksums
    $SHA256 = (Get-FileHash -Path $PackagePath -Algorithm SHA256).Hash
    $SHA512 = (Get-FileHash -Path $PackagePath -Algorithm SHA512).Hash
    $MD5 = (Get-FileHash -Path $PackagePath -Algorithm MD5).Hash
    
    # Save checksums
    $ChecksumFile = "$ChecksumsDir/$PackageFileName.sha256"
    "$SHA256  $PackageFileName.$Format" | Out-File -FilePath $ChecksumFile -Encoding UTF8
    Write-Success "Created checksum: $ChecksumFile"
    
    # Save all checksums to a single file
    $AllChecksumsFile = "$ChecksumsDir/CHECKSUMS.txt"
    "$SHA256  $PackageFileName.$Format" | Add-Content -Path $AllChecksumsFile
    
    # Create version metadata
    $MetadataFile = "$OutputDir/$PackageFileName.json"
    $Metadata = @{
        name = "workspace-tools"
        version = $Version
        platform = $PackageName
        filename = "$PackageFileName.$Format"
        size = (Get-Item $PackagePath).Length
        sha256 = $SHA256
        sha512 = $SHA512
        md5 = $MD5
        created = (Get-Date -Format "o")
    } | ConvertTo-Json
    
    $Metadata | Out-File -FilePath $MetadataFile -Encoding UTF8
    Write-Success "Created metadata: $MetadataFile"
    
    # Clean up temporary directory
    Remove-Item -Recurse -Force $TempDir
    
    $CreatedPackages += @{
        Package = $PackageName
        File = $PackagePath
        Size = (Get-Item $PackagePath).Length
        SHA256 = $SHA256
    }
}

# Create manifest file
$ManifestFile = "$OutputDir/MANIFEST.json"
$Manifest = @{
    name = "workspace-tools"
    version = $Version
    created = (Get-Date -Format "o")
    packages = @($CreatedPackages | ForEach-Object {
        @{
            platform = $_.Package
            filename = (Split-Path $_.File -Leaf)
            size = $_.Size
            sha256 = $_.SHA256
        }
    })
} | ConvertTo-Json -Depth 10

$Manifest | Out-File -FilePath $ManifestFile -Encoding UTF8
Write-Success "Created manifest: $ManifestFile"

# Print summary
Write-Info ""
Write-Info "Distribution Package Summary:"
Write-Info "============================="

if ($CreatedPackages.Count -gt 0) {
    Write-Success "Successfully created $($CreatedPackages.Count) package(s):"
    foreach ($Package in $CreatedPackages) {
        $SizeMB = [math]::Round($Package.Size / 1MB, 2)
        Write-Host "  - $($Package.Package): $SizeMB MB"
        Write-Host "    SHA256: $($Package.SHA256)"
    }
}

if ($FailedPackages.Count -gt 0) {
    Write-Error-Custom "Failed to create $($FailedPackages.Count) package(s):"
    foreach ($Failed in $FailedPackages) {
        Write-Host "  - $Failed"
    }
    exit 1
}

Write-Success "All packages created successfully!"
Write-Info "Packages location: $OutputDir"
Write-Info "Checksums location: $ChecksumsDir"
exit 0
