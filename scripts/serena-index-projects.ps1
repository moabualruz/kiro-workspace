# =========================================
# Serena Project Indexing (uv-based)
# =========================================

$ProjectsDir = "F:\work\kiro-workspace\projects"

Write-Host "Projects directory:"
Write-Host $ProjectsDir
Write-Host ""

# Verify uv + serena are callable
Write-Host "Verifying Serena via uv..."
uv run serena --help *> $null
if ($LASTEXITCODE -ne 0) {
    Write-Error "Failed to run 'uv run serena'. Ensure uv and Serena are installed."
    exit 1
}

# List all immediate subdirectories (each is a project)
$projects = Get-ChildItem $ProjectsDir -Directory | Select-Object -ExpandProperty FullName

if ($projects.Count -eq 0) {
    Write-Error "No projects found under $ProjectsDir"
    exit 1
}

Write-Host "Discovered projects:"
for ($i = 0; $i -lt $projects.Count; $i++) {
    Write-Host "$($i + 1)) $($projects[$i])"
}

foreach ($project in $projects) {

    Write-Host ""
    Write-Host "===================================="
    Write-Host "Indexing project:"
    Write-Host $project
    Write-Host "===================================="

    $resp = Read-Host "Proceed with this project? (y/n)"
    if ($resp -ne "y") {
        Write-Host "Skipping."
        continue
    }

    Push-Location $project
    try {
        # Index / onboard project (documented behavior)
        Write-Host "Running: uv run serena project index"
        uv run serena project index
        if ($LASTEXITCODE -ne 0) {
            Write-Error "Indexing failed for project: $project"
            exit 1
        }

        Write-Host ""
        Write-Host "STATUS:"
        Write-Host "Project path : $project"
        Write-Host "Indexing     : OK"
    }
    finally {
        Pop-Location
    }

    $next = Read-Host "Proceed to next project? (y/n)"
    if ($next -ne "y") {
        Write-Host "Stopping as requested."
        break
    }
}

Write-Host ""
Write-Host "Done."
