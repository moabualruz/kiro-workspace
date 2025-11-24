# Documentation Link Validation Script
# Purpose: Validate all markdown links in documentation directories
# Usage: .\validate-documentation-links.ps1

param(
    [string]$OutputFile = ".kiro/validation-report.md",
    [switch]$Verbose = $false
)

# Configuration
$DocumentationDirs = @(
    ".kiro/steering",
    "best-practices",
    "knowledge-base",
    "templates",
    "checklists",
    "style-guides",
    "operations"
)

$MarkdownExtension = "*.md"

# Data structures
$allFiles = @{}
$allLinks = @()
$brokenLinks = @()
$circularReferences = @()
$orphanedFiles = @()
$referenceGraph = @{}

# Helper function to resolve relative paths
function Resolve-RelativePath {
    param(
        [string]$BasePath,
        [string]$LinkPath
    )
    
    # Skip external URLs
    if ($LinkPath -match "^https?://") {
        return $null
    }
    
    # Skip anchor-only links
    if ($LinkPath -match "^#") {
        return $null
    }
    
    # Get directory of the base file
    $baseDir = Split-Path -Parent $BasePath
    
    # Combine paths
    $resolvedPath = Join-Path $baseDir $LinkPath
    
    # Normalize path
    $resolvedPath = [System.IO.Path]::GetFullPath($resolvedPath)
    
    # Convert to relative path from workspace root
    $workspaceRoot = Get-Location
    $relativePath = Resolve-Path -Path $resolvedPath -Relative -ErrorAction SilentlyContinue
    
    if ($null -eq $relativePath) {
        return $null
    }
    
    # Remove leading ".\"
    $relativePath = $relativePath -replace "^\.\\"
    
    return $relativePath
}

# Helper function to extract markdown links
function Extract-MarkdownLinks {
    param(
        [string]$FilePath,
        [string]$Content
    )
    
    $links = @()
    $lineNumber = 0
    
    foreach ($line in $Content -split "`n") {
        $lineNumber++
        
        # Match markdown links: [text](path)
        $pattern = '\[([^\]]+)\]\(([^)]+)\)'
        $matches = [regex]::Matches($line, $pattern)
        
        foreach ($match in $matches) {
            $linkText = $match.Groups[1].Value
            $linkTarget = $match.Groups[2].Value
            
            $links += @{
                File = $FilePath
                Line = $lineNumber
                Text = $linkText
                Target = $linkTarget
            }
        }
    }
    
    return $links
}

# Helper function to detect cycles in graph
function Detect-Cycles {
    param(
        [hashtable]$Graph
    )
    
    $cycles = @()
    $visited = @{}
    $recursionStack = @{}
    
    function DFS {
        param(
            [string]$Node,
            [array]$Path
        )
        
        $visited[$Node] = $true
        $recursionStack[$Node] = $true
        $newPath = $Path + @($Node)
        
        if ($Graph.ContainsKey($Node)) {
            foreach ($neighbor in $Graph[$Node]) {
                if ($recursionStack.ContainsKey($neighbor) -and $recursionStack[$neighbor]) {
                    # Found a cycle
                    $cycleStart = $newPath.IndexOf($neighbor)
                    $cycle = $newPath[$cycleStart..($newPath.Count - 1)]
                    $cycles += @($cycle)
                }
                elseif (-not $visited.ContainsKey($neighbor)) {
                    DFS -Node $neighbor -Path $newPath
                }
            }
        }
        
        $recursionStack.Remove($Node)
    }
    
    foreach ($node in $Graph.Keys) {
        if (-not $visited.ContainsKey($node)) {
            DFS -Node $node -Path @()
        }
    }
    
    return $cycles
}

Write-Host "Starting documentation link validation..." -ForegroundColor Green

# Step 1: Identify all markdown files
Write-Host "Step 1: Identifying all markdown files..." -ForegroundColor Cyan
foreach ($dir in $DocumentationDirs) {
    if (Test-Path $dir) {
        $files = Get-ChildItem -Path $dir -Filter $MarkdownExtension -Recurse -ErrorAction SilentlyContinue
        foreach ($file in $files) {
            $relativePath = Resolve-Path -Path $file.FullName -Relative
            $relativePath = $relativePath -replace "^\.\\"
            $allFiles[$relativePath] = $file.FullName
            
            if ($Verbose) {
                Write-Host "  Found: $relativePath"
            }
        }
    }
}

Write-Host "  Total files found: $($allFiles.Count)" -ForegroundColor Green

# Step 2: Extract all links
Write-Host "Step 2: Extracting all markdown links..." -ForegroundColor Cyan
foreach ($filePath in $allFiles.Keys) {
    $content = Get-Content -Path $allFiles[$filePath] -Raw -ErrorAction SilentlyContinue
    if ($null -ne $content) {
        $links = Extract-MarkdownLinks -FilePath $filePath -Content $content
        $allLinks += $links
    }
}

Write-Host "  Total links found: $($allLinks.Count)" -ForegroundColor Green

# Step 3: Validate each link
Write-Host "Step 3: Validating each link..." -ForegroundColor Cyan
foreach ($link in $allLinks) {
    $resolvedPath = Resolve-RelativePath -BasePath $link.File -LinkPath $link.Target
    
    if ($null -eq $resolvedPath) {
        # External URL or anchor-only link - skip
        continue
    }
    
    # Check if file exists
    $fileExists = $allFiles.ContainsKey($resolvedPath) -or (Test-Path $resolvedPath)
    
    if (-not $fileExists) {
        $brokenLinks += @{
            File = $link.File
            Line = $link.Line
            LinkText = $link.Text
            LinkTarget = $link.Target
            ResolvedPath = $resolvedPath
        }
        
        if ($Verbose) {
            Write-Host "  BROKEN: $($link.File):$($link.Line) -> $($link.Target)" -ForegroundColor Red
        }
    }
    else {
        # Build reference graph for cycle detection
        if (-not $referenceGraph.ContainsKey($link.File)) {
            $referenceGraph[$link.File] = @()
        }
        
        if ($resolvedPath -notin $referenceGraph[$link.File]) {
            $referenceGraph[$link.File] += $resolvedPath
        }
    }
}

Write-Host "  Broken links found: $($brokenLinks.Count)" -ForegroundColor Green

# Step 4: Detect circular references
Write-Host "Step 4: Detecting circular references..." -ForegroundColor Cyan
$cycles = Detect-Cycles -Graph $referenceGraph
$uniqueCycles = @()

foreach ($cycle in $cycles) {
    $cycleStr = $cycle -join " -> "
    if ($cycleStr -notin $uniqueCycles) {
        $uniqueCycles += $cycleStr
        $circularReferences += @{
            Chain = $cycleStr
            Files = $cycle
        }
        
        if ($Verbose) {
            Write-Host "  CYCLE: $cycleStr" -ForegroundColor Yellow
        }
    }
}

Write-Host "  Circular references found: $($circularReferences.Count)" -ForegroundColor Green

# Step 5: Identify orphaned files
Write-Host "Step 5: Identifying orphaned files..." -ForegroundColor Cyan
$incomingReferences = @{}

foreach ($file in $allFiles.Keys) {
    $incomingReferences[$file] = 0
}

foreach ($link in $allLinks) {
    $resolvedPath = Resolve-RelativePath -BasePath $link.File -LinkPath $link.Target
    
    if ($null -ne $resolvedPath -and $incomingReferences.ContainsKey($resolvedPath)) {
        $incomingReferences[$resolvedPath]++
    }
}

foreach ($file in $allFiles.Keys) {
    if ($incomingReferences[$file] -eq 0) {
        # Check if it's an index or special file
        $fileName = Split-Path -Leaf $file
        if ($fileName -notmatch "^(README|INDEX|TEMPLATE|GLOSSARY)" -and $file -notmatch "\.kiro/steering/TEMPLATE\.md") {
            $orphanedFiles += @{
                File = $file
                IncomingReferences = 0
            }
            
            if ($Verbose) {
                Write-Host "  ORPHANED: $file" -ForegroundColor Yellow
            }
        }
    }
}

Write-Host "  Orphaned files found: $($orphanedFiles.Count)" -ForegroundColor Green

# Step 6: Generate validation report
Write-Host "Step 6: Generating validation report..." -ForegroundColor Cyan

$statusPass = "PASS"
$statusFail = "FAIL"
$status = if ($brokenLinks.Count -eq 0 -and $circularReferences.Count -eq 0) { $statusPass } else { $statusFail }

$report = @"
# Documentation Validation Report

**Date**: $(Get-Date -Format "yyyy-MM-dd HH:mm:ss")
**Validator**: Kiro Documentation Validation Script

## Executive Summary

- Total files checked: $($allFiles.Count)
- Total links checked: $($allLinks.Count)
- Broken links found: $($brokenLinks.Count)
- Circular references found: $($circularReferences.Count)
- Orphaned files found: $($orphanedFiles.Count)
- Overall status: $status

## Broken Links

"@

if ($brokenLinks.Count -eq 0) {
    $report += "No broken links found. PASS`n`n"
}
else {
    $report += "| File | Line | Link Text | Link Target | Resolved Path |`n"
    $report += "|------|------|-----------|-------------|---------------|`n"
    
    foreach ($link in $brokenLinks) {
        $report += "| $($link.File) | $($link.Line) | $($link.LinkText) | $($link.LinkTarget) | $($link.ResolvedPath) |`n"
    }
    
    $report += "`n"
}

## Circular References

"@

if ($circularReferences.Count -eq 0) {
    $report += "No circular references found. PASS`n`n"
}
else {
    $report += "| Chain | Files |`n"
    $report += "|-------|-------|`n"
    
    foreach ($ref in $circularReferences) {
        $report += "| $($ref.Chain) | $($ref.Files -join ', ') |`n"
    }
    
    $report += "`n"
}

## Orphaned Files

"@

if ($orphanedFiles.Count -eq 0) {
    $report += "No orphaned files found. PASS`n`n"
}
else {
    $report += "| File | Incoming References |`n"
    $report += "|------|-------------------|`n"
    
    foreach ($file in $orphanedFiles) {
        $report += "| $($file.File) | $($file.IncomingReferences) |`n"
    }
    
    $report += "`n"
}

$report += @"
## Recommendations

"@

if ($brokenLinks.Count -gt 0) {
    $report += "### Fix Broken Links`n`n"
    $report += "The following broken links need to be fixed:`n`n"
    
    foreach ($link in $brokenLinks) {
        $report += "- **$($link.File):$($link.Line)**: Update link from \`$($link.LinkTarget)\` to correct path`n"
    }
    
    $report += "`n"
}

if ($circularReferences.Count -gt 0) {
    $report += "### Review Circular References`n`n"
    $report += "The following circular references should be reviewed:`n`n"
    
    foreach ($ref in $circularReferences) {
        $report += "- **$($ref.Chain)**: Consider removing one link or restructuring documentation`n"
    }
    
    $report += "`n"
}

if ($orphanedFiles.Count -gt 0) {
    $report += "### Link or Archive Orphaned Files`n`n"
    $report += "The following orphaned files have no incoming references:`n`n"
    
    foreach ($file in $orphanedFiles) {
        $report += "- **$($file.File)**: Add link from index or archive if obsolete`n"
    }
    
    $report += "`n"
}

$report += @"
## Validation Details

### Files Checked

"@

foreach ($file in $allFiles.Keys | Sort-Object) {
    $report += "- $file`n"
}

# Save report
Set-Content -Path $OutputFile -Value $report -Encoding UTF8

Write-Host "  Report saved to: $OutputFile" -ForegroundColor Green

# Summary
Write-Host "`n=== VALIDATION SUMMARY ===" -ForegroundColor Cyan
Write-Host "Total files checked: $($allFiles.Count)"
Write-Host "Total links checked: $($allLinks.Count)"
Write-Host "Broken links: $($brokenLinks.Count)"
Write-Host "Circular references: $($circularReferences.Count)"
Write-Host "Orphaned files: $($orphanedFiles.Count)"

if ($brokenLinks.Count -eq 0 -and $circularReferences.Count -eq 0) {
    Write-Host "`nValidation PASSED" -ForegroundColor Green
    exit 0
}
else {
    Write-Host "`nValidation FAILED" -ForegroundColor Red
    exit 1
}
