# Template Generation Script
# Generates code from templates with placeholder replacement

param(
    [string]$TemplateType,
    [string]$Language,
    [string]$Name,
    [string]$OutputPath
)

# Color output functions
function Write-Success { param($Message) Write-Host $Message -ForegroundColor Green }
function Write-Error { param($Message) Write-Host $Message -ForegroundColor Red }
function Write-Info { param($Message) Write-Host $Message -ForegroundColor Cyan }
function Write-Warning { param($Message) Write-Host $Message -ForegroundColor Yellow }

# Get workspace root
$WorkspaceRoot = Split-Path -Parent $PSScriptRoot
$TemplatesDir = Join-Path $WorkspaceRoot "templates"

Write-Info "=== Template Generation Tool ==="
Write-Info ""

# Check templates directory exists
if (-not (Test-Path $TemplatesDir)) {
    Write-Error "Templates directory not found: $TemplatesDir"
    exit 1
}

# Discover available template types
$TemplateCategories = Get-ChildItem -Path $TemplatesDir -Directory | Where-Object { $_.Name -ne ".gitkeep" }

if ($TemplateCategories.Count -eq 0) {
    Write-Error "No template categories found in $TemplatesDir"
    exit 1
}

# Interactive template type selection if not provided
if (-not $TemplateType) {
    Write-Info "Available template categories:"
    
    $AllTemplates = @()
    foreach ($category in $TemplateCategories) {
        $templates = Get-ChildItem -Path $category.FullName -Directory
        foreach ($template in $templates) {
            $AllTemplates += [PSCustomObject]@{
                Category = $category.Name
                Name = $template.Name
                Path = $template.FullName
                DisplayName = "$($category.Name)/$($template.Name)"
            }
        }
    }
    
    if ($AllTemplates.Count -eq 0) {
        Write-Error "No templates found"
        exit 1
    }
    
    for ($i = 0; $i -lt $AllTemplates.Count; $i++) {
        Write-Host "  [$($i + 1)] $($AllTemplates[$i].DisplayName)"
    }
    Write-Host ""
    
    do {
        $selection = Read-Host "Select template type (1-$($AllTemplates.Count))"
        $selectionNum = [int]$selection
    } while ($selectionNum -lt 1 -or $selectionNum -gt $AllTemplates.Count)
    
    $SelectedTemplate = $AllTemplates[$selectionNum - 1]
    $TemplateType = $SelectedTemplate.DisplayName
    $TemplatePath = $SelectedTemplate.Path
} else {
    # Parse template type (e.g., "domain/entity")
    $parts = $TemplateType -split '/'
    if ($parts.Count -ne 2) {
        Write-Error "Template type must be in format: category/name (e.g., domain/entity)"
        exit 1
    }
    
    $TemplatePath = Join-Path $TemplatesDir $parts[0] $parts[1]
    if (-not (Test-Path $TemplatePath)) {
        Write-Error "Template not found: $TemplateType"
        exit 1
    }
}

Write-Success "Selected template: $TemplateType"

# Discover available languages for this template
$TemplateFiles = Get-ChildItem -Path $TemplatePath -File | Where-Object { 
    $_.Extension -match '\.(kt|php|rs|go|ts|py|java|dart)$' 
}

if ($TemplateFiles.Count -eq 0) {
    Write-Error "No template files found in $TemplatePath"
    exit 1
}

# Interactive language selection if not provided
if (-not $Language) {
    Write-Info ""
    Write-Info "Available languages:"
    
    $Languages = @()
    foreach ($file in $TemplateFiles) {
        $lang = switch ($file.Extension) {
            ".kt" { "Kotlin" }
            ".php" { "PHP" }
            ".rs" { "Rust" }
            ".go" { "Go" }
            ".ts" { "TypeScript" }
            ".py" { "Python" }
            ".java" { "Java" }
            ".dart" { "Dart" }
            default { $file.Extension.TrimStart('.').ToUpper() }
        }
        $Languages += [PSCustomObject]@{
            Name = $lang
            Extension = $file.Extension
            File = $file
        }
    }
    
    for ($i = 0; $i -lt $Languages.Count; $i++) {
        Write-Host "  [$($i + 1)] $($Languages[$i].Name)"
    }
    Write-Host ""
    
    do {
        $selection = Read-Host "Select language (1-$($Languages.Count))"
        $selectionNum = [int]$selection
    } while ($selectionNum -lt 1 -or $selectionNum -gt $Languages.Count)
    
    $SelectedLanguage = $Languages[$selectionNum - 1]
    $Language = $SelectedLanguage.Name
    $TemplateFile = $SelectedLanguage.File
} else {
    # Find template file for language
    $extension = switch ($Language.ToLower()) {
        "kotlin" { ".kt" }
        "php" { ".php" }
        "rust" { ".rs" }
        "go" { ".go" }
        "typescript" { ".ts" }
        "python" { ".py" }
        "java" { ".java" }
        "dart" { ".dart" }
        default { ".$Language" }
    }
    
    $TemplateFile = $TemplateFiles | Where-Object { $_.Extension -eq $extension } | Select-Object -First 1
    
    if (-not $TemplateFile) {
        Write-Error "No template found for language: $Language"
        Write-Info "Available languages:"
        $TemplateFiles | ForEach-Object { Write-Host "  - $($_.Extension.TrimStart('.'))" }
        exit 1
    }
}

Write-Success "Selected language: $Language"

# Interactive name input if not provided
if (-not $Name) {
    Write-Info ""
    $Name = Read-Host "Enter name (e.g., User, CreateUser, UserRepository)"
}

if ([string]::IsNullOrWhiteSpace($Name)) {
    Write-Error "Name cannot be empty"
    exit 1
}

Write-Success "Name: $Name"

# Generate variations of the name
$NameVariations = @{
    "{{Name}}" = $Name
    "{{name}}" = $Name.ToLower()
    "{{NAME}}" = $Name.ToUpper()
    "{{name-kebab}}" = ($Name -creplace '([A-Z])', '-$1').ToLower().TrimStart('-')
    "{{name_snake}}" = ($Name -creplace '([A-Z])', '_$1').ToLower().TrimStart('_')
    "{{NamePascal}}" = $Name
    "{{nameCamel}}" = $Name.Substring(0,1).ToLower() + $Name.Substring(1)
}

# Collect additional properties if needed
Write-Info ""
$addProperties = Read-Host "Add properties? (yes/no)"
$Properties = @()

if ($addProperties -eq "yes") {
    Write-Info "Enter properties (format: name:type), empty line to finish:"
    
    while ($true) {
        $prop = Read-Host "Property"
        if ([string]::IsNullOrWhiteSpace($prop)) {
            break
        }
        
        $parts = $prop -split ':'
        if ($parts.Count -eq 2) {
            $Properties += [PSCustomObject]@{
                Name = $parts[0].Trim()
                Type = $parts[1].Trim()
            }
        } else {
            Write-Warning "Invalid format, use name:type"
        }
    }
}

# Read template content
try {
    $templateContent = Get-Content -Path $TemplateFile.FullName -Raw
} catch {
    Write-Error "Failed to read template file: $_"
    exit 1
}

# Replace name placeholders
$generatedContent = $templateContent
foreach ($placeholder in $NameVariations.Keys) {
    $generatedContent = $generatedContent -replace [regex]::Escape($placeholder), $NameVariations[$placeholder]
}

# Replace property placeholders if present
if ($Properties.Count -gt 0) {
    # Generate property declarations based on language
    $propertyDeclarations = ""
    
    switch ($Language.ToLower()) {
        "typescript" {
            $propertyDeclarations = ($Properties | ForEach-Object { "  $($_.Name): $($_.Type);" }) -join "`n"
        }
        "kotlin" {
            $propertyDeclarations = ($Properties | ForEach-Object { "  val $($_.Name): $($_.Type)," }) -join "`n"
        }
        "java" {
            $propertyDeclarations = ($Properties | ForEach-Object { "  private $($_.Type) $($_.Name);" }) -join "`n"
        }
        "python" {
            $propertyDeclarations = ($Properties | ForEach-Object { "    self.$($_.Name): $($_.Type)" }) -join "`n"
        }
        "rust" {
            $propertyDeclarations = ($Properties | ForEach-Object { "    pub $($_.Name): $($_.Type)," }) -join "`n"
        }
        "go" {
            $propertyDeclarations = ($Properties | ForEach-Object { "  $($_.Name) $($_.Type)" }) -join "`n"
        }
        "php" {
            $propertyDeclarations = ($Properties | ForEach-Object { "  private $($_.Type) `$$($_.Name);" }) -join "`n"
        }
        "dart" {
            $propertyDeclarations = ($Properties | ForEach-Object { "  final $($_.Type) $($_.Name);" }) -join "`n"
        }
    }
    
    $generatedContent = $generatedContent -replace '{{PROPERTIES}}', $propertyDeclarations
}

# Determine output path
if (-not $OutputPath) {
    Write-Info ""
    Write-Info "Output options:"
    Write-Host "  [1] Specify custom path"
    Write-Host "  [2] Print to console"
    Write-Host ""
    
    $outputChoice = Read-Host "Select output (1-2)"
    
    if ($outputChoice -eq "1") {
        $OutputPath = Read-Host "Enter output path (relative to workspace root)"
    } else {
        Write-Info ""
        Write-Info "Generated code:"
        Write-Info "==============="
        Write-Host $generatedContent
        Write-Info "==============="
        exit 0
    }
}

# Write to output file
$fullOutputPath = Join-Path $WorkspaceRoot $OutputPath

# Create directory if it doesn't exist
$outputDir = Split-Path -Parent $fullOutputPath
if (-not (Test-Path $outputDir)) {
    try {
        New-Item -Path $outputDir -ItemType Directory -Force | Out-Null
        Write-Success "✓ Created directory: $outputDir"
    } catch {
        Write-Error "Failed to create directory: $_"
        exit 1
    }
}

# Write file
try {
    Set-Content -Path $fullOutputPath -Value $generatedContent -NoNewline
    Write-Success "✓ Generated file: $OutputPath"
} catch {
    Write-Error "Failed to write file: $_"
    exit 1
}

# Try to update imports/references in nearby files
Write-Info ""
$updateImports = Read-Host "Update imports in nearby files? (yes/no)"

if ($updateImports -eq "yes") {
    Write-Info "Scanning for files to update..."
    
    $projectDir = $outputDir
    # Go up until we find src/ or similar
    while ($projectDir -and -not (Test-Path (Join-Path $projectDir "src"))) {
        $projectDir = Split-Path -Parent $projectDir
        if ($projectDir -eq $WorkspaceRoot) {
            break
        }
    }
    
    if ($projectDir -and (Test-Path (Join-Path $projectDir "src"))) {
        $filesToScan = Get-ChildItem -Path (Join-Path $projectDir "src") -File -Recurse | Where-Object {
            $_.Extension -eq $TemplateFile.Extension
        }
        
        Write-Info "Found $($filesToScan.Count) files to scan"
        Write-Warning "Automatic import updating is not yet implemented"
        Write-Info "You may need to manually add imports for: $Name"
    }
}

# Summary
Write-Info ""
Write-Success "========================================="
Write-Success "Template generation complete!"
Write-Success "========================================="
Write-Info ""
Write-Info "Template: $TemplateType"
Write-Info "Language: $Language"
Write-Info "Name: $Name"
Write-Info "Output: $OutputPath"
Write-Info ""
Write-Info "Next steps:"
Write-Info "  1. Review the generated file"
Write-Info "  2. Add necessary imports"
Write-Info "  3. Integrate with your project"
Write-Info ""
