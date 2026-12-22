param([string]$Out, [string]$Cli)
New-Item -ItemType Directory -Force $Out | Out-Null
$page = Start-Process python "-m http.server 8000 --directory $PSScriptRoot\..\new" -PassThru -NoNewWindow -RedirectStandardError "$Out\page.txt"
Start-Process msedge '--no-first-run --no-default-browser-check http://127.0.0.1:8000/page.html'
Start-Sleep 10
foreach ($round in 1..6) {
  Stop-Process -Name notepad -Force -ErrorAction SilentlyContinue
  $port = 1234 + $round
  $ai = Start-Process node "$PSScriptRoot\..\ai.js $PSScriptRoot\..\new\menus-windows.txt $port" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told-$round.txt"; foreach ($i in 1..40) { if (Test-NetConnection 127.0.0.1 -Port $port -InformationLevel Quiet -WarningAction SilentlyContinue) { break }; Start-Sleep 1 }
  $job = Start-Process $Cli "go --at http://127.0.0.1:$port/v1 -m pretend `"try menus`"" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\job-$round.txt" -RedirectStandardError "$Out\trace-$round.txt"
  if (-not $job.WaitForExit(60000)) { $job.Kill() }
  Stop-Process -Id $ai.Id; Start-Sleep 1
  Get-Process | Where-Object MainWindowTitle | ForEach-Object { "round $round window: $($_.MainWindowTitle)" }
}
Stop-Process -Id $page.Id
exit 0
