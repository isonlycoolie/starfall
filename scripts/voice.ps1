# Puts the voice beside the program: the model, what finds speech in sound, and the engine that runs both.
# What is there already and right is kept. -From: a folder to take files from before downloading anything.
param([string]$To = "$(if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$PSScriptRoot\..\target" })\release\voice", [string]$From)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$source = 'https://github.com/k2-fsa/sherpa-onnx/releases/download'
$engine = "$source/v2.0.4/sherpa-onnx-v2.0.4-win-x64-shared-MT-Release-no-tts-lib.tar.bz2"
# From our own release: the project that made it replaces its file without a new name.
$model = 'https://github.com/isonlycoolie/starfall/releases/download/v0.1.9/starfall-windows.zip'
$files = @(
  @('sherpa-onnx-c-api.dll', $engine, '7040c4df0b2ef8aceed05e63e5ed97fc23377122b84a6b86798695f879dac57e'),
  @('onnxruntime.dll', $engine, '7f66f939a881baf4f46a2216496798edf4a1429878b646d12674aa62f27d8a25'),
  @('encoder.int8.onnx', $model, '269c3819b33395c9a85b68afa6378d76cb52ccb2f38cb9e657285c23e0a1ebe8'),
  @('decoder.int8.onnx', $model, '0222a86147299d4dee90edf95b6d13827edb42ad8b7c9cf0b2582f030937c0b5'),
  @('joiner.int8.onnx', $model, 'cbd02f3696e9944970111fb439d9c3fd365a80374565f13f2b9c7007d253fc98'),
  @('tokens.txt', $model, 'd58544679ea4bc6ac563d1f545eb7d474bd6cfa467f0a6e2c1dc1c7d37e3c35d'),
  @('silero_vad.onnx', $model, '9e2449e1087496d8d4caba907f23e0bd3f78d91fa552479bb9c23ac09cbb1fd6')
)
function Test-Right($path, $sum) { (Test-Path $path) -and (Get-FileHash $path).Hash -eq $sum }

New-Item -ItemType Directory -Force $To | Out-Null
$parts = "$To-parts"
foreach ($f in $files) {
  $name, $url, $sum = $f
  if (Test-Right "$To\$name" $sum) { continue }
  $place = if ($From) { $From } else { "$parts\$([IO.Path]::GetFileName($url))-files" }
  if (-not (Test-Path $place)) {
    New-Item -ItemType Directory -Force $place | Out-Null
    $got = "$place\$([IO.Path]::GetFileName($url))"
    "Getting $([IO.Path]::GetFileName($url))"
    Invoke-WebRequest $url -OutFile $got -UseBasicParsing
    & "$env:SystemRoot\System32\tar.exe" -xf $got -C $place
    if ($LASTEXITCODE) { throw "$got does not open" }
  }
  $found = Get-ChildItem $place -Recurse -Filter $name | Where-Object { Test-Right $_.FullName $sum } | Select-Object -First 1
  if (-not $found) { throw "$name is not the file expected" }
  Copy-Item $found.FullName "$To\$name"
}
if (Test-Path $parts) { Remove-Item -Recurse -Force $parts }
@'
# Threads without work sleep instead of spinning.
SessionConfig.session.intra_op.allow_spinning=0
SessionConfig.session.inter_op.allow_spinning=0
'@ | Set-Content -Encoding ascii "$To\engine.txt"
@'
The voice of starfall runs on this computer. It is made of:

Parakeet TDT 0.6B v3, by NVIDIA, licensed under CC BY 4.0
(https://creativecommons.org/licenses/by/4.0/), converted to 8-bit ONNX by the sherpa-onnx project.
sherpa-onnx, by the k2-fsa project, licensed under Apache 2.0.
ONNX Runtime, by Microsoft, licensed under MIT.
Silero VAD, by the Silero Team, licensed under MIT.
'@ | Set-Content -Encoding ascii "$To\LICENSES.txt"
"The voice is in $To"
