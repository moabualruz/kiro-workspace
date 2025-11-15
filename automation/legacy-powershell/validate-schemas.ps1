# Schema Validation Script
# Validates shared schemas and checks for breaking changes

param(
    [string]$SchemaPath,
    [switch]$GenerateSDK,
    [switch]$CheckBreaking,
    [switch]$Verbose
)

# Color output functions
function Write-Success { param($Message) Write-Host $Message -ForegroundColor Green }
function Write-Error { param($Message) Write-Host $Message -ForegroundColor Red }
function Write-Info { param($Message) Write-Host $Message -ForegroundColor Cyan }
function Write-Warning { param($Message) Write-Host $Message -ForegroundColor Yellow }

# Get workspace root
$WorkspaceRoot = Split-Path -Parent $PSScriptRoot
$SharedDir = Join-Path $WorkspaceRoot "shared"

Write-Info "=== Schema Validation Tool ==="
Write-Info ""

# Determine schema search path
if ($SchemaPath) {
    $SearchPath = Join-Path $WorkspaceRoot $SchemaPath
    if (-not (Test-Path $SearchPath)) {
        Write-Error "Schema path not found: $SearchPath"
        exit 1
    }
} else {
    $SearchPath = $SharedDir
    if (-not (Test-Path $SearchPath)) {
        Write-Warning "Shared directory not found: $SharedDir"
        Write-Info "No schemas to validate"
        exit 0
    }
}

Write-Info "Searching for schemas in: $SearchPath"
Write-Info ""

# Find all schema files
$JsonSchemas = Get-ChildItem -Path $SearchPath -Filter "*.schema.json" -Recurse -ErrorAction SilentlyContinue
$OpenAPISchemas = Get-ChildItem -Path $SearchPath -Filter "*.openapi.yaml" -Recurse -ErrorAction SilentlyContinue
$OpenAPISchemas += Get-ChildItem -Path $SearchPath -Filter "*.openapi.yml" -Recurse -ErrorAction SilentlyContinue
$OpenAPISchemas += Get-ChildItem -Path $SearchPath -Filter "openapi.yaml" -Recurse -ErrorAction SilentlyContinue
$OpenAPISchemas += Get-ChildItem -Path $SearchPath -Filter "openapi.yml" -Recurse -ErrorAction SilentlyContinue
$GraphQLSchemas = Get-ChildItem -Path $SearchPath -Filter "*.graphql" -Recurse -ErrorAction SilentlyContinue
$GraphQLSchemas += Get-ChildItem -Path $SearchPath -Filter "*.gql" -Recurse -ErrorAction SilentlyContinue
$ProtoSchemas = Get-ChildItem -Path $SearchPath -Filter "*.proto" -Recurse -ErrorAction SilentlyContinue

$TotalSchemas = $JsonSchemas.Count + $OpenAPISchemas.Count + $GraphQLSchemas.Count + $ProtoSchemas.Count

if ($TotalSchemas -eq 0) {
    Write-Warning "No schema files found"
    Write-Info "Supported formats:"
    Write-Info "  - JSON Schema: *.schema.json"
    Write-Info "  - OpenAPI: *.openapi.yaml, *.openapi.yml, openapi.yaml, openapi.yml"
    Write-Info "  - GraphQL: *.graphql, *.gql"
    Write-Info "  - Protocol Buffers: *.proto"
    exit 0
}

Write-Success "Found $TotalSchemas schema file(s)"
Write-Info "  - JSON Schema: $($JsonSchemas.Count)"
Write-Info "  - OpenAPI: $($OpenAPISchemas.Count)"
Write-Info "  - GraphQL: $($GraphQLSchemas.Count)"
Write-Info "  - Protocol Buffers: $($ProtoSchemas.Count)"
Write-Info ""

# Validation results
$Results = @()
$PassedSchemas = 0
$FailedSchemas = 0

# Validate JSON Schemas
if ($JsonSchemas.Count -gt 0) {
    Write-Info "========================================="
    Write-Info "Validating JSON Schemas"
    Write-Info "========================================="
    Write-Info ""
    
    foreach ($schema in $JsonSchemas) {
        Write-Info "Validating: $($schema.Name)"
        
        $valid = $false
        $errorMsg = ""
        
        try {
            # Try to parse as JSON
            $content = Get-Content -Path $schema.FullName -Raw
            $parsed = $content | ConvertFrom-Json -ErrorAction Stop
            
            # Basic validation: check for required JSON Schema properties
            if ($parsed.'$schema' -or $parsed.type) {
                $valid = $true
                Write-Success "✓ Valid JSON Schema"
            } else {
                $errorMsg = "Missing required JSON Schema properties ($schema or type)"
                Write-Warning "⚠ $errorMsg"
            }
        } catch {
            $errorMsg = $_.Exception.Message
            Write-Error "✗ Invalid JSON: $errorMsg"
        }
        
        $Results += [PSCustomObject]@{
            File = $schema.FullName
            Type = "JSON Schema"
            Valid = $valid
            Error = $errorMsg
        }
        
        if ($valid) { $PassedSchemas++ } else { $FailedSchemas++ }
        Write-Info ""
    }
}

# Validate OpenAPI Schemas
if ($OpenAPISchemas.Count -gt 0) {
    Write-Info "========================================="
    Write-Info "Validating OpenAPI Schemas"
    Write-Info "========================================="
    Write-Info ""
    
    # Check if swagger-cli or openapi-generator is available
    $hasValidator = $false
    if (Get-Command swagger-cli -ErrorAction SilentlyContinue) {
        $hasValidator = $true
        $validatorCmd = "swagger-cli"
    } elseif (Get-Command openapi-generator-cli -ErrorAction SilentlyContinue) {
        $hasValidator = $true
        $validatorCmd = "openapi-generator-cli"
    }
    
    foreach ($schema in $OpenAPISchemas) {
        Write-Info "Validating: $($schema.Name)"
        
        $valid = $false
        $errorMsg = ""
        
        try {
            if ($hasValidator -and $validatorCmd -eq "swagger-cli") {
                # Use swagger-cli for validation
                $output = swagger-cli validate $schema.FullName 2>&1 | Out-String
                if ($LASTEXITCODE -eq 0) {
                    $valid = $true
                    Write-Success "✓ Valid OpenAPI Schema"
                } else {
                    $errorMsg = $output
                    Write-Error "✗ Invalid OpenAPI Schema"
                    if ($Verbose) {
                        Write-Host $output
                    }
                }
            } else {
                # Basic YAML parsing validation
                $content = Get-Content -Path $schema.FullName -Raw
                
                # Check for OpenAPI version
                if ($content -match 'openapi:\s*[''"]?3\.\d+\.\d+[''"]?' -or $content -match 'swagger:\s*[''"]?2\.0[''"]?') {
                    $valid = $true
                    Write-Success "✓ Valid YAML with OpenAPI version"
                    if (-not $hasValidator) {
                        Write-Warning "  Install swagger-cli for full validation: npm install -g @apidevtools/swagger-cli"
                    }
                } else {
                    $errorMsg = "Missing OpenAPI version declaration"
                    Write-Warning "⚠ $errorMsg"
                }
            }
        } catch {
            $errorMsg = $_.Exception.Message
            Write-Error "✗ Error: $errorMsg"
        }
        
        $Results += [PSCustomObject]@{
            File = $schema.FullName
            Type = "OpenAPI"
            Valid = $valid
            Error = $errorMsg
        }
        
        if ($valid) { $PassedSchemas++ } else { $FailedSchemas++ }
        Write-Info ""
    }
}

# Validate GraphQL Schemas
if ($GraphQLSchemas.Count -gt 0) {
    Write-Info "========================================="
    Write-Info "Validating GraphQL Schemas"
    Write-Info "========================================="
    Write-Info ""
    
    # Check if graphql-schema-linter is available
    $hasValidator = Get-Command graphql-schema-linter -ErrorAction SilentlyContinue
    
    foreach ($schema in $GraphQLSchemas) {
        Write-Info "Validating: $($schema.Name)"
        
        $valid = $false
        $errorMsg = ""
        
        try {
            if ($hasValidator) {
                # Use graphql-schema-linter
                $output = graphql-schema-linter $schema.FullName 2>&1 | Out-String
                if ($LASTEXITCODE -eq 0) {
                    $valid = $true
                    Write-Success "✓ Valid GraphQL Schema"
                } else {
                    $errorMsg = $output
                    Write-Error "✗ Invalid GraphQL Schema"
                    if ($Verbose) {
                        Write-Host $output
                    }
                }
            } else {
                # Basic syntax check
                $content = Get-Content -Path $schema.FullName -Raw
                
                # Check for basic GraphQL syntax
                if ($content -match '(type|interface|enum|union|input|scalar|schema)\s+\w+') {
                    $valid = $true
                    Write-Success "✓ Valid GraphQL syntax"
                    Write-Warning "  Install graphql-schema-linter for full validation: npm install -g graphql-schema-linter"
                } else {
                    $errorMsg = "No GraphQL type definitions found"
                    Write-Warning "⚠ $errorMsg"
                }
            }
        } catch {
            $errorMsg = $_.Exception.Message
            Write-Error "✗ Error: $errorMsg"
        }
        
        $Results += [PSCustomObject]@{
            File = $schema.FullName
            Type = "GraphQL"
            Valid = $valid
            Error = $errorMsg
        }
        
        if ($valid) { $PassedSchemas++ } else { $FailedSchemas++ }
        Write-Info ""
    }
}

# Validate Protocol Buffer Schemas
if ($ProtoSchemas.Count -gt 0) {
    Write-Info "========================================="
    Write-Info "Validating Protocol Buffer Schemas"
    Write-Info "========================================="
    Write-Info ""
    
    # Check if protoc is available
    $hasValidator = Get-Command protoc -ErrorAction SilentlyContinue
    
    foreach ($schema in $ProtoSchemas) {
        Write-Info "Validating: $($schema.Name)"
        
        $valid = $false
        $errorMsg = ""
        
        try {
            if ($hasValidator) {
                # Use protoc for validation
                $output = protoc --proto_path=$schema.DirectoryName --descriptor_set_out=NUL $schema.FullName 2>&1 | Out-String
                if ($LASTEXITCODE -eq 0) {
                    $valid = $true
                    Write-Success "✓ Valid Protocol Buffer Schema"
                } else {
                    $errorMsg = $output
                    Write-Error "✗ Invalid Protocol Buffer Schema"
                    if ($Verbose) {
                        Write-Host $output
                    }
                }
            } else {
                # Basic syntax check
                $content = Get-Content -Path $schema.FullName -Raw
                
                # Check for basic proto syntax
                if ($content -match 'syntax\s*=\s*"proto[23]"' -and $content -match 'message\s+\w+') {
                    $valid = $true
                    Write-Success "✓ Valid Protocol Buffer syntax"
                    Write-Warning "  Install protoc for full validation: https://grpc.io/docs/protoc-installation/"
                } else {
                    $errorMsg = "Missing syntax declaration or message definitions"
                    Write-Warning "⚠ $errorMsg"
                }
            }
        } catch {
            $errorMsg = $_.Exception.Message
            Write-Error "✗ Error: $errorMsg"
        }
        
        $Results += [PSCustomObject]@{
            File = $schema.FullName
            Type = "Protocol Buffers"
            Valid = $valid
            Error = $errorMsg
        }
        
        if ($valid) { $PassedSchemas++ } else { $FailedSchemas++ }
        Write-Info ""
    }
}

# Check for breaking changes (if requested)
if ($CheckBreaking) {
    Write-Info "========================================="
    Write-Info "Checking for Breaking Changes"
    Write-Info "========================================="
    Write-Info ""
    Write-Warning "Breaking change detection not yet implemented"
    Write-Info "This feature requires version comparison logic"
    Write-Info ""
}

# Generate SDK (if requested)
if ($GenerateSDK) {
    Write-Info "========================================="
    Write-Info "Generating SDKs"
    Write-Info "========================================="
    Write-Info ""
    
    # Generate from OpenAPI schemas
    if ($OpenAPISchemas.Count -gt 0 -and (Get-Command openapi-generator-cli -ErrorAction SilentlyContinue)) {
        foreach ($schema in $OpenAPISchemas) {
            Write-Info "Generating SDK from: $($schema.Name)"
            
            $outputDir = Join-Path $schema.DirectoryName "generated-sdk"
            
            Write-Info "Output directory: $outputDir"
            Write-Warning "SDK generation requires language selection"
            Write-Info "Example: openapi-generator-cli generate -i $($schema.FullName) -g typescript-fetch -o $outputDir"
            Write-Info ""
        }
    } else {
        Write-Warning "SDK generation requires openapi-generator-cli"
        Write-Info "Install: npm install -g @openapitools/openapi-generator-cli"
    }
    
    Write-Info ""
}

# Generate summary report
Write-Info "========================================="
Write-Info "Validation Summary"
Write-Info "========================================="
Write-Info ""
Write-Info "Total schemas: $TotalSchemas"
Write-Success "Valid: $PassedSchemas"
Write-Error "Invalid: $FailedSchemas"
Write-Info ""

if ($FailedSchemas -gt 0) {
    Write-Info "Failed schemas:"
    $Results | Where-Object { -not $_.Valid } | ForEach-Object {
        Write-Error "  - $($_.File)"
        if ($_.Error) {
            Write-Host "    Error: $($_.Error)" -ForegroundColor DarkRed
        }
    }
    Write-Info ""
}

# Save detailed report
$reportPath = Join-Path $WorkspaceRoot "schema-validation-$(Get-Date -Format 'yyyyMMdd-HHmmss').json"
$Results | ConvertTo-Json -Depth 10 | Set-Content -Path $reportPath
Write-Info "Detailed report saved to: $reportPath"
Write-Info ""

# Recommendations
if ($FailedSchemas -gt 0 -or $PassedSchemas -lt $TotalSchemas) {
    Write-Info "Recommendations:"
    Write-Info "  - Install validation tools for full schema validation"
    Write-Info "  - JSON Schema: Use online validators or ajv-cli"
    Write-Info "  - OpenAPI: npm install -g @apidevtools/swagger-cli"
    Write-Info "  - GraphQL: npm install -g graphql-schema-linter"
    Write-Info "  - Protocol Buffers: Install protoc from https://grpc.io/docs/protoc-installation/"
    Write-Info ""
}

# Exit with appropriate code
if ($FailedSchemas -gt 0) {
    Write-Error "Schema validation failed for $FailedSchemas schema(s)"
    exit 1
} else {
    Write-Success "All schemas are valid!"
    exit 0
}
