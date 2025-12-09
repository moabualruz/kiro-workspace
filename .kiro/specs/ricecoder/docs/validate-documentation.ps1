# Documentation Validation Script
# Validates links, code examples, and documentation quality

param(
    [string]$WikiPath = ".",
    [string]$OutputFile = "validation-report.md"
)

$ErrorActionPreference = "Stop"
$WarningPreference = "Continue"

# Initialize report
$report = @()
$report += "# Documentation Validation Report"
$report += ""
$report += "**Generated**: $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
$report += ""

# Counters
$totalFiles = 0
$totalLinks = 0
$brokenInternalLinks = @()
$externalLinks = @()
$codeExamples = @()
$issues = @()

# Get all markdown files
$mdFiles = Get-ChildItem -Path $WikiPath -Filter "*.md" -File | Where-Object { $_.Name -ne "validate-documentation.ps1" }
$totalFiles = $mdFiles.Count

$report += "## Summary"
$report += ""
$report += "- **Total Files Scanned**: $totalFiles"
$report += ""

# Process each file
$report += "## File Analysis"
$report += ""

foreach ($file in $mdFiles) {
    $content = Get-Content -Path $file.FullName -Raw
    $fileName = $file.Name
    
    $report += "### $fileName"
    $report += ""
    
    # Extract all markdown links: [text](path)
    $linkPattern = '\[([^\]]+)\]\(([^)]+)\)'
    $matches = [regex]::Matches($content, $linkPattern)
    
    if ($matches.Count -gt 0) {
        $report += "**Links Found**: $($matches.Count)"
        $report += ""
        
        foreach ($match in $matches) {
            $linkText = $match.Groups[1].Value
            $linkPath = $match.Groups[2].Value
            $totalLinks++
            
            # Check if it's an external link
            if ($linkPath -match '^https?://') {
                $externalLinks += @{
                    File = $fileName
                    Text = $linkText
                    URL = $linkPath
                }
            }
            # Check if it's an internal link
            elseif ($linkPath -match '\.md') {
                # Extract just the filename (handle relative paths)
                $targetFile = Split-Path -Leaf $linkPath
                
                # Check if file exists
                $fileExists = Test-Path -Path (Join-Path $WikiPath $targetFile)
                
                if (-not $fileExists) {
                    $brokenInternalLinks += @{
                        File = $fileName
                        Text = $linkText
                        Link = $linkPath
                        Target = $targetFile
                    }
                    $issues += "❌ BROKEN LINK in $fileName : [$linkText]($linkPath)"
                }
            }
        }
    } else {
        $report += "**Links Found**: 0"
        $report += ""
    }
    
    # Extract code examples
    $codePattern = '```(\w+)?\s*\n([\s\S]*?)\n```'
    $codeMatches = [regex]::Matches($content, $codePattern)
    
    if ($codeMatches.Count -gt 0) {
        $report += "**Code Examples**: $($codeMatches.Count)"
        $report += ""
        
        foreach ($codeMatch in $codeMatches) {
            $language = $codeMatch.Groups[1].Value
            $code = $codeMatch.Groups[2].Value
            
            if ([string]::IsNullOrWhiteSpace($language)) {
                $issues += "⚠️  CODE EXAMPLE in $fileName has no language specified"
            }
            
            $codeExamples += @{
                File = $fileName
                Language = $language
                Code = $code
            }
        }
    } else {
        $report += "**Code Examples**: 0"
        $report += ""
    }
    
    # Check for required sections
    $requiredSections = @("Overview", "See Also")
    $missingSections = @()
    
    foreach ($section in $requiredSections) {
        if ($content -notmatch "^## $section") {
            $missingSections += $section
        }
    }
    
    if ($missingSections.Count -gt 0) {
        $report += "**Missing Sections**: $($missingSections -join ', ')"
        $report += ""
        $issues += "⚠️  MISSING SECTIONS in $fileName : $($missingSections -join ', ')"
    }
    
    # Check for last updated date
    if ($content -notmatch "Last updated:|Last Updated:") {
        $report += "**Last Updated**: ❌ Missing"
        $report += ""
        $issues += "⚠️  NO LAST UPDATED DATE in $fileName"
    } else {
        $report += "**Last Updated**: ✅ Present"
        $report += ""
    }
}

# Summary section
$report += "## Validation Results"
$report += ""
$report += "### Statistics"
$report += ""
$report += "- **Total Files**: $totalFiles"
$report += "- **Total Links**: $totalLinks"
$report += "- **Broken Internal Links**: $($brokenInternalLinks.Count)"
$report += "- **External Links**: $($externalLinks.Count)"
$report += "- **Code Examples**: $($codeExamples.Count)"
$report += ""

# Broken links section
if ($brokenInternalLinks.Count -gt 0) {
    $report += "### ❌ Broken Internal Links"
    $report += ""
    foreach ($link in $brokenInternalLinks) {
        $report += "- **File**: $($link.File)"
        $report += "  - **Text**: $($link.Text)"
        $report += "  - **Link**: $($link.Link)"
        $report += "  - **Target**: $($link.Target) (NOT FOUND)"
        $report += ""
    }
} else {
    $report += "### ✅ All Internal Links Valid"
    $report += ""
}

# External links section
if ($externalLinks.Count -gt 0) {
    $report += "### External Links Found"
    $report += ""
    $report += "**Note**: External links should be manually verified"
    $report += ""
    foreach ($link in $externalLinks) {
        $report += "- **File**: $($link.File)"
        $report += "  - **Text**: $($link.Text)"
        $report += "  - **URL**: $($link.URL)"
        $report += ""
    }
}

# Code examples section
if ($codeExamples.Count -gt 0) {
    $report += "### Code Examples"
    $report += ""
    $report += "**Total**: $($codeExamples.Count)"
    $report += ""
    
    $byLanguage = $codeExamples | Group-Object -Property Language
    foreach ($group in $byLanguage) {
        $lang = if ([string]::IsNullOrWhiteSpace($group.Name)) { "UNSPECIFIED" } else { $group.Name }
        $report += "- **$lang**: $($group.Count) examples"
    }
    $report += ""
}

# Issues section
if ($issues.Count -gt 0) {
    $report += "### Issues Found"
    $report += ""
    foreach ($issue in $issues) {
        $report += "- $issue"
    }
    $report += ""
} else {
    $report += "### ✅ No Issues Found"
    $report += ""
}

# Final status
$report += "## Status"
$report += ""
if ($brokenInternalLinks.Count -eq 0 -and $issues.Count -eq 0) {
    $report += "✅ **PASS**: All documentation is valid"
} elseif ($brokenInternalLinks.Count -eq 0) {
    $report += "⚠️  **PASS WITH WARNINGS**: Some issues found but no broken links"
} else {
    $report += "❌ **FAIL**: Broken links detected"
}
$report += ""

# Write report
$reportContent = $report -join "`n"
Set-Content -Path (Join-Path $WikiPath $OutputFile) -Value $reportContent

Write-Host "Validation complete. Report written to: $OutputFile"
Write-Host ""
Write-Host "Summary:"
Write-Host "- Total Files: $totalFiles"
Write-Host "- Total Links: $totalLinks"
Write-Host "- Broken Links: $($brokenInternalLinks.Count)"
Write-Host "- Issues: $($issues.Count)"

# Exit with appropriate code
if ($brokenInternalLinks.Count -gt 0) {
    exit 1
} else {
    exit 0
}
