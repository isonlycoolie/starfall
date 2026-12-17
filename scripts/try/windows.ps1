# Tries starfall on Windows with real programs and a pretend AI. Everything it saw is left in the folder given.
param([string]$Out)
$cli = "$(if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' })\dist\starfall-cli.exe"
New-Item -ItemType Directory -Force $Out | Out-Null
$ai = Start-Process node "$PSScriptRoot\ai.js $PSScriptRoot\windows.txt 1234" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told.txt"
Start-Sleep 1
$job = Start-Process $cli 'go --at http://127.0.0.1:1234/v1 -m pretend "try everything"' -PassThru -NoNewWindow -RedirectStandardOutput "$Out\job.txt"
if (-not $job.WaitForExit(100000)) { $job.Kill() }
# This one is done without the AI.
& $cli go --at http://127.0.0.1:1234/v1 -m pretend 'Wait, open Character Map, wait for Select to appear, click Select and then click Copy.'
Stop-Process -Id $ai.Id
Get-Content -Encoding utf8 "$Out\job.txt"
& $cli state 'Character Map'
& $cli see 'Character Map' "$Out\see.png"
exit 0
