# Every recipe delegates to scripts/dev.ps1 (PowerShell 7) so the two entry points can't drift.
set windows-shell := ["pwsh", "-NoLogo", "-NoProfile", "-Command"]

run := "pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File scripts/dev.ps1"

default: verify

# svelte-check + vite build + cargo check
verify:
    {{run}} verify

# frontend only, in a plain browser on :1420
dev-web:
    {{run}} dev-web

# the Tauri app
dev:
    {{run}} dev

# checks, then commit from .lapis/change.json
ship:
    {{run}} ship

# ship, then push the current branch
ship-push:
    {{run}} ship-push

# validate change.json, branch and audit gate only
ship-dry:
    {{run}} ship-dry

# empty the .lapis/ flow files
reset-flow:
    {{run}} reset-flow

# copy the worker handoff prompt
prompt-worker:
    {{run}} prompt-worker

# copy the auditor handoff prompt
prompt-audit:
    {{run}} prompt-audit

# installers without updater signing (NSIS on Windows)
bundle:
    {{run}} bundle

# download the pinned official extensions into src-tauri/resources/extensions
fetch-extensions:
    {{run}} fetch-extensions

# docs/reference/ covers every command, event and api method
docs-check:
    {{run}} docs-check
