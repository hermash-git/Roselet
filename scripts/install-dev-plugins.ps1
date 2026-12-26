# Builds the Tailscale plugin from this checkout and copies it where Roselet looks for
# plugins on Windows. For testing before it is published on GitHub. The Docker plugin has its
# own repository and script: https://github.com/hermash-git/sshrust-docker
# Run from the repository root:  powershell -ExecutionPolicy Bypass -File scripts\install-dev-plugins.ps1
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)

rustup target add wasm32-unknown-unknown
cargo build --release -p roselet-plugin-tailscale --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$root = Join-Path $env:APPDATA "roselet\data\plugins"
foreach ($id in @("tailscale")) {
    $dir = Join-Path $root $id
    New-Item -ItemType Directory -Force $dir | Out-Null
    Copy-Item "plugins\$id\plugin.toml" (Join-Path $dir "plugin.toml") -Force
    Copy-Item "target\wasm32-unknown-unknown\release\roselet_plugin_$id.wasm" (Join-Path $dir "plugin.wasm") -Force
    Write-Host "installed $id in $dir"
}
Write-Host "Open Roselet > Plugins > Refresh, then authorise each plugin."
