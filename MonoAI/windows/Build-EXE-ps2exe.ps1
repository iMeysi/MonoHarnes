$ErrorActionPreference = "Stop"

try {
    Install-PackageProvider -Name NuGet -MinimumVersion 2.8.5.201 -Force -Scope CurrentUser | Out-Null
} catch {}

if (-not (Get-Module -ListAvailable -Name ps2exe)) {
    Write-Host "Installing ps2exe module for current user..." -ForegroundColor Cyan
    Install-Module -Name ps2exe -Scope CurrentUser -Force -AllowClobber
}

$winDir = $PSScriptRoot
$rootDir = Split-Path $winDir -Parent
$inputPs1 = Join-Path $winDir "MonoAI-App.ps1"
$iconFile = Join-Path $winDir "monoai.ico"
$outputExe = Join-Path $rootDir "MonoAI.exe"

Invoke-PS2EXE `
    -inputFile $inputPs1 `
    -outputFile $outputExe `
    -iconFile $iconFile `
    -noConsole `
    -title "MonoAI Harness" `
    -product "MonoAI Code Harness" `
    -version "3.7.0.0"

Write-Host "Built successfully: $outputExe" -ForegroundColor Green
