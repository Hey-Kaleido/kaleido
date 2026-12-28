# Runs every lint and test that Windows can run. Core bindings must be current: see build-core-windows.ps1.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Join-Path $PSScriptRoot '..')

cargo clippy -q --workspace --all-targets
cargo test -q --workspace
$solution = Get-ChildItem apps/windows -File | Where-Object Extension -In '.sln', '.slnx' | Select-Object -First 1
if ($solution) {
    dotnet format $solution.FullName --verify-no-changes
    dotnet test $solution.FullName
}
Write-Output 'All checks passed'
