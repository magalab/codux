param(
    [string]$Target = "x86_64-pc-windows-msvc",
    [switch]$SkipRun
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
Set-Location $RepoRoot

$env:RUST_BACKTRACE = "1"

Write-Host "Repository: $RepoRoot"
Write-Host "Target: $Target"
cargo --version

cargo build -p codux -p codux-wrapper-helper --release --target $Target

$releaseDir = Join-Path $RepoRoot "target\$Target\release"

if (-not $SkipRun) {
    $exe = Join-Path $releaseDir "codux.exe"
    if (-not (Test-Path $exe)) {
        throw "Built executable was not found: $exe"
    }
    & $exe --version

    $helper = Join-Path $releaseDir "codux-wrapper-helper.exe"
    if (-not (Test-Path $helper)) {
        throw "Built wrapper helper was not found: $helper"
    }
    $env:TOOL_NAME = "codex"
    & $helper --codux-wrapper-helper tool-memory-injection
    if ($LASTEXITCODE -ne 0) {
        throw "wrapper helper smoke failed with exit code $LASTEXITCODE"
    }
}
