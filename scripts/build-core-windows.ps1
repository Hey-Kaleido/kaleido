# Builds the Rust core and regenerates the C# bindings used by apps/windows.
# -Arch x64 or -Arch arm64 picks the processor; the default is this PC's.
param([ValidateSet('x64', 'arm64')][string]$Arch = $(if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }))
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Join-Path $PSScriptRoot '..')

# The generator must match the uniffi version of kaleido-ffi.
$generator = 'v0.12.1+v0.32.2'
$target = if ($Arch -eq 'arm64') { 'aarch64-pc-windows-msvc' } else { 'x86_64-pc-windows-msvc' }
$out = 'apps/windows/Generated'

if (-not (Get-Command uniffi-bindgen-cs -ErrorAction SilentlyContinue)) {
    cargo install uniffi-bindgen-cs --git https://github.com/NordSecurity/uniffi-bindgen-cs --tag $generator
}
rustup target add $target
cargo build -q --release --target $target -p kaleido-ffi --lib
cargo build -q --release --target $target -p kaleido-agents --bin kaleido-hook

if (Test-Path $out) { Remove-Item $out -Recurse -Force }
New-Item -ItemType Directory $out | Out-Null
uniffi-bindgen-cs --library "target/$target/release/kaleido_core.dll" --out-dir $out
Copy-Item "target/$target/release/kaleido_core.dll", "target/$target/release/kaleido-hook.exe" $out
Write-Output "Core ready in $out for $Arch"
