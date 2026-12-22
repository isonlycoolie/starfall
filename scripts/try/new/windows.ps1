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
Write-Host '== menus, again and again'; Stop-Process -Name notepad -Force
$again = Start-Process node "$PSScriptRoot\..\ai.js $PSScriptRoot\menus-windows.txt 1235" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told-menus.txt"; Start-Sleep 1
& $Cli go --at http://127.0.0.1:1235/v1 -m pretend 'try menus' | Select-String -NotMatch 'first word'
Stop-Process -Id $ai.Id, $page.Id, $again.Id
exit 0
