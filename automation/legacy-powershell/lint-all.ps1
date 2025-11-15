# Linting Script
# Runs linters across all projects and aggregates results

param(
    [string]$ProjectFilter,
    [switch]$Fix,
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

Write-Info "=== Linting Tool ==="
Write-Info ""

if ($Fix) {
    Write-Warning "Auto-fix mode enabled"
    Write-Info ""
}

# Check projects directory exists
if (-not (Test-Path $ProjectsDir)) {
    Write-Error "Projects directory not found: $ProjectsDir"
    exit 1
}

# Discover all projects
function Get-AllProjects {
    param([string]$Path)
    
    $projects = @()
    
    # Check if current directory is a project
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
    } elseif (Test-Path (Join-Path $Path "requirements.txt") -or (Test-Path (Join-Path $Path "pyproject.toml"))) {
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

# Linting results tracking
$Results = @()
$TotalProjects = $AllProjects.Count
$PassedProjects = 0
$FailedProjects = 0
$SkippedProjects = 0
$FixedProjects = 0

# Run linter for each project
foreach ($project in $AllProjects) {
    Write-Info "========================================="
    Write-Info "Linting: $($project.Name)"
    Write-Info "Type: $($project.Type)"
    Write-Info "Path: $($project.Path)"
    Write-Info "========================================="
    
    Push-Location $project.Path
    
    $lintCommand = $null
    $lintPassed = $false
    $lintOutput = ""
    $skipped = $false
    $fixed = $false
    
    try {
        switch ($project.Type) {
            "node" {
                # Check for ESLint
                if (Test-Path ".eslintrc.json" -or Test-Path ".eslintrc.js" -or Test-Path ".eslintrc.cjs") {
                    if ($Fix) {
                        $lintCommand = "npx eslint . --fix"
                        if ($Verbose) {
                            npx eslint . --fix
                        } else {
                            $lintOutput = npx eslint . --fix 2>&1 | Out-String
                        }
                        $fixed = ($LASTEXITCODE -eq 0)
                        $lintPassed = $true
                    } else {
                        $lintCommand = "npx eslint ."
                        if ($Verbose) {
                            npx eslint .
                        } else {
                            $lintOutput = npx eslint . 2>&1 | Out-String
                        }
                        $lintPassed = ($LASTEXITCODE -eq 0)
                    }
                } else {
                    Write-Warning "No ESLint configuration found"
                    $skipped = $true
                }
            }
            "rust" {
                if ($Fix) {
                    $lintCommand = "cargo clippy --fix --allow-dirty"
                    if ($Verbose) {
                        cargo clippy --fix --allow-dirty
                    } else {
                        $lintOutput = cargo clippy --fix --allow-dirty 2>&1 | Out-String
                    }
                    $fixed = ($LASTEXITCODE -eq 0)
                    $lintPassed = $true
                } else {
                    $lintCommand = "cargo clippy -- -D warnings"
                    if ($Verbose) {
                        cargo clippy -- -D warnings
                    } else {
                        $lintOutput = cargo clippy -- -D warnings 2>&1 | Out-String
                    }
                    $lintPassed = ($LASTEXITCODE -eq 0)
                }
            }
            "go" {
                # Check for golangci-lint
                if (Get-Command golangci-lint -ErrorAction SilentlyContinue) {
                    if ($Fix) {
                        $lintCommand = "golangci-lint run --fix"
                        if ($Verbose) {
                            golangci-lint run --fix
                        } else {
                            $lintOutput = golangci-lint run --fix 2>&1 | Out-String
                        }
                        $fixed = ($LASTEXITCODE -eq 0)
                        $lintPassed = $true
                    } else {
                        $lintCommand = "golangci-lint run"
                        if ($Verbose) {
                            golangci-lint run
                        } else {
                            $lintOutput = golangci-lint run 2>&1 | Out-String
                        }
                        $lintPassed = ($LASTEXITCODE -eq 0)
                    }
                } else {
                    # Fallback to go vet
                    $lintCommand = "go vet ./..."
                    if ($Verbose) {
                        go vet ./...
                    } else {
                        $lintOutput = go vet ./... 2>&1 | Out-String
                    }
                    $lintPassed = ($LASTEXITCODE -eq 0)
                }
            }
            "python" {
                # Try multiple linters
                $linters = @()
                
                if (Get-Command pylint -ErrorAction SilentlyContinue) {
                    $linters += "pylint"
                }
                if (Get-Command flake8 -ErrorAction SilentlyContinue) {
                    $linters += "flake8"
                }
                if (Get-Command mypy -ErrorAction SilentlyContinue) {
                    $linters += "mypy"
                }
                
                if ($linters.Count -eq 0) {
                    Write-Warning "No Python linters found (pylint, flake8, mypy)"
                    $skipped = $true
                } else {
                    $allPassed = $true
                    
                    foreach ($linter in $linters) {
                        Write-Info "Running $linter..."
                        
                        if ($linter -eq "pylint") {
                            $lintCommand = "pylint **/*.py"
                            if ($Verbose) {
                                pylint **/*.py
                            } else {
                                $output = pylint **/*.py 2>&1 | Out-String
                                $lintOutput += "`n=== $linter ===`n$output"
                            }
                        } elseif ($linter -eq "flake8") {
                            $lintCommand = "flake8 ."
                            if ($Verbose) {
                                flake8 .
                            } else {
                                $output = flake8 . 2>&1 | Out-String
                                $lintOutput += "`n=== $linter ===`n$output"
                            }
                        } elseif ($linter -eq "mypy") {
                            $lintCommand = "mypy ."
                            if ($Verbose) {
                                mypy .
                            } else {
                                $output = mypy . 2>&1 | Out-String
                                $lintOutput += "`n=== $linter ===`n$output"
                            }
                        }
                        
                        if ($LASTEXITCODE -ne 0) {
                            $allPassed = $false
                        }
                    }
                    
                    $lintPassed = $allPassed
                }
            }
            "gradle-kotlin" {
                # Check for ktlint
                if (Test-Path "build.gradle.kts") {
                    $buildContent = Get-Content "build.gradle.kts" -Raw
                    if ($buildContent -match "ktlint") {
                        if ($Fix) {
                            $lintCommand = "./gradlew ktlintFormat"
                            if ($Verbose) {
                                ./gradlew ktlintFormat
                            } else {
                                $lintOutput = ./gradlew ktlintFormat 2>&1 | Out-String
                            }
                            $fixed = ($LASTEXITCODE -eq 0)
                            $lintPassed = $true
                        } else {
                            $lintCommand = "./gradlew ktlintCheck"
                            if ($Verbose) {
                                ./gradlew ktlintCheck
                            } else {
                                $lintOutput = ./gradlew ktlintCheck 2>&1 | Out-String
                            }
                            $lintPassed = ($LASTEXITCODE -eq 0)
                        }
                    } else {
                        Write-Warning "ktlint not configured in build.gradle.kts"
                        $skipped = $true
                    }
                }
            }
            "gradle" {
                # Check for checkstyle
                if (Test-Path "build.gradle") {
                    $buildContent = Get-Content "build.gradle" -Raw
                    if ($buildContent -match "checkstyle") {
                        $lintCommand = "./gradlew checkstyleMain"
                        if ($Verbose) {
                            ./gradlew checkstyleMain
                        } else {
                            $lintOutput = ./gradlew checkstyleMain 2>&1 | Out-String
                        }
                        $lintPassed = ($LASTEXITCODE -eq 0)
                    } else {
                        Write-Warning "checkstyle not configured in build.gradle"
                        $skipped = $true
                    }
                }
            }
            "maven" {
                # Check for checkstyle
                if (Test-Path "pom.xml") {
                    $pomContent = Get-Content "pom.xml" -Raw
                    if ($pomContent -match "maven-checkstyle-plugin") {
                        $lintCommand = "mvn checkstyle:check"
                        if ($Verbose) {
                            mvn checkstyle:check
                        } else {
                            $lintOutput = mvn checkstyle:check 2>&1 | Out-String
                        }
                        $lintPassed = ($LASTEXITCODE -eq 0)
                    } else {
                        Write-Warning "checkstyle not configured in pom.xml"
                        $skipped = $true
                    }
                }
            }
            "php" {
                # Check for PHP CS Fixer or PHP_CodeSniffer
                if (Get-Command php-cs-fixer -ErrorAction SilentlyContinue) {
                    if ($Fix) {
                        $lintCommand = "php-cs-fixer fix"
                        if ($Verbose) {
                            php-cs-fixer fix
                        } else {
                            $lintOutput = php-cs-fixer fix 2>&1 | Out-String
                        }
                        $fixed = ($LASTEXITCODE -eq 0)
                        $lintPassed = $true
                    } else {
                        $lintCommand = "php-cs-fixer fix --dry-run"
                        if ($Verbose) {
                            php-cs-fixer fix --dry-run
                        } else {
                            $lintOutput = php-cs-fixer fix --dry-run 2>&1 | Out-String
                        }
                        $lintPassed = ($LASTEXITCODE -eq 0)
                    }
                } elseif (Get-Command phpcs -ErrorAction SilentlyContinue) {
                    $lintCommand = "phpcs"
                    if ($Verbose) {
                        phpcs
                    } else {
                        $lintOutput = phpcs 2>&1 | Out-String
                    }
                    $lintPassed = ($LASTEXITCODE -eq 0)
                } else {
                    Write-Warning "No PHP linters found (php-cs-fixer, phpcs)"
                    $skipped = $true
                }
            }
            "flutter" {
                $lintCommand = "dart analyze"
                if ($Verbose) {
                    dart analyze
                } else {
                    $lintOutput = dart analyze 2>&1 | Out-String
                }
                $lintPassed = ($LASTEXITCODE -eq 0)
            }
            default {
                Write-Warning "Unknown project type: $($project.Type)"
                $skipped = $true
            }
        }
    } catch {
        Write-Error "Error running linter: $_"
        $lintPassed = $false
    }
    
    Pop-Location
    
    # Record result
    $result = [PSCustomObject]@{
        Project = $project.Name
        Type = $project.Type
        Command = $lintCommand
        Passed = $lintPassed
        Fixed = $fixed
        Skipped = $skipped
        Output = $lintOutput
    }
    $Results += $result
    
    # Update counters
    if ($skipped) {
        $SkippedProjects++
        Write-Warning "⊘ Skipped"
    } elseif ($fixed) {
        $FixedProjects++
        Write-Success "✓ Fixed"
    } elseif ($lintPassed) {
        $PassedProjects++
        Write-Success "✓ Passed"
    } else {
        $FailedProjects++
        Write-Error "✗ Failed"
        
        if (-not $Verbose -and $lintOutput) {
            Write-Info ""
            Write-Info "Linter output:"
            Write-Host $lintOutput
        }
        
        if ($StopOnFailure) {
            Write-Error "Stopping due to linting failure"
            break
        }
    }
    
    Write-Info ""
}

# Generate summary report
Write-Info "========================================="
Write-Info "Linting Summary"
Write-Info "========================================="
Write-Info ""
Write-Info "Total projects: $TotalProjects"
Write-Success "Passed: $PassedProjects"
if ($Fix) {
    Write-Success "Fixed: $FixedProjects"
}
Write-Error "Failed: $FailedProjects"
Write-Warning "Skipped: $SkippedProjects"
Write-Info ""

if ($FailedProjects -gt 0) {
    Write-Info "Failed projects:"
    $Results | Where-Object { -not $_.Passed -and -not $_.Skipped -and -not $_.Fixed } | ForEach-Object {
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
$reportPath = Join-Path $WorkspaceRoot "lint-results-$(Get-Date -Format 'yyyyMMdd-HHmmss').json"
$Results | ConvertTo-Json -Depth 10 | Set-Content -Path $reportPath
Write-Info "Detailed report saved to: $reportPath"
Write-Info ""

# Exit with appropriate code
if ($FailedProjects -gt 0) {
    Write-Error "Linting failed in $FailedProjects project(s)"
    exit 1
} else {
    Write-Success "All linting checks passed!"
    exit 0
}
