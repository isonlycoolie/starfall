# Old and new in turns on the same page: rounds.ps1 <folder for results> <rounds> <name=program> ...
param([string]$Out, [int]$Rounds, [Parameter(ValueFromRemainingArguments = $true)][string[]]$Builds)
New-Item -ItemType Directory -Force $Out | Out-Null
$lab = Start-Process node "$PSScriptRoot\lab.js 4600 $Out\rows.txt" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\lab.txt" -RedirectStandardError "$Out\lab-errors.txt"
Start-Sleep 2
$edge = @('C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe', 'C:\Program Files\Microsoft\Edge\Application\msedge.exe') | Where-Object { Test-Path $_ } | Select-Object -First 1
Start-Process $edge "--user-data-dir=$Out\profile --no-first-run --no-default-browser-check --disable-sync --hide-crash-restore-bubble --start-maximized http://127.0.0.1:4600/lab"
Start-Sleep 12
foreach ($r in 1..$Rounds) {
  $order = if ($r % 2) { $Builds } else { $Builds[($Builds.Count - 1)..0] }
  foreach ($b in $order) {
    $name, $exe = $b -split '=', 2
    Invoke-WebRequest "http://127.0.0.1:4600/begin?who=$name&round=$r" -UseBasicParsing | Out-Null
    $p = Start-Process $exe 'go --at http://127.0.0.1:4600/v1 -m pretend "try the lab"' -PassThru -NoNewWindow -RedirectStandardOutput "$Out\$name-$r.txt"
    $null = $p.Handle
    if (-not $p.WaitForExit(90000)) { $p.Kill(); "$name $r stopped after 90 s" }
    "{0} {1}: {2:n1} s of processor, {3:n0} MB at most" -f $name, $r, $p.TotalProcessorTime.TotalSeconds, ($p.PeakWorkingSet64 / 1MB)
  }
}
Stop-Process -Id $lab.Id
Remove-Item -Recurse -Force "$Out\profile" -ErrorAction SilentlyContinue
