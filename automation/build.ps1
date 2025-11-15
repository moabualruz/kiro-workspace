# Build script for Windows

Write-Host "Building workspace-tools..." -ForegroundColor Cyan

# Ensure we're in the automation directory
Set-Location $PSScriptRoot

# Build for current platform
Write-Host "`nBuilding for Windows..." -ForegroundColor Green
cargo build --release

if ($LASTEXITCODE -eq 0) {
    Write-Host "`nBuild complete!" -ForegroundColor Green
    Write-Host "Binary location: target\release\wst.exe" -ForegroundColor Cyan
    Write-Host "`nTo install globally:" -ForegroundColor Yellow
    Write-Host "  cargo install --path ." -ForegroundColor White
    Write-Host "`nTo add to PATH:" -ForegroundColor Yellow
    Write-Host "  Copy target\release\wst.exe to a directory in your PATH" -ForegroundColor White
} else {
    Write-Host "`nBuild failed!" -ForegroundColor Red
    exit 1
}
