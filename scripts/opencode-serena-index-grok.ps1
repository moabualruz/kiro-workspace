# =========================================
# OpenCode + Grok — Serena Indexing Script
# =========================================

$ProjectsDir = "F:\work\kiro-workspace\projects"

$Prompt = @"
You are a local automation agent running on my machine.

Requirements:
- You MUST invoke Serena mcp tools ONLY
- You MUST ask Serena to onboard this project

Rules:
- Do NOT invent commands.
- If the command fails, stop and report the error.
"@

$projects = Get-ChildItem $ProjectsDir -Directory | Select-Object -ExpandProperty FullName

foreach ($project in $projects) {

    Write-Host ""
    Write-Host "===================================="
    Write-Host "Processing project:"
    Write-Host $project
    Write-Host "===================================="

#    $resp = Read-Host "Proceed with this project? (y/n)"
#    if ($resp -ne "y") {
#        Write-Host "Skipping."
#        continue
#    }

    Push-Location $project
    try {
        Write-Host "Running OpenCode with model 'opencode/grok-code'..."

        opencode run `
            -m opencode/grok-code `
            "$Prompt"

        if ($LASTEXITCODE -ne 0) {
            Write-Error "OpenCode failed for project: $project"
            exit 1
        }
    }
    finally {
        Pop-Location
    }

#    $next = Read-Host "Proceed to next project? (y/n)"
#    if ($next -ne "y") {
#        Write-Host "Stopping as requested."
#        break
#    }
}

Write-Host ""
Write-Host "Done."
