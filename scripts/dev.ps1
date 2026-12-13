#!/usr/bin/env pwsh
# Single-command developer targets. The justfile delegates here, so both behave the same.
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('verify', 'dev-web', 'dev', 'ship', 'ship-push', 'ship-dry',
        'reset-flow', 'prompt-worker', 'prompt-audit')]
    [string]$Target = 'verify'
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'flow-common.ps1')

function Invoke-Verify {
    if (-not (Test-Path -LiteralPath (Join-Path $Root 'node_modules'))) {
        Invoke-Step pnpm @('install', '--frozen-lockfile')
    }
    Invoke-Step pnpm @('check')
    # Build before cargo check: tauri::generate_context! needs dist/ to exist.
    Invoke-Step pnpm @('build')
    Invoke-Step cargo @('fmt', '--manifest-path', 'src-tauri/Cargo.toml', '--check')
    Invoke-Step cargo @('clippy', '--manifest-path', 'src-tauri/Cargo.toml', '--all-targets', '--', '-D', 'warnings')
    # Builds the seed_demo example too.
    Invoke-Step cargo @('test', '--manifest-path', 'src-tauri/Cargo.toml', '--all-targets')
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
