param([string]$Out, [string]$Cli)
New-Item -ItemType Directory -Force $Out | Out-Null
foreach ($round in 1..3) {
  Stop-Process -Name notepad -Force -ErrorAction SilentlyContinue
  $port = 1234 + $round
  $ai = Start-Process node "$PSScriptRoot\..\ai.js $PSScriptRoot\..\new\menus-windows.txt $port" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told-$round.txt"; Start-Sleep 1
  $job = Start-Process $Cli "go --at http://127.0.0.1:$port/v1 -m pretend `"try menus`"" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\job-$round.txt" -RedirectStandardError "$Out\trace-$round.txt"
  if (-not $job.WaitForExit(90000)) { $job.Kill() }
  Stop-Process -Id $ai.Id
  Get-Process | Where-Object MainWindowTitle | ForEach-Object { "window: $($_.MainWindowTitle)" }
}
exit 0
