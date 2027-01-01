# Old and new in turns on the same page: rounds.ps1 <folder for results> <first round> <rounds> <name=program> ...
param([string]$Out, [int]$From, [int]$Rounds, [Parameter(ValueFromRemainingArguments = $true)][string[]]$Builds)
New-Item -ItemType Directory -Force $Out | Out-Null
$lab = Start-Process node "$PSScriptRoot\lab.js 4600 $Out\rows.txt" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\lab.txt" -RedirectStandardError "$Out\lab-errors.txt"
Start-Sleep 2
$edge = @('C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe', 'C:\Program Files\Microsoft\Edge\Application\msedge.exe') | Where-Object { Test-Path $_ } | Select-Object -First 1
Start-Process $edge "--user-data-dir=$Out\profile --no-first-run --no-default-browser-check --disable-sync --hide-crash-restore-bubble --start-maximized http://127.0.0.1:4600/lab"
Start-Sleep 12
$web = 'http://127.0.0.1:4600'
function Invoke-Build([string]$Exe, [string]$Words, [string]$Log) {
  $p = Start-Process $Exe "go --at $web/v1 -m pretend $Words" -PassThru -NoNewWindow -RedirectStandardOutput $Log -RedirectStandardError "$Log.err.txt"
  $null = $p.Handle
  $most = 0; $clock = [Diagnostics.Stopwatch]::StartNew()
  while (-not $p.WaitForExit(200)) {
    $p.Refresh(); $most = [math]::Max($most, $p.WorkingSet64)
    if ($clock.Elapsed.TotalSeconds -gt 90) { $p.Kill(); "$Log stopped after 90 s" }
  }
  "{0}: {1:n1} s of processor, {2:n0} MB at most" -f (Split-Path -Leaf $Log), $p.TotalProcessorTime.TotalSeconds, ($most / 1MB)
}
foreach ($r in $From..($From + $Rounds - 1)) {
  $order = if ($r % 2) { $Builds } else { $Builds[($Builds.Count - 1)..0] }
  foreach ($b in $order) {
    $name, $exe = $b -split '=', 2
    foreach ($job in 'dead', 'wait', 'shut', 'pop', 'send') {
      if ($job -eq 'send') { Start-Process $edge "--user-data-dir=$Out\profile http://127.0.0.1:4600/lab?form=1"; Start-Sleep 3 }
      Invoke-WebRequest "$web/blind?who=$name&round=$r&job=$job" -UseBasicParsing | Out-Null
      Invoke-Build $exe '"send the slip in the lab"' "$Out\$name-$r-$job.txt"
      $said = (Get-Content "$Out\$name-$r-$job.txt" -Raw); $ms = 0
      if ($said -match '(?m)^([\d.,]+) s \(and') { $ms = [math]::Round(1000 * [double]$Matches[1]) }
      $tail = [uri]::EscapeDataString(($said -split "\r?\n" | Select-Object -Last 5) -join " ")
      Invoke-WebRequest "$web/judge?ms=$ms&said=$tail" -UseBasicParsing | Out-Null
      if ($job -eq 'send') { Add-Type -AssemblyName System.Windows.Forms; Start-Sleep 1; [Windows.Forms.SendKeys]::SendWait('^w'); Start-Sleep 1 }
    }
    if ($env:ONLY_BLIND) { continue }
    Invoke-WebRequest "$web/begin?who=$name&round=$r" -UseBasicParsing | Out-Null
    Invoke-Build $exe '"try the lab"' "$Out\$name-$r.txt"
    # The same job twice: in one program if it can, as the app does it, else in two.
    Invoke-WebRequest "$web/begin?who=$name&round=$r&again=1" -UseBasicParsing | Out-Null
    $job = '"Write Asha Juma in the lab"'
    if ($name -eq 'new') { Invoke-Build $exe "--twice $job" "$Out\$name-$r-again.txt" }
    else { 1..2 | ForEach-Object { Invoke-Build $exe $job "$Out\$name-$r-again-$_.txt" } }
    $took = Get-ChildItem "$Out\$name-$r-again*.txt" | Sort-Object Name | Get-Content | Select-String '^([\d.,]+) s \(and'
    $names = 'a job, the first time', 'the same job again'
    0..1 | Where-Object { $_ -lt @($took).Count } | ForEach-Object {
      $ms = [math]::Round(1000 * [double]@($took)[$_].Matches[0].Groups[1].Value)
      Invoke-WebRequest "$web/took?name=$($names[$_])&ms=$ms" -UseBasicParsing | Out-Null
    }
  }
}
Stop-Process -Id $lab.Id
Remove-Item -Recurse -Force "$Out\profile" -ErrorAction SilentlyContinue
