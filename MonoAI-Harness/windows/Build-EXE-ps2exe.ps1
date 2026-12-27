$ErrorActionPreference = "Stop"

if (-not (Get-Module -ListAvailable -Name ps2exe)) {
    Write-Host "Installing ps2exe module for current user..." -ForegroundColor Cyan
    Install-Module -Name ps2exe -Scope CurrentUser -Force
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
    -version "2.0.0.0"

Write-Host "Built successfully: $outputExe" -ForegroundColor Green
