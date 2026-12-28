# Runs every lint and test that Windows can run.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Join-Path $PSScriptRoot '..')

cargo clippy -q --workspace --all-targets
cargo test -q --workspace
Write-Output 'All checks passed'
