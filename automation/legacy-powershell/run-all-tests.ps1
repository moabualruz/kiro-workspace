# Test Runner Script
# Runs tests across all projects and aggregates results

param(
    [string]$ProjectFilter,
    [switch]$Verbose,
    [switch]$StopOnFailure
)

# Color output functions
function Write-Success { param($Message) Write-Host $Message -ForegroundColor Green }
function Write-Error { param($Message) Write-Host $Message -ForegroundColor Red }
function Write-Info { param($Message) Write-Host $Message -ForegroundColor Cyan }
function Write-Warning { param($Message) Write-Host $Message -ForegroundColor Yellow }

# Get workspace root
$WorkspaceRoot = Split-Path -Parent $PSScriptRoot
$ProjectsDir = Join-Path $WorkspaceRoot "projects"

Write-Info "=== Test Runner ==="
Write-Info ""

# Check projects directory exists
if (-not (Test-Path $ProjectsDir)) {
    Write-Error "Projects directory not found: $ProjectsDir"
    exit 1
}

# Discover all projects
function Get-AllProjects {
    param([string]$Path)
    
    $projects = @()
    
    # Check if current directory is a project (has package.json, Cargo.toml, etc.)
    $isProject = $false
    $projectType = $null
    
    if (Test-Path (Join-Path $Path "package.json")) {
        $isProject = $true
        $projectType = "node"
    } elseif (Test-Path (Join-Path $Path "Cargo.toml")) {
        $isProject = $true
        $projectType = "rust"
    } elseif (Test-Path (Join-Path $Path "go.mod")) {
        $isProject = $true
        $projectType = "go"
    } elseif (Test-Path (Join-Path $Path "requirements.txt")) {
        $isProject = $true
        $projectType = "python"
    } elseif (Test-Path (Join-Path $Path "build.gradle.kts")) {
        $isProject = $true
        $projectType = "gradle-kotlin"
    } elseif (Test-Path (Join-Path $Path "build.gradle")) {
        $isProject = $true
        $projectType = "gradle"
    } elseif (Test-Path (Join-Path $Path "pom.xml")) {
        $isProject = $true
        $projectType = "maven"
    } elseif (Test-Path (Join-Path $Path "composer.json")) {
        $isProject = $true
        $projectType = "php"
    } elseif (Test-Path (Join-Path $Path "pubspec.yaml")) {
        $isProject = $true
        $projectType = "flutter"
    }
    
    if ($isProject) {
        $projects += [PSCustomObject]@{
            Name = Split-Path -Leaf $Path
            Path = $Path
            Type = $projectType
        }
    } else {
        # Recursively search subdirectories
        $subdirs = Get-ChildItem -Path $Path -Directory -ErrorAction SilentlyContinue
        foreach ($subdir in $subdirs) {
            $projects += Get-AllProjects -Path $subdir.FullName
        }
    }
    
    return $projects
}

Write-Info "Discovering projects..."
$AllProjects = Get-AllProjects -Path $ProjectsDir

if ($AllProjects.Count -eq 0) {
    Write-Warning "No projects found in $ProjectsDir"
    exit 0
}

# Filter projects if specified
if ($ProjectFilter) {
    $AllProjects = $AllProjects | Where-Object { $_.Name -like "*$ProjectFilter*" }
    if ($AllProjects.Count -eq 0) {
        Write-Warning "No projects match filter: $ProjectFilter"
        exit 0
    }
}

Write-Success "Found $($AllProjects.Count) project(s)"
Write-Info ""

# Test results tracking
$Results = @()
$TotalProjects = $AllProjects.Count
$PassedProjects = 0
$FailedProjects = 0
$SkippedProjects = 0

# Run tests for each project
foreach ($project in $AllProjects) {
    Write-Info "========================================="
    Write-Info "Testing: $($project.Name)"
    Write-Info "Type: $($project.Type)"
    Write-Info "Path: $($project.Path)"
    Write-Info "========================================="
    
    Push-Location $project.Path
    
    $testCommand = $null
    $testPassed = $false
    $testOutput = ""
    $skipped = $false
    
    try {
        switch ($project.Type) {
            "node" {
                if (Test-Path "package.json") {
                    $packageJson = Get-Content "package.json" | ConvertFrom-Json
                    if ($packageJson.scripts.test) {
                        $testCommand = "npm test"
                        if ($Verbose) {
                            npm test
                        } else {
                            $testOutput = npm test 2>&1 | Out-String
                        }
                        $testPassed = ($LASTEXITCODE -eq 0)
                    } else {
                        Write-Warning "No test script found in package.json"
                        $skipped = $true
                    }
                }
            }
            "rust" {
                $testCommand = "cargo test"
                if ($Verbose) {
                    cargo test
                } else {
                    $testOutput = cargo test 2>&1 | Out-String
                }
                $testPassed = ($LASTEXITCODE -eq 0)
            }
            "go" {
                $testCommand = "go test ./..."
                if ($Verbose) {
                    go test ./...
                } else {
                    $testOutput = go test ./... 2>&1 | Out-String
                }
                $testPassed = ($LASTEXITCODE -eq 0)
            }
            "python" {
                # Try pytest first, then unittest
                if (Get-Command pytest -ErrorAction SilentlyContinue) {
                    $testCommand = "pytest"
                    if ($Verbose) {
                        pytest
                    } else {
                        $testOutput = pytest 2>&1 | Out-String
                    }
                    $testPassed = ($LASTEXITCODE -eq 0)
                } elseif (Test-Path "tests/") {
                    $testCommand = "python -m unittest discover"
                    if ($Verbose) {
                        python -m unittest discover
                    } else {
                        $testOutput = python -m unittest discover 2>&1 | Out-String
                    }
                    $testPassed = ($LASTEXITCODE -eq 0)
                } else {
                    Write-Warning "No test framework found (pytest or unittest)"
                    $skipped = $true
                }
            }
            "gradle-kotlin" {
                $testCommand = "./gradlew test"
                if ($Verbose) {
                    ./gradlew test
                } else {
                    $testOutput = ./gradlew test 2>&1 | Out-String
                }
                $testPassed = ($LASTEXITCODE -eq 0)
            }
            "gradle" {
                $testCommand = "./gradlew test"
                if ($Verbose) {
                    ./gradlew test
                } else {
                    $testOutput = ./gradlew test 2>&1 | Out-String
                }
                $testPassed = ($LASTEXITCODE -eq 0)
            }
            "maven" {
                $testCommand = "mvn test"
                if ($Verbose) {
                    mvn test
                } else {
                    $testOutput = mvn test 2>&1 | Out-String
                }
                $testPassed = ($LASTEXITCODE -eq 0)
            }
            "php" {
                if (Get-Command phpunit -ErrorAction SilentlyContinue) {
                    $testCommand = "phpunit"
                    if ($Verbose) {
                        phpunit
                    } else {
                        $testOutput = phpunit 2>&1 | Out-String
                    }
                    $testPassed = ($LASTEXITCODE -eq 0)
                } else {
                    Write-Warning "PHPUnit not found"
                    $skipped = $true
                }
            }
            "flutter" {
                $testCommand = "flutter test"
                if ($Verbose) {
                    flutter test
                } else {
                    $testOutput = flutter test 2>&1 | Out-String
                }
                $testPassed = ($LASTEXITCODE -eq 0)
            }
            default {
                Write-Warning "Unknown project type: $($project.Type)"
                $skipped = $true
            }
        }
    } catch {
        Write-Error "Error running tests: $_"
        $testPassed = $false
    }
    
    Pop-Location
    
    # Record result
    $result = [PSCustomObject]@{
        Project = $project.Name
        Type = $project.Type
        Command = $testCommand
        Passed = $testPassed
        Skipped = $skipped
        Output = $testOutput
    }
    $Results += $result
    
    # Update counters
    if ($skipped) {
        $SkippedProjects++
        Write-Warning "⊘ Skipped"
    } elseif ($testPassed) {
        $PassedProjects++
        Write-Success "✓ Passed"
    } else {
        $FailedProjects++
        Write-Error "✗ Failed"
        
        if (-not $Verbose -and $testOutput) {
            Write-Info ""
            Write-Info "Test output:"
            Write-Host $testOutput
        }
        
        if ($StopOnFailure) {
            Write-Error "Stopping due to test failure"
            break
        }
    }
    
    Write-Info ""
}

# Generate summary report
Write-Info "========================================="
Write-Info "Test Summary"
Write-Info "========================================="
Write-Info ""
Write-Info "Total projects: $TotalProjects"
Write-Success "Passed: $PassedProjects"
Write-Error "Failed: $FailedProjects"
Write-Warning "Skipped: $SkippedProjects"
Write-Info ""

if ($FailedProjects -gt 0) {
    Write-Info "Failed projects:"
    $Results | Where-Object { -not $_.Passed -and -not $_.Skipped } | ForEach-Object {
        Write-Error "  - $($_.Project) ($($_.Type))"
    }
    Write-Info ""
}

if ($SkippedProjects -gt 0) {
    Write-Info "Skipped projects:"
    $Results | Where-Object { $_.Skipped } | ForEach-Object {
        Write-Warning "  - $($_.Project) ($($_.Type))"
    }
    Write-Info ""
}

# Save detailed report
$reportPath = Join-Path $WorkspaceRoot "test-results-$(Get-Date -Format 'yyyyMMdd-HHmmss').json"
$Results | ConvertTo-Json -Depth 10 | Set-Content -Path $reportPath
Write-Info "Detailed report saved to: $reportPath"
Write-Info ""

# Exit with appropriate code
if ($FailedProjects -gt 0) {
    Write-Error "Tests failed in $FailedProjects project(s)"
    exit 1
} else {
    Write-Success "All tests passed!"
    exit 0
}
