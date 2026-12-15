#!/usr/bin/env pwsh
# Single-command developer targets. The justfile delegates here, so both behave the same.
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('verify', 'dev-web', 'dev', 'ship', 'ship-push', 'ship-dry',
        'reset-flow', 'prompt-worker', 'prompt-audit', 'bundle', 'docs-check', 'fetch-extensions')]
    [string]$Target = 'verify'
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'flow-common.ps1')

function Invoke-Verify {
    if (-not (Test-Path -LiteralPath (Join-Path $Root 'node_modules'))) {
        Invoke-Step pnpm @('install', '--frozen-lockfile')
    }
    Invoke-Step pnpm @('check')
    Invoke-Step pnpm @('test')
    # Build before cargo check: tauri::generate_context! needs dist/ to exist.
    Invoke-Step pnpm @('build')
    Invoke-Step cargo @('fmt', '--manifest-path', 'src-tauri/Cargo.toml', '--check')
    Invoke-Step cargo @('clippy', '--manifest-path', 'src-tauri/Cargo.toml', '--all-targets', '--', '-D', 'warnings')
    # Builds the seed_demo example too.
    Invoke-Step cargo @('test', '--manifest-path', 'src-tauri/Cargo.toml', '--all-targets')
    Invoke-Step node @('scripts/docs/check.ts')
}

function Invoke-Bundle {
    if (-not (Test-Path -LiteralPath (Join-Path $Root 'node_modules'))) {
        Invoke-Step pnpm @('install', '--frozen-lockfile')
    }
    Invoke-Step node @('scripts/release/fetch-extensions.ts')
    # The base config has createUpdaterArtifacts false, so no signing key is needed here.
    if ($IsWindows) {
        Invoke-Step pnpm @('tauri', 'build', '--bundles', 'nsis')
    }
    else {
        Invoke-Step pnpm @('tauri', 'build', '--bundles', 'appimage,deb')
    }
    $found = @()
    foreach ($kind in 'nsis', 'appimage', 'deb') {
        $dir = Join-Path $Root "src-tauri/target/release/bundle/$kind"
        if (Test-Path -LiteralPath $dir) {
            $found += Get-ChildItem -LiteralPath $dir -File |
                Where-Object { $_.Extension -in '.exe', '.AppImage', '.deb' }
        }
    }
    if ($found.Count -eq 0) {
        throw 'The build finished but no installer was found under src-tauri/target/release/bundle.'
    }
    foreach ($file in $found) {
        Write-Host ("installer: {0} ({1:N1} MB)" -f $file.FullName, ($file.Length / 1MB))
    }
}

Push-Location $Root
try {
    switch ($Target) {
        'verify' { Invoke-Verify }
        'dev-web' { Invoke-Step pnpm @('dev') }
        'dev' { Invoke-Step pnpm @('tauri', 'dev') }
        'ship' { & "$PSScriptRoot/ship.ps1" }
        'ship-push' { & "$PSScriptRoot/ship.ps1" -Push }
        'ship-dry' { & "$PSScriptRoot/ship.ps1" -DryRun }
        'reset-flow' { & "$PSScriptRoot/reset-flow.ps1" }
        'prompt-worker' { & "$PSScriptRoot/handoff.ps1" -Role worker }
        'prompt-audit' { & "$PSScriptRoot/handoff.ps1" -Role audit }
        'bundle' { Invoke-Bundle }
        'docs-check' { Invoke-Step node @('scripts/docs/check.ts') }
        'fetch-extensions' { Invoke-Step node @('scripts/release/fetch-extensions.ts') }
    }
}
catch {
    # One line per failure instead of a PowerShell stack view.
    Write-Host "error: $($_.Exception.Message)" -ForegroundColor Red
    exit 1
}
finally {
    Pop-Location
}
