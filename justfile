# Pure Rust GPUI Workspace (Lapis Launcher v0.1.0-gpui.1)
set windows-shell := ["pwsh", "-NoLogo", "-NoProfile", "-Command"]

default: verify

# Build and run with interactive mode prompt (default: clone live data to auto-deleted temp dir)
dev:
    pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File scripts/dev.ps1 -Mode prompt

# Safe clone of release data into an ephemeral temp dir (auto-deleted on close)
dev-clone:
    pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File scripts/dev.ps1 -Mode clone-live

# Blank ephemeral temp dir (auto-deleted on close)
dev-temp:
    pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File scripts/dev.ps1 -Mode temp

# Run directly against the live release data dir (%LOCALAPPDATA%\dev.lapis.launcher-gpui)
dev-live:
    pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File scripts/dev.ps1 -Mode live

# Run with rich in-memory mock data (zero disk writes)
dev-mock:
    pwsh -NoLogo -NoProfile -ExecutionPolicy Bypass -File scripts/dev.ps1 -Mode mock

# Run with empty in-memory mock data
dev-mock-empty:
    cargo run -p lapis-launcher -- --mock-empty

# Remove stale debug incremental caches and orphaned temp dev dirs to prevent disk bloat
clean-bloat:
    pwsh -NoLogo -NoProfile -Command "Remove-Item -Recurse -Force -ErrorAction SilentlyContinue target/debug/incremental; Get-ChildItem -LiteralPath \$env:TEMP -Directory -Filter 'lapis-gpui-dev-*' -ErrorAction SilentlyContinue | Remove-Item -Recurse -Force -ErrorAction SilentlyContinue; Write-Host 'Swept incremental cache and stale temp dev dirs.'"

# Check formatting, lints, tests, and docs/safety gates
verify:
    cargo fmt --check
    cargo clippy -p lapis-launcher -p xtask --all-targets --no-deps -- -D warnings
    cargo test --workspace
    cargo run -p xtask -- docs-check

# Format, lint and test the Rune launcher (what Windows releases ship) and its HUD
verify-rune:
    cd rune-trial; cargo fmt --check; if ($?) { cargo clippy --all-targets -- -D warnings }; if ($?) { cargo test }; exit $LASTEXITCODE
    cd rune-trial/hud; cargo fmt --check; if ($?) { cargo clippy --all-targets -- -D warnings }; if ($?) { cargo test }; exit $LASTEXITCODE

# Run the Rune launcher with an invented library
dev-rune:
    cd rune-trial; $env:LAPIS_TRIAL_MOCK='1'; cargo run

# Download pinned official extensions into resources/extensions/
fetch-extensions:
    cargo run -p xtask -- fetch-extensions

# Run docs and safety checks (dispatch parity, bundled pins, no legacy logo, no unwrap/expect)
docs-check:
    cargo run -p xtask -- docs-check

# Build optimized release binary (CARGO_INCREMENTAL=0 prevents bloat)
build-release:
    pwsh -NoLogo -NoProfile -Command "\$env:CARGO_INCREMENTAL='0'; cargo build --release -p lapis-launcher"
