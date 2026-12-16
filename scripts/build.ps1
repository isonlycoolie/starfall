# Builds starfall without Visual Studio: GNU Rust, LLVM's linker and Zig's dlltool.
# GNU ld must not be used: it corrupts the import tables Zig writes and the program crashes before main.
param([string]$Command = 'build --release')
$toolchain = '1.99.1-x86_64-pc-windows-gnu'
$bin = "$env:USERPROFILE\.rustup\toolchains\$toolchain\lib\rustlib\x86_64-pc-windows-gnu\bin" -replace '\\', '/'
if (-not $env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR = "$PSScriptRoot\..\target" }
$shim = "$env:CARGO_TARGET_DIR\shim"
if (-not (Test-Path "$shim\dlltool.exe")) {
  New-Item -ItemType Directory -Force $shim | Out-Null
  $csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
  & $csc /nologo /out:"$shim\dlltool.exe" "$PSScriptRoot\dlltool.cs"
}
$env:PATH = "$shim;$env:PATH"
$env:RUSTFLAGS = "-C linker=$bin/rust-lld.exe -C linker-flavor=ld.lld -A non_upper_case_globals"
Push-Location "$PSScriptRoot\.."
cmd /c "cargo +$toolchain $Command 2>&1"
$code = $LASTEXITCODE
Pop-Location
exit $code
