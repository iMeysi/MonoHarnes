$scriptDir = if ($PSScriptRoot) { $PSScriptRoot } else { [System.AppDomain]::CurrentDomain.BaseDirectory }
$candidates = @(
    (Join-Path $scriptDir "monoai.html"),
    (Join-Path (Split-Path $scriptDir -Parent) "monoai.html")
)
$htmlPath = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1

if (-not $htmlPath) {
    Add-Type -AssemblyName PresentationFramework
    [System.Windows.MessageBox]::Show("monoai.html was not found next to MonoAI.exe.", "MonoAI Harness", "OK", "Error")
    exit 1
}

$uri = (New-Object System.Uri($htmlPath)).AbsoluteUri
$args = "--app=$uri --window-size=1420,900"

foreach ($browser in @("msedge.exe", "brave.exe", "chrome.exe")) {
    try {
        Start-Process $browser -ArgumentList $args -ErrorAction Stop
        exit 0
    } catch {}
}
Start-Process $uri
