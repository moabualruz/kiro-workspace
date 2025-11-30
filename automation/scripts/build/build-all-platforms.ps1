# Cross-Platform Build Automation Script for workspace-tools
# This script builds binaries for all supported platforms
# Supports: Linux (x86_64, aarch64), macOS (x86_64, aarch64), Windows (x86_64)

param(
    [string]$Target = "all",
    [switch]$Release = $false,
    [switch]$Verbose = $false,
    [string]$OutputDir = "./dist"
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

# Define all supported targets
$Targets = @{
    "linux-x86_64" = @{
        triple = "x86_64-unknown-linux-gnu"
        os = "linux"
        arch = "x86_64"
        extension = ""
    }
    "linux-aarch64" = @{
        triple = "aarch64-unknown-linux-gnu"
        os = "linux"
        arch = "aarch64"
        extension = ""
    }
    "macos-x86_64" = @{
        triple = "x86_64-apple-darwin"
        os = "macos"
        arch = "x86_64"
        extension = ""
    }
    "macos-aarch64" = @{
        triple = "aarch64-apple-darwin"
        os = "macos"
        arch = "aarch64"
        extension = ""
    }
    "windows-x86_64" = @{
        triple = "x86_64-pc-windows-msvc"
        os = "windows"
        arch = "x86_64"
        extension = ".exe"
    }
}

# Validate target
if ($Target -ne "all" -and -not $Targets.ContainsKey($Target)) {
    Write-Error-Custom "Unknown target: $Target"
    Write-Info "Available targets: $(($Targets.Keys | Sort-Object) -join ', ')"
    exit 1
}

# Create output directory
if (-not (Test-Path $OutputDir)) {
    New-Item -ItemType Directory -Path $OutputDir | Out-Null
    Write-Success "Created output directory: $OutputDir"
}

# Determine which targets to build
$TargetsToBuild = if ($Target -eq "all") {
    $Targets.Keys | Sort-Object
} else {
    @($Target)
}

# Build configuration
$BuildArgs = @("build")
if ($Release) {
    $BuildArgs += "--release"
}
if ($Verbose) {
    $BuildArgs += "--verbose"
}

# Track build results
$BuildResults = @()
$FailedBuilds = @()

# Build each target
foreach ($TargetName in $TargetsToBuild) {
    $TargetInfo = $Targets[$TargetName]
    $Triple = $TargetInfo.triple
    $OS = $TargetInfo.os
    $Arch = $TargetInfo.arch
    $Extension = $TargetInfo.extension
    
    Write-Info "Building for $TargetName ($Triple)..."
    
    # Check if target is installed
    $InstalledTargets = rustup target list | Select-String "installed"
    if ($InstalledTargets -notmatch $Triple) {
        Write-Info "Installing target: $Triple"
        rustup target add $Triple
        if ($LASTEXITCODE -ne 0) {
            Write-Error-Custom "Failed to install target: $Triple"
            $FailedBuilds += $TargetName
            continue
        }
    }
    
    # Build for target
    $BuildCommand = @("cargo") + $BuildArgs + @("--target", $Triple)
    
    if ($Verbose) {
        Write-Info "Running: $($BuildCommand -join ' ')"
    }
    
    & $BuildCommand[0] @BuildCommand[1..($BuildCommand.Length-1)]
    
    if ($LASTEXITCODE -ne 0) {
        Write-Error-Custom "Build failed for $TargetName"
        $FailedBuilds += $TargetName
        continue
    }
    
    # Copy binary to output directory
    $ProfileDir = if ($Release) { "release" } else { "debug" }
    $BinaryName = "wst$Extension"
    $SourceBinary = "./target/$Triple/$ProfileDir/$BinaryName"
    $DestBinary = "$OutputDir/wst-$TargetName$Extension"
    
    if (Test-Path $SourceBinary) {
        Copy-Item -Path $SourceBinary -Destination $DestBinary -Force
        Write-Success "Built: $DestBinary"
        $BuildResults += @{
            Target = $TargetName
            Binary = $DestBinary
            Size = (Get-Item $DestBinary).Length
        }
    } else {
        Write-Error-Custom "Binary not found: $SourceBinary"
        $FailedBuilds += $TargetName
    }
}

# Print summary
Write-Info ""
Write-Info "Build Summary:"
Write-Info "=============="

if ($BuildResults.Count -gt 0) {
    Write-Success "Successfully built $($BuildResults.Count) target(s):"
    foreach ($Result in $BuildResults) {
        $SizeMB = [math]::Round($Result.Size / 1MB, 2)
        Write-Host "  - $($Result.Target): $($Result.Binary) ($SizeMB MB)"
    }
}

if ($FailedBuilds.Count -gt 0) {
    Write-Error-Custom "Failed to build $($FailedBuilds.Count) target(s):"
    foreach ($Failed in $FailedBuilds) {
        Write-Host "  - $Failed"
    }
    exit 1
}

Write-Success "All builds completed successfully!"
exit 0
