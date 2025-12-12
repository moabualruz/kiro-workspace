# Create README.md and CHANGELOG.md for all crates

$date = Get-Date -Format "yyyy-MM-dd"

function Get-CrateInfo {
    param([string]$CratePath)
    
    $cargoToml = Join-Path $CratePath "Cargo.toml"
    $content = Get-Content $cargoToml -Raw
    
    # Extract name
    $nameMatch = [regex]::Match($content, 'name\s*=\s*"([^"]+)"')
    $name = $nameMatch.Groups[1].Value
    
    # Extract description
    $descMatch = [regex]::Match($content, 'description\s*=\s*"([^"]+)"')
    $description = $descMatch.Groups[1].Value
    
    return @{
        Name = $name
        Description = $description
    }
}

function Create-README {
    param(
        [string]$CratePath,
        [string]$CrateName,
        [string]$Description
    )
    
    $readmePath = Join-Path $CratePath "README.md"
    $snakeName = $CrateName -replace '-', '_'
    
    $content = @"
# $CrateName

$Description

## Features

- Feature 1
- Feature 2
- Feature 3

## Installation

Add to your ``Cargo.toml``:

``````toml
[dependencies]
$CrateName = "0.1"
``````

## Usage

``````rust
use ${snakeName}::*;

// Your code here
``````

## Documentation

For more information, see the [documentation](https://docs.rs/$CrateName).

## License

MIT
"@
    
    Set-Content -Path $readmePath -Value $content
    Write-Host "✓ Created README.md for $CrateName" -ForegroundColor Green
}

function Create-CHANGELOG {
    param(
        [string]$CratePath,
        [string]$CrateName
    )
    
    $changelogPath = Join-Path $CratePath "CHANGELOG.md"
    
    $content = @"
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - $date

### Added

- Initial release

### Changed

- N/A

### Fixed

- N/A

### Removed

- N/A

### Deprecated

- N/A

### Security

- N/A
"@
    
    Set-Content -Path $changelogPath -Value $content
    Write-Host "✓ Created CHANGELOG.md for $CrateName" -ForegroundColor Green
}

# Main
Write-Host "Creating README.md and CHANGELOG.md for all crates..." -ForegroundColor Cyan
Write-Host ""

$cratesDir = Join-Path (Get-Location) "crates"
$count = 0

Get-ChildItem $cratesDir -Directory | ForEach-Object {
    $cratePath = $_.FullName
    $info = Get-CrateInfo $cratePath
    
    # Check if files already exist
    $readmeExists = Test-Path (Join-Path $cratePath "README.md")
    $changelogExists = Test-Path (Join-Path $cratePath "CHANGELOG.md")
    
    if (-not $readmeExists) {
        Create-README $cratePath $info.Name $info.Description
    } else {
        Write-Host "⊘ README.md already exists for $($info.Name)" -ForegroundColor Yellow
    }
    
    if (-not $changelogExists) {
        Create-CHANGELOG $cratePath $info.Name
    } else {
        Write-Host "⊘ CHANGELOG.md already exists for $($info.Name)" -ForegroundColor Yellow
    }
    
    $count++
}

Write-Host ""
Write-Host "Created files for $count crates" -ForegroundColor Green
