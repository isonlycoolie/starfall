# Makes what people get: one folder, zipped, with the program and its voice. Nothing is downloaded later.
# -Native: build with what this machine has, as on a build server.
param([string]$Voice, [switch]$Native)
$ErrorActionPreference = 'Stop'
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = (New-Item -ItemType Directory -Force "$PSScriptRoot\..\target").FullName }
$out = "$env:CARGO_TARGET_DIR\package"
if ($Native) { cargo build --profile dist --locked --bin starfall }
else { & powershell -NoProfile -ExecutionPolicy Bypass -File "$PSScriptRoot\build.ps1" 'build --profile dist --offline --bin starfall -j 2' }
if ($LASTEXITCODE) { exit $LASTEXITCODE }
$inside = [Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes("$env:CARGO_TARGET_DIR\dist\starfall.exe"))
if ($inside -match 'VCRUNTIME\d+\.dll') { throw "starfall.exe needs $($Matches[0]), which a fresh Windows does not have" }
New-Item -ItemType Directory -Force "$out\starfall" | Out-Null
Copy-Item "$env:CARGO_TARGET_DIR\dist\starfall.exe" "$out\starfall\starfall.exe"
& "$PSScriptRoot\voice.ps1" -To "$out\starfall\voice" -From $Voice
if (Test-Path "$out\starfall-windows.zip") { Remove-Item "$out\starfall-windows.zip" }
& "$env:SystemRoot\System32\tar.exe" -a -cf "$out\starfall-windows.zip" -C $out starfall
Get-Item "$out\starfall-windows.zip" | Select-Object FullName, @{ n = 'MB'; e = { [int]($_.Length / 1MB) } }
