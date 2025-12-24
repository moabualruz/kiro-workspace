# =========================================
# OpenCode + Grok — Serena Indexing Script
# =========================================

$WorkspaceRoot = "F:\work\kiro-workspace"
$ProjectsDir = Join-Path $WorkspaceRoot "projects"
$CratesDir = Join-Path $ProjectsDir "ricecoder\crates"

$Prompt = @"
You are a local automation agent running on my machine.

Requirements:
- You MUST invoke Serena mcp tools ONLY
- You MUST ask Serena to onboard this project

Rules:
- Do NOT invent commands.
- If the command fails, stop and report the error.
"@

# -----------------------------
# Build unified project list
# -----------------------------

$projectPaths = @()

# 1. Add workspace root
$projectPaths += $WorkspaceRoot

# 2. Add all projects under /projects
if (Test-Path $ProjectsDir)
{
    $projectPaths += Get-ChildItem $ProjectsDir -Directory |
            Select-Object -ExpandProperty FullName
}

# 3. Add all crates under ricecoder/crates
if (Test-Path $CratesDir)
{
    $projectPaths += Get-ChildItem $CratesDir -Directory |
            Select-Object -ExpandProperty FullName
}

# Optional: ensure uniqueness
$projectPaths = $projectPaths | Sort-Object -Unique

# -----------------------------
# Processing loop (unchanged)
# -----------------------------

foreach ($project in $projectPaths)
{
    $projectName = Split-Path $project -Leaf

    if ($projectName -eq 'refact' -or $projectName -eq 'refact-lsp')
    {
        Write-Host "Skipping refact project(s): $projectName"
        continue
    }

    Write-Host ""
    Write-Host "===================================="
    Write-Host "Processing project:"
    Write-Host $project
    Write-Host "===================================="

    Push-Location $project
    try
    {
        $serenaMemories = Join-Path $project ".serena\memories"

        if (Test-Path $serenaMemories)
        {
            $memoryFiles = Get-ChildItem $serenaMemories -File -Recurse -ErrorAction SilentlyContinue
            if ($memoryFiles.Count -gt 0)
            {
                Write-Host "Project has existing Serena memories. Skipping OpenCode run."
                continue
            }
        }

        Write-Host "Running Serena index (uvx)..."

        uvx --from "F:\work\kiro-workspace\projects\serena" serena project index

        if ($LASTEXITCODE -ne 0)
        {
            Write-Error "Serena indexing failed for project: $project"
            exit 1
        }

        Write-Host "Running OpenCode with model 'opencode/grok-code'..."

        opencode run `
            -m opencode/grok-code `
            "$Prompt"

        if ($LASTEXITCODE -ne 0)
        {
            Write-Error "OpenCode failed for project: $project"
            exit 1
        }
    }
    finally
    {
        Pop-Location
    }
}

Write-Host ""
Write-Host "Done."
