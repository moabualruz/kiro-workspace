# Reproducibility Test for Build Output

Write-Host "=== Build Reproducibility Test ===" -ForegroundColor Cyan
Write-Host ""

# Test 1: Clean builds with same environment
Write-Host "Test 1: Three consecutive clean builds" -ForegroundColor Yellow
Write-Host ""

$hashes = @()

for ($i = 1; $i -le 3; $i++) {
    Write-Host "Build $i starting..." -ForegroundColor Gray
    cargo clean 2>&1 | Out-Null
    cargo build --release 2>&1 | Select-String "Finished" | Out-Null
    
    $binary = "target/release/wst.exe"
    if (Test-Path $binary) {
        $hash = (Get-FileHash $binary -Algorithm SHA256).Hash
        $hashes += $hash
        Write-Host "Build $i Hash: $hash" -ForegroundColor Green
    }
}

Write-Host ""
Write-Host "Hash Comparison:" -ForegroundColor Yellow

if ($hashes[0] -eq $hashes[1] -and $hashes[1] -eq $hashes[2]) {
    Write-Host "✅ All three builds are IDENTICAL" -ForegroundColor Green
    Write-Host "Build output is reproducible!" -ForegroundColor Green
} else {
    Write-Host "⚠️ Builds differ:" -ForegroundColor Yellow
    Write-Host "Build 1 vs Build 2: "
    Write-Host "Build 2 vs Build 3: "
    Write-Host "Build 1 vs Build 3: "
}
