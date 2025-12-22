$BasePath   = "$env:USERPROFILE\.local\share\opencode"
$ActivePath = "$BasePath\auth.json"
$StorePath  = "$BasePath\auth-openai-accounts.json"

$activeJson = Get-Content -Raw -Path $ActivePath | ConvertFrom-Json
$storeJson  = Get-Content -Raw -Path $StorePath  | ConvertFrom-Json

function Get-EmailFromJwt ($Jwt) {
    try {
        $payload = $Jwt.Split('.')[1]
        $payload += '=' * ((4 - $payload.Length % 4) % 4)
        $decoded = [System.Text.Encoding]::UTF8.GetString(
            [Convert]::FromBase64String($payload)
        ) | ConvertFrom-Json
        return $decoded.'https://api.openai.com/profile'.email
    } catch {
        return $null
    }
}

$currentEmail = Get-EmailFromJwt $activeJson.openai.access
$accounts     = $storeJson.accounts
$count        = $accounts.Count

if ($count -eq 0) {
    Write-Error "No OpenAI accounts configured"
    exit 1
}

$index = -1

for ($i = 0; $i -lt $count; $i++) {
    if ($accounts[$i].email -eq $currentEmail) {
        # write back updated tokens
        $accounts[$i].openai = $activeJson.openai
        $index = $i
        break
    }
}

$nextIndex = ($index + 1) % $count
$next      = $accounts[$nextIndex]

# activate next account
$activeJson.openai = $next.openai
$storeJson.accounts = $accounts

$activeJson | ConvertTo-Json -Depth 10 | Set-Content -Path $ActivePath
$storeJson  | ConvertTo-Json -Depth 10 | Set-Content -Path $StorePath

Write-Host "Active OpenAI account: $($next.alias) ($($next.email))"
