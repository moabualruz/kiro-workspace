# Project Scaffolding Script
# Automates the creation of new projects from boilerplates

param(
    [string]$ProjectName,
    [string]$Technology,
    [string]$Location
)

# Color output functions
function Write-Success { param($Message) Write-Host $Message -ForegroundColor Green }
function Write-Error { param($Message) Write-Host $Message -ForegroundColor Red }
function Write-Info { param($Message) Write-Host $Message -ForegroundColor Cyan }
function Write-Warning { param($Message) Write-Host $Message -ForegroundColor Yellow }

# Get workspace root (script is in automation/ folder)
$WorkspaceRoot = Split-Path -Parent $PSScriptRoot
$BoilerplatesDir = Join-Path $WorkspaceRoot "boilerplates"
$ProjectsDir = Join-Path $WorkspaceRoot "projects"

Write-Info "=== Project Scaffolding Tool ==="
Write-Info ""

# Discover available boilerplates
if (-not (Test-Path $BoilerplatesDir)) {
    Write-Error "Boilerplates directory not found: $BoilerplatesDir"
    exit 1
}

$AvailableBoilerplates = Get-ChildItem -Path $BoilerplatesDir -Directory | Where-Object { $_.Name -ne ".gitkeep" }

if ($AvailableBoilerplates.Count -eq 0) {
    Write-Error "No boilerplates found in $BoilerplatesDir"
    exit 1
}

# Interactive technology selection if not provided
if (-not $Technology) {
    Write-Info "Available technologies:"
    for ($i = 0; $i -lt $AvailableBoilerplates.Count; $i++) {
        Write-Host "  [$($i + 1)] $($AvailableBoilerplates[$i].Name)"
    }
    Write-Host ""
    
    do {
        $selection = Read-Host "Select technology (1-$($AvailableBoilerplates.Count))"
        $selectionNum = [int]$selection
    } while ($selectionNum -lt 1 -or $selectionNum -gt $AvailableBoilerplates.Count)
    
    $Technology = $AvailableBoilerplates[$selectionNum - 1].Name
}

# Validate technology exists
$BoilerplatePath = Join-Path $BoilerplatesDir $Technology
if (-not (Test-Path $BoilerplatePath)) {
    Write-Error "Boilerplate not found: $Technology"
    Write-Info "Available boilerplates:"
    $AvailableBoilerplates | ForEach-Object { Write-Host "  - $($_.Name)" }
    exit 1
}

Write-Success "Selected technology: $Technology"

# Interactive project name if not provided
if (-not $ProjectName) {
    $ProjectName = Read-Host "Enter project name (kebab-case recommended)"
}

# Validate project name
if ([string]::IsNullOrWhiteSpace($ProjectName)) {
    Write-Error "Project name cannot be empty"
    exit 1
}

Write-Success "Project name: $ProjectName"

# Interactive location selection if not provided
if (-not $Location) {
    Write-Info ""
    Write-Info "Project location options:"
    Write-Host "  [1] projects/$ProjectName/ (standalone project)"
    Write-Host "  [2] projects/<product-name>/$ProjectName/ (grouped project)"
    Write-Host ""
    
    $locChoice = Read-Host "Select location (1-2)"
    
    if ($locChoice -eq "2") {
        $ProductName = Read-Host "Enter product name"
        $Location = "projects/$ProductName/$ProjectName"
    } else {
        $Location = "projects/$ProjectName"
    }
}

$TargetPath = Join-Path $WorkspaceRoot $Location

# Check if target already exists
if (Test-Path $TargetPath) {
    Write-Error "Target directory already exists: $TargetPath"
    $overwrite = Read-Host "Overwrite? (yes/no)"
    if ($overwrite -ne "yes") {
        Write-Info "Aborted."
        exit 0
    }
    Remove-Item -Path $TargetPath -Recurse -Force
}

Write-Info ""
Write-Info "Creating project at: $Location"

# Create target directory
try {
    New-Item -Path $TargetPath -ItemType Directory -Force | Out-Null
    Write-Success "✓ Created directory"
} catch {
    Write-Error "Failed to create directory: $_"
    exit 1
}

# Copy boilerplate
try {
    Write-Info "Copying boilerplate files..."
    Copy-Item -Path "$BoilerplatePath\*" -Destination $TargetPath -Recurse -Force
    Write-Success "✓ Copied boilerplate files"
} catch {
    Write-Error "Failed to copy boilerplate: $_"
    exit 1
}

# Replace placeholders in files
Write-Info "Replacing placeholders..."
$PlaceholderMap = @{
    "{{PROJECT_NAME}}" = $ProjectName
    "{{project-name}}" = $ProjectName
    "{{ProjectName}}" = ($ProjectName -replace '-','')
    "{{project_name}}" = ($ProjectName -replace '-','_')
}

$FilesToProcess = Get-ChildItem -Path $TargetPath -File -Recurse | Where-Object { 
    $_.Extension -match '\.(md|json|yaml|yml|toml|ts|js|py|rs|go|kt|java|php|dart|txt|sh|ps1|gradle|xml)$'
}

foreach ($file in $FilesToProcess) {
    try {
        $content = Get-Content -Path $file.FullName -Raw -ErrorAction Stop
        $modified = $false
        
        foreach ($placeholder in $PlaceholderMap.Keys) {
            if ($content -match [regex]::Escape($placeholder)) {
                $content = $content -replace [regex]::Escape($placeholder), $PlaceholderMap[$placeholder]
                $modified = $true
            }
        }
        
        if ($modified) {
            Set-Content -Path $file.FullName -Value $content -NoNewline
        }
    } catch {
        Write-Warning "Could not process file: $($file.Name)"
    }
}

Write-Success "✓ Replaced placeholders"

# Create .kiro/specs/<project-name>/ directory
$SpecsDir = Join-Path $WorkspaceRoot ".kiro\specs\$ProjectName"
try {
    New-Item -Path $SpecsDir -ItemType Directory -Force | Out-Null
    New-Item -Path "$SpecsDir\context" -ItemType Directory -Force | Out-Null
    
    # Create placeholder files
    @"
# $ProjectName - Requirements

This file will contain the requirements for features in this project.
"@ | Set-Content -Path "$SpecsDir\requirements.md"

    @"
# $ProjectName - Design

This file will contain the design documentation for features in this project.
"@ | Set-Content -Path "$SpecsDir\design.md"

    @"
# $ProjectName - Tasks

This file will contain the implementation tasks for features in this project.
"@ | Set-Content -Path "$SpecsDir\tasks.md"

    @"
# $ProjectName - Overview

Add project-specific context and guidelines here for AI assistance.
"@ | Set-Content -Path "$SpecsDir\context\overview.md"

    Write-Success "✓ Created .kiro/specs/$ProjectName/ directory"
} catch {
    Write-Warning "Could not create specs directory: $_"
}

# Initialize git repository
Write-Info "Initializing git repository..."
Push-Location $TargetPath
try {
    $gitCheck = git rev-parse --git-dir 2>&1
    if ($LASTEXITCODE -ne 0) {
        git init 2>&1 | Out-Null
        if ($LASTEXITCODE -eq 0) {
            Write-Success "✓ Initialized git repository"
        } else {
            Write-Warning "Git initialization failed"
        }
    } else {
        Write-Info "Git repository already exists"
    }
} catch {
    Write-Warning "Git not available or initialization failed"
}
Pop-Location

# Install dependencies
Write-Info ""
Write-Info "Installing dependencies..."
Push-Location $TargetPath

$installed = $false

# Detect and install based on technology
if (Test-Path "package.json") {
    Write-Info "Detected Node.js project, installing npm dependencies..."
    npm install 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ Installed npm dependencies"
        $installed = $true
    } else {
        Write-Warning "npm install failed"
    }
} elseif (Test-Path "requirements.txt") {
    Write-Info "Detected Python project, installing pip dependencies..."
    pip install -r requirements.txt 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ Installed pip dependencies"
        $installed = $true
    } else {
        Write-Warning "pip install failed"
    }
} elseif (Test-Path "Cargo.toml") {
    Write-Info "Detected Rust project, building with cargo..."
    cargo build 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ Built Rust project"
        $installed = $true
    } else {
        Write-Warning "cargo build failed"
    }
} elseif (Test-Path "go.mod") {
    Write-Info "Detected Go project, downloading dependencies..."
    go mod download 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ Downloaded Go dependencies"
        $installed = $true
    } else {
        Write-Warning "go mod download failed"
    }
} elseif (Test-Path "build.gradle.kts" -or Test-Path "build.gradle") {
    Write-Info "Detected Gradle project, building..."
    ./gradlew build -x test 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ Built Gradle project"
        $installed = $true
    } else {
        Write-Warning "gradle build failed"
    }
} elseif (Test-Path "pom.xml") {
    Write-Info "Detected Maven project, building..."
    mvn install -DskipTests 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ Built Maven project"
        $installed = $true
    } else {
        Write-Warning "mvn install failed"
    }
} elseif (Test-Path "composer.json") {
    Write-Info "Detected PHP project, installing composer dependencies..."
    composer install 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ Installed composer dependencies"
        $installed = $true
    } else {
        Write-Warning "composer install failed"
    }
} elseif (Test-Path "pubspec.yaml") {
    Write-Info "Detected Flutter/Dart project, getting dependencies..."
    flutter pub get 2>&1 | Out-Null
    if ($LASTEXITCODE -eq 0) {
        Write-Success "✓ Got Flutter dependencies"
        $installed = $true
    } else {
        Write-Warning "flutter pub get failed"
    }
}

if (-not $installed) {
    Write-Info "No dependency manager detected, skipping installation"
}

Pop-Location

# Run initial tests
Write-Info ""
$runTests = Read-Host "Run initial tests? (yes/no)"
if ($runTests -eq "yes") {
    Write-Info "Running tests..."
    Push-Location $TargetPath
    
    $testsPassed = $false
    
    if (Test-Path "package.json") {
        npm test 2>&1 | Out-Null
        $testsPassed = ($LASTEXITCODE -eq 0)
    } elseif (Test-Path "pytest.ini" -or Test-Path "tests/") {
        pytest 2>&1 | Out-Null
        $testsPassed = ($LASTEXITCODE -eq 0)
    } elseif (Test-Path "Cargo.toml") {
        cargo test 2>&1 | Out-Null
        $testsPassed = ($LASTEXITCODE -eq 0)
    } elseif (Test-Path "go.mod") {
        go test ./... 2>&1 | Out-Null
        $testsPassed = ($LASTEXITCODE -eq 0)
    }
    
    if ($testsPassed) {
        Write-Success "✓ Tests passed"
    } else {
        Write-Warning "Tests failed or no tests found"
    }
    
    Pop-Location
}

# Generate README if it doesn't exist
$readmePath = Join-Path $TargetPath "README.md"
if (-not (Test-Path $readmePath)) {
    Write-Info "Generating README..."
    @"
# $ProjectName

Project created from $Technology boilerplate.

## Setup

Dependencies have been installed. See the boilerplate documentation for specific setup instructions.

## Development

Refer to the boilerplate README for development commands and guidelines.

## Architecture

This project follows hexagonal architecture principles. See `/best-practices/architecture/` for details.

"@ | Set-Content -Path $readmePath
    Write-Success "✓ Generated README.md"
}

# Summary
Write-Info ""
Write-Success "========================================="
Write-Success "Project scaffolding complete!"
Write-Success "========================================="
Write-Info ""
Write-Info "Project: $ProjectName"
Write-Info "Technology: $Technology"
Write-Info "Location: $Location"
Write-Info ""
Write-Info "Next steps:"
Write-Info "  1. cd $Location"
Write-Info "  2. Review the README.md"
Write-Info "  3. Start developing!"
Write-Info ""
Write-Info "Specs directory: .kiro/specs/$ProjectName/"
Write-Info ""
