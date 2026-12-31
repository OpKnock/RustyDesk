# Builds RustyDesk's Shell Tools companion from the vendored WinRust tree (shell\winrust):
# every WinRust plugin into payload\, then plugin-launcher.exe with all of them embedded, copied out as
# RustyDesk-Shell-Tools.exe. The companion is optional: a failure here does not stop a RustyDesk release.
#
#   powershell -ExecutionPolicy Bypass -File scripts\build-winrust.ps1 [-Out publish-shell\RustyDesk-Shell-Tools.exe]
#
# Needs the Windows MSVC toolchain and a current stable Rust on PATH. Nothing on this machine's
# shell, taskbar or Explorer is touched by building it.
param([string]$Out = '')
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$winrust = Join-Path $root 'shell\winrust'
if (-not (Test-Path -LiteralPath (Join-Path $winrust 'Cargo.toml'))) {
    throw "WinRust source not found at $winrust"
}
if ($env:CARGO_TARGET_DIR -or $env:CARGO_BUILD_TARGET_DIR -or $env:CARGO_BUILD_TARGET) {
    throw 'Unset Cargo target directory/target overrides before building Shell Tools'
}
# WinRust's own build script: every plugin (payload\) and then the launcher.
& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $winrust 'scripts\build-all.ps1')
if ($LASTEXITCODE -ne 0) { throw "WinRust build failed ($LASTEXITCODE)" }
$exe = Join-Path $winrust 'target\release\plugin-launcher.exe'
if (-not (Test-Path -LiteralPath $exe -PathType Leaf)) { throw "Expected launcher build output not found: $exe" }
if ([string]::IsNullOrWhiteSpace($Out)) { $Out = Join-Path $root 'publish-shell\RustyDesk-Shell-Tools.exe' }
$dest = if ([IO.Path]::IsPathRooted($Out)) { $Out } else { Join-Path $root $Out }
New-Item -ItemType Directory -Force (Split-Path $dest -Parent) | Out-Null
Copy-Item -LiteralPath $exe -Destination $dest -Force
# Licences and attribution travel with the companion.
$licDir = Split-Path $dest -Parent
foreach ($name in 'LICENSE-MIT', 'LICENSE-APACHE', 'CONTRIBUTORS.md') {
    $src = Join-Path $winrust $name
    if (Test-Path -LiteralPath $src) { Copy-Item -LiteralPath $src -Destination (Join-Path $licDir "WinRust-$name") -Force }
}
$size = [math]::Round((Get-Item -LiteralPath $dest).Length / 1MB, 1)
Write-Host "done: $dest ($size MB)"
