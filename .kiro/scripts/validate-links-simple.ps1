# Simple Documentation Link Validation Script
# Purpose: Validate markdown links in documentation directories

param(
    [string]$OutputFile = ".kiro/validation-report.md"
)

$DocumentationDirs = @(
    ".kiro/steering",
    "best-practices",
    "knowledge-base",
    "templates",
    "checklists",
    "style-guides",
    "operations"
)

Write-Host "Validating documentation links..." -ForegroundColor Green

# Find all markdown files
$allFiles = @()
foreach ($dir in $DocumentationDirs) {
    if (Test-Path $dir) {
        $files = Get-ChildItem -Path $dir -Filter "*.md" -Recurse -ErrorAction SilentlyContinue
        $allFiles += $files
    }
}

Write-Host "Found $($allFiles.Count) markdown files"

# Extract and validate links
$brokenLinks = @()
$totalLinks = 0

foreach ($file in $allFiles) {
    $content = Get-Content -Path $file.FullName -Raw -ErrorAction SilentlyContinue
    if ($null -eq $content) { continue }
    
    $lineNum = 0
    foreach ($line in $content -split "`n") {
        $lineNum++
        
        # Find markdown links
        $pattern = '\[([^\]]+)\]\(([^)]+)\)'
        $matches = [regex]::Matches($line, $pattern)
        
        foreach ($match in $matches) {
            $totalLinks++
            $linkTarget = $match.Groups[2].Value
            
            # Skip external URLs and anchors
            if ($linkTarget -match "^https?://" -or $linkTarget -match "^#") {
                continue
            }
            
            # Resolve relative path
            $baseDir = Split-Path -Parent $file.FullName
            $targetPath = Join-Path $baseDir $linkTarget
            $targetPath = [System.IO.Path]::GetFullPath($targetPath)
            
            # Check if target exists
            if (-not (Test-Path $targetPath)) {
                $relFile = Resolve-Path -Path $file.FullName -Relative
                $brokenLinks += @{
                    File = $relFile
                    Line = $lineNum
                    Target = $linkTarget
                    Resolved = $targetPath
                }
            }
        }
    }
}

Write-Host "Checked $totalLinks links"
Write-Host "Found $($brokenLinks.Count) broken links"

# Generate report
$report = @"
# Documentation Validation Report

**Date**: $(Get-Date -Format "yyyy-MM-dd HH:mm:ss")

## Summary

- Total markdown files: $($allFiles.Count)
- Total links checked: $totalLinks
- Broken links found: $($brokenLinks.Count)
- Status: $(if ($brokenLinks.Count -eq 0) { "PASS" } else { "FAIL" })

## Broken Links

"@

if ($brokenLinks.Count -eq 0) {
    $report += "No broken links found.`n"
}
else {
    $report += "| File | Line | Target |`n"
    $report += "|------|------|--------|`n"
    foreach ($link in $brokenLinks) {
        $report += "| $($link.File) | $($link.Line) | $($link.Target) |`n"
    }
}

Set-Content -Path $OutputFile -Value $report -Encoding UTF8
Write-Host "Report saved to: $OutputFile" -ForegroundColor Green

if ($brokenLinks.Count -eq 0) {
    Write-Host "Validation PASSED" -ForegroundColor Green
    exit 0
} else {
    Write-Host "Validation FAILED" -ForegroundColor Red
    exit 1
}
