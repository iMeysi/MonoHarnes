# MonoAI Windows Launcher (Auto-starts CORS-free local bridge + opens App Mode)
$scriptDir = if ($PSScriptRoot) { $PSScriptRoot } else { [System.AppDomain]::CurrentDomain.BaseDirectory }
$rootDir = if (Test-Path (Join-Path $scriptDir "monoai.html")) { $scriptDir } else { Split-Path $scriptDir -Parent }
$winDir = if (Test-Path (Join-Path $scriptDir "monoai-bridge.py")) { $scriptDir } else { Join-Path $rootDir "windows" }
$bridgePy = Join-Path $winDir "monoai-bridge.py"
$proxyPs1 = Join-Path $winDir "monoai-proxy.ps1"
$port = 4731
$url = "http://127.0.0.1:$port/"

function Test-MonoBridge {
    try {
        $r = Invoke-WebRequest -Uri "http://127.0.0.1:$port/ping" -UseBasicParsing -TimeoutSec 1 -ErrorAction Stop
        return ($r.StatusCode -eq 200)
    } catch {
        return $false
    }
}

if (-not (Test-MonoBridge)) {
    $started = $false
    if (Test-Path $bridgePy) {
        foreach ($py in @("pythonw.exe", "python.exe", "py.exe")) {
            $cmd = Get-Command $py -ErrorAction SilentlyContinue
            if ($cmd) {
                try {
                    Start-Process -FilePath $cmd.Source -ArgumentList "`"$bridgePy`" --port $port --cwd `"$rootDir`"" -WindowStyle Hidden -ErrorAction Stop
                    $started = $true
                    break
                } catch {}
            }
        }
    }
    if (-not $started -and (Test-Path $proxyPs1)) {
        try {
            Start-Process -FilePath "powershell.exe" -ArgumentList "-NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$proxyPs1`" -Port $port" -WindowStyle Hidden -ErrorAction Stop
            $started = $true
        } catch {}
    }
    for ($i = 0; $i -lt 20; $i++) {
        if (Test-MonoBridge) { break }
        Start-Sleep -Milliseconds 150
    }
}

$targetUri = if (Test-MonoBridge) { $url } else { (New-Object System.Uri((Join-Path $rootDir "monoai.html"))).AbsoluteUri }
$args = "--app=$targetUri --window-size=1420,900"

foreach ($browser in @("msedge.exe", "brave.exe", "chrome.exe")) {
    try {
        Start-Process $browser -ArgumentList $args -ErrorAction Stop
        exit 0
    } catch {}
}
Start-Process $targetUri
