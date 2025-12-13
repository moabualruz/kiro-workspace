$path = "tasks.md"

$lines = Get-Content $path

for ($i = 857; $i -lt $lines.Count; $i++) {
    $lines[$i] = $lines[$i] -replace '(-\s*\[\s*\]\s*)(\d+)(\.)', {
        $_.Groups[1].Value + ([int]$_.Groups[2].Value + 12) + $_.Groups[3].Value
    }
}

Copy-Item $path "$path.bak" -Force
Set-Content $path $lines
