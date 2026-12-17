# Makes what people get: an installer, and the same folder zipped, with the program and its voice. The small package
# beside them has only the program, for those who have starfall already.
# -Native: build with what this machine has, as on a build server.
param([string]$Voice, [string]$Inno, [switch]$Native)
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
& "$env:SystemRoot\System32\tar.exe" -czf "$out\starfall-windows-update.tar.gz" -C "$out\starfall" starfall.exe
if (-not $Inno) { $Inno = (Get-Command iscc -ErrorAction SilentlyContinue).Source }
if (-not $Inno) { $Inno = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" }
$version = [regex]::Match((Get-Content -Raw "$PSScriptRoot\..\Cargo.toml"), '(?m)^version = "(.*?)"').Groups[1].Value
if (Test-Path $Inno) {
    & $Inno /Qp "/DVersion=$version" "/DFrom=$out\starfall" "/DTo=$out" "$PSScriptRoot\installer.iss"
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
} elseif ($Native) { throw 'Inno Setup is missing' } else { 'Without Inno Setup there is no installer' }
Get-Item "$out\starfall-*" | Select-Object FullName, @{ n = 'MB'; e = { [int]($_.Length / 1MB) } }
