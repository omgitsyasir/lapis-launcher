#!/usr/bin/env pwsh
# Disk-safe developer launcher runner with ephemeral clone-to-temp and stale temp sweeping.
[CmdletBinding()]
param(
    [ValidateSet('prompt', 'clone-live', 'temp', 'live', 'mock')]
    [string]$Mode = 'prompt'
)

$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path -Parent $PSScriptRoot
$LiveDir = Join-Path $env:LOCALAPPDATA 'dev.lapis.launcher-gpui'
$TempPrefix = 'lapis-gpui-dev-'

# Always sweep orphaned temp folders left behind by previous crashed dev sessions.
Get-ChildItem -LiteralPath $env:TEMP -Directory -Filter "$TempPrefix*" -ErrorAction SilentlyContinue | ForEach-Object {
    try { Remove-Item -LiteralPath $_.FullName -Recurse -Force -ErrorAction Stop } catch { }
}

if ($Mode -eq 'prompt') {
    Write-Host ""
    Write-Host "Lapis Launcher Dev Runner (v0.1.0-gpui.1)" -ForegroundColor Cyan
    Write-Host "  [1] Clone release data to temp  (safe, auto-deletes on close) [default]"
    Write-Host "  [2] Fresh empty temp directory  (blank slate, auto-deletes on close)"
    Write-Host "  [3] Mock data                   (in-memory, zero disk writes)"
    Write-Host "  [4] Live release directory      ($LiveDir)"
    $choice = Read-Host "Select mode [1-4]"
    $Mode = switch ($choice.Trim()) {
        '2' { 'temp' }
        '3' { 'mock' }
        '4' { 'live' }
        default { 'clone-live' }
    }
}

$TempDir = $null
$LaunchArgs = @()

try {
    if ($Mode -eq 'mock') {
        $LaunchArgs = @('--mock')
        Write-Host "Launching in MOCK mode (in-memory, zero disk writes)..." -ForegroundColor Green
    }
    elseif ($Mode -eq 'temp') {
        $TempDir = Join-Path $env:TEMP "$TempPrefix$([guid]::NewGuid().ToString('N').Substring(0, 8))"
        New-Item -ItemType Directory -Path $TempDir -Force | Out-Null
        $env:LAPIS_DATA_DIR = $TempDir
        Write-Host "Launching with FRESH temp dir: $TempDir (auto-deletes on exit)" -ForegroundColor Green
    }
    elseif ($Mode -eq 'clone-live') {
        $TempDir = Join-Path $env:TEMP "$TempPrefix$([guid]::NewGuid().ToString('N').Substring(0, 8))"
        New-Item -ItemType Directory -Path $TempDir -Force | Out-Null
        if (Test-Path -LiteralPath $LiveDir) {
            Write-Host "Cloning live DB & config to temp (skipping heavy media cache)..." -ForegroundColor DarkCyan
            Get-ChildItem -LiteralPath $LiveDir -Force | Where-Object { $_.Name -ne 'media' -and $_.Name -ne 'cache' } | ForEach-Object {
                Copy-Item -LiteralPath $_.FullName -Destination (Join-Path $TempDir $_.Name) -Recurse -Force
            }
        }
        else {
            Write-Host "No existing release data at $LiveDir yet; starting with empty temp dir." -ForegroundColor DarkGray
        }
        $env:LAPIS_DATA_DIR = $TempDir
        Write-Host "Launching in SAFE CLONE mode: $TempDir (auto-deletes on exit)" -ForegroundColor Green
    }
    else {
        Remove-Item Env:LAPIS_DATA_DIR -ErrorAction SilentlyContinue
        Write-Host "Launching against LIVE release data: $LiveDir" -ForegroundColor Yellow
    }

    Push-Location $RepoRoot
    $exe = Join-Path $RepoRoot 'target\debug\lapis-launcher.exe'
    $env:CARGO_INCREMENTAL = '0'
    & cargo build -p lapis-launcher
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & $exe @LaunchArgs
    $exitCode = $LASTEXITCODE
}
finally {
    Pop-Location -ErrorAction SilentlyContinue
    Remove-Item Env:LAPIS_DATA_DIR -ErrorAction SilentlyContinue
    if ($TempDir -and (Test-Path -LiteralPath $TempDir)) {
        try {
            Remove-Item -LiteralPath $TempDir -Recurse -Force -ErrorAction Stop
            Write-Host "Cleaned up temp dir: $TempDir" -ForegroundColor DarkGray
        }
        catch {
            Write-Warning "Could not remove temp dir $TempDir (it will be swept on next launch): $_"
        }
    }
}

exit $exitCode
