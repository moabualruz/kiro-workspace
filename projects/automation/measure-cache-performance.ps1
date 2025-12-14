# Script to measure caching performance
# Compares first build (no cache) vs second build (with cache)

Write-Host "=== Caching Performance Measurement ===" -ForegroundColor Cyan
Write-Host ""

# First build (clean)
Write-Host "Step 1: Cleaning build artifacts..." -ForegroundColor Yellow
cargo clean | Out-Null
Write-Host "Clean complete." -ForegroundColor Green
Write-Host ""

Write-Host "Step 2: First build (no cache)..." -ForegroundColor Yellow
$start1 = Get-Date
cargo build --release 2>&1 | Out-Null
$end1 = Get-Date
$time1 = ($end1 - $start1).TotalSeconds
Write-Host "First build completed in $time1 seconds" -ForegroundColor Green
Write-Host ""

# Second build (with cache)
Write-Host "Step 3: Second build (with cache)..." -ForegroundColor Yellow
$start2 = Get-Date
cargo build --release 2>&1 | Out-Null
$end2 = Get-Date
$time2 = ($end2 - $start2).TotalSeconds
Write-Host "Second build completed in $time2 seconds" -ForegroundColor Green
Write-Host ""

# Calculate improvement
$improvement = (($time1 - $time2) / $time1) * 100
Write-Host "=== Results ===" -ForegroundColor Cyan
Write-Host "First build (no cache):  $time1 seconds"
Write-Host "Second build (cached):   $time2 seconds"
Write-Host "Improvement:             $improvement% faster"
Write-Host ""

if ($improvement -ge 30) {
    Write-Host "PASS: Caching achieves 30%+ improvement target" -ForegroundColor Green
    exit 0
} else {
    Write-Host "FAIL: Caching only achieves $improvement% improvement (target: 30%+)" -ForegroundColor Red
    exit 1
}
