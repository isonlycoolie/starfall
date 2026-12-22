param([string]$Out, [string]$Cli)
New-Item -ItemType Directory -Force $Out | Out-Null
$page = Start-Process python "-m http.server 8000 --directory $PSScriptRoot" -PassThru -NoNewWindow -RedirectStandardError "$Out\page.txt"
$ai = Start-Process node "$PSScriptRoot\..\ai.js $PSScriptRoot\windows.txt 1234" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told.txt"
Start-Process msedge '--no-first-run --no-default-browser-check http://127.0.0.1:8000/page.html'
Start-Sleep 10
$job = Start-Process $Cli 'go --at http://127.0.0.1:1234/v1 -m pretend "try everything"' -PassThru -NoNewWindow -RedirectStandardOutput "$Out\job.txt"
if (-not $job.WaitForExit(150000)) { $job.Kill() }
Get-Content -Encoding utf8 "$Out\job.txt"
Write-Host '== told'; Get-Content -Encoding utf8 "$Out\told.txt" -TotalCount 400
foreach ($round in 1..4) {
  Write-Host "== menus, again and again, $round"; Stop-Process -Name notepad -Force -ErrorAction SilentlyContinue
  $port = 1234 + $round
  $again = Start-Process node "$PSScriptRoot\..\ai.js $PSScriptRoot\menus-windows.txt $port" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told-menus-$round.txt"; foreach ($i in 1..40) { if (Test-NetConnection 127.0.0.1 -Port $port -InformationLevel Quiet -WarningAction SilentlyContinue) { break }; Start-Sleep 1 }
  & $Cli go --at "http://127.0.0.1:$port/v1" -m pretend 'try menus' | Select-String -NotMatch 'first word'
  Stop-Process -Id $again.Id
  if (Get-Process | Where-Object { $_.MainWindowTitle -match 'bing|help' }) { Write-Host '- FAULT: it opened the help page' }
}
Stop-Process -Id $ai.Id, $page.Id
exit 0
