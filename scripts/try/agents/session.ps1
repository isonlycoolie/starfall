# A visit to the agents on Windows, as a person would: pasting, calling one with @, correcting it, coming back later.
param([string]$Out)
$ErrorActionPreference = 'Continue'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes
New-Item -ItemType Directory -Force $Out | Out-Null
$script:n = 0; $script:faults = 0
$exe = "$PWD\target\dist\starfall.exe"; $keep = "$env:APPDATA\starfall"
function Shot($name) {
  $script:n++; $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height; $g = [System.Drawing.Graphics]::FromImage($i)
  $g.CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$Out\$('{0:d2}' -f $script:n)-$name.png"); $g.Dispose(); $i.Dispose()
}
function Is($what, $ok) { if ($ok) { "ok     $what" } else { $script:faults++; "FAULT  $what" } }
function Keys($k, $ms = 700) { [System.Windows.Forms.SendKeys]::SendWait($k); Start-Sleep -Milliseconds $ms }
function Root { $c = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, 'starfall')
  [System.Windows.Automation.AutomationElement]::RootElement.FindFirst('Children', $c) }
function Find($name) { $c = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, $name)
  $r = Root; if ($r) { $r.FindFirst('Descendants', $c) } }
function Names { $r = Root; if ($r) { $r.FindAll('Descendants', [System.Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name } } }
function Press($name) { $e = Find $name; if (-not $e) { Is "there is `"$name`"" $false; return }
  $e.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke(); Start-Sleep -Milliseconds 900 }
function Written { # the place one writes in, not the title of the same words
  $has = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::IsValuePatternAvailableProperty, $true)
  $r = Root; if (-not $r) { return 'no window' }
  $e = $r.FindAll('Descendants', $has) | Where-Object { $_.Current.Name -eq 'What should we do?' } | Select-Object -First 1
  if ($e) { $e.GetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern).Current.Value } else { 'no field' } }
function Open { Start-Process $exe; Start-Sleep 6 }
function Log { Get-Content -Encoding utf8 "$Out\told.txt" -Raw }
function Told($words) { Get-Content -Encoding utf8 "$Out\told.txt" | ConvertFrom-Json | Where-Object { $_.words -and $_.words.Contains($words) } | Select-Object -Last 1 -ExpandProperty told }

Add-Type -Name M -Namespace W -MemberDefinition '[DllImport("user32.dll")] public static extern void mouse_event(int f, int x, int y, int d, int e);'
$has = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::IsValuePatternAvailableProperty, $true)
function Point($x, $y) { [System.Windows.Forms.Cursor]::Position = New-Object System.Drawing.Point ([int]$x), ([int]$y) }
function Click($x, $y) { Point $x $y; Start-Sleep -Milliseconds 200; [W.M]::mouse_event(2, 0, 0, 0, 0); [W.M]::mouse_event(4, 0, 0, 0, 0); Start-Sleep -Milliseconds 400 }
function Down($n) { $b = (Root).Current.BoundingRectangle; Point ($b.X + 60) ($b.Y + $b.Height / 2)
  1..$n | ForEach-Object { [W.M]::mouse_event(0x800, 0, 0, -120, 0); Start-Sleep -Milliseconds 200 }; Start-Sleep -Milliseconds 500 }

New-Item -ItemType Directory -Force $keep | Out-Null
'{"plan":"api","picked":true,"agreed":true,"api":{"address":"http://127.0.0.1:1234/v1","model":"pretend"}}' | Set-Content -Encoding ascii "$keep\settings.json"
$ai = Start-Process node "$PSScriptRoot\ai.js" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told.txt"
Start-Sleep 2; Open; Shot 'opened'

Set-Clipboard 'pasted words'; Keys '^v'; Is "Ctrl+V in the window: '$(Written)'" ((Written) -eq 'pasted words'); Shot 'pasted'
Keys '^a{DEL}'; Keys '+{INSERT}'; Is "Shift+Insert: '$(Written)'" ((Written) -eq 'pasted words'); Keys '^a{DEL}'
Press 'Settings'; Press 'Back'; Keys '^v'; Is "Ctrl+V after the settings: '$(Written)'" ((Written) -eq 'pasted words'); Keys '^a{DEL}'

Keys '@'; Shot 'at'; $names = Names; Is 'all three are offered' (($names -contains 'Researcher') -and ($names -contains 'Writer') -and ($names -contains 'Designer'))
Keys 're'; Shot 'at-re'; Keys '~'; Shot 'chosen'; Is 'Researcher is chosen' ((Names) -contains 'Without Researcher')
Keys 'what does it cost~' 6000; Is 'the AI hears who it is' ((Log) -match 'YOU WORK AS Researcher'); Open; Shot 'answer'
Keys 'no, in Tanzanian shillings~' 8000; Is 'a phone number is not kept' ((Log) -match 'this is private and is not kept'); Open; Shot 'corrected'
Is 'it is told who it is only once' (([regex]::Matches((Log), 'YOU WORK AS')).Count -eq 1)
Is 'nobody can read them in the file' (-not ((Get-Content "$keep\agents.json" -Raw) -match 'shillings'))

Stop-Process -Name starfall -Force; Start-Sleep 2; Open
Keys '@Researcher~'; Shot 'later'; Is 'it goes on from today' ((Names) -contains 'Goes on from today')
Keys 'go on~' 6000; $last = Told 'go on'
Is 'it still knows them' ($last -match '1\. Prices in Tanzanian shillings'); Is 'it knows where it stopped' ($last -match 'LAST TIME')
Is 'the number is not in it' (-not ($last -match '0712')); Open; Shot 'went-on'
Press 'Without Researcher'; Keys 'and now you~' 6000; Is 'without it, it works as usual' ((Log) -match 'You are not Researcher any more'); Open

Stop-Process -Name starfall -Force; Start-Sleep 2; Open; Keys '@Researcher~'; $b = (Root).Current.BoundingRectangle; Click ($b.X + 269) ($b.Bottom - 160); Shot 'menu'; Click ($b.X + 269) ($b.Bottom - 204); Shot 'anew'; Is 'it starts new' ((Names) -contains 'Starts new')
Click ($b.X + 120) ($b.Bottom - 121); Keys 'begin anew~' 6000; $last = Told 'begin anew'
Is 'new, it still knows them' ($last -match '1\. Prices in Tanzanian shillings'); Is 'new, it has no last time' ($last -and $last -notmatch 'LAST TIME')
Open; Keys 'slowly~' 5000; Shot 'bar-works'; Set-Clipboard 'from the bar'
$c = New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::NameProperty, 'starfall bubble')
$bar = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst('Children', $c); if ($bar) { $b = $bar.Current.BoundingRectangle; Click ($b.X + $b.Width / 2) ($b.Bottom - 53) }
Keys '^v' 1000; Shot 'bar-pasted'; Keys '~' 14000; Is 'pasted into the bar while it works' ([bool](Told 'from the bar')); Open
Press 'Settings'; Shot 'settings'; Down 4; Press 'Agents'; Shot 'agents'
Press 'Researcher'; Shot 'researcher'; Press 'What it learned'; Shot 'researcher-learned'; Is 'it says where it stopped' ((Names) -contains 'Where it stopped')
Press 'Back'; Press 'New agent'; Shot 'new'; Press 'Create agent'; Shot 'no-name'
Set-Clipboard 'Bank'; $r = ((Root).FindAll('Descendants', $has) | Where-Object { $_.Current.Name -eq 'Name' } | Select-Object -First 1).Current.BoundingRectangle
Click ($r.X + 60) ($r.Y + $r.Height / 2); Keys '^a'; Keys '^v'; Press 'Create agent'; Shot 'no-work'; Keys 'Counts the money.'; Press 'Create agent'; Shot 'made'; Is 'the new one is in the list' ((Names) -contains 'Bank'); Shot 'list'
Press 'Back'; Press 'Back'; Keys '@bank hello~' 6000; Is 'it is called by its new name' ((Log) -match 'YOU WORK AS Bank')
Open; Press 'Settings'; Down 4; Press 'Agents'; Press 'Bank'; Down 12; Press 'Delete this agent'; Shot 'delete'; Press 'Delete'; Start-Sleep 1; Shot 'deleted'; Is 'the deleted one is gone' (-not ((Names) -contains 'Bank')); Shot 'list-after'
Press 'Back'; Down 30; Press 'Stays out of'; Shot 'apart-none'; Press 'Stay out of Banking'; Shot 'apart'; Press 'Add'; Start-Sleep 2; Shot 'apart-add'; Keys '{ESC}'; Press 'Back'; Press 'Back'
Press 'History'; Shot 'history'; Is 'the first one is in the list' ((Names) -contains 'what does it cost'); Press 'Hide history'
Keys 'slowly~' 5000; $bar = [System.Windows.Automation.AutomationElement]::RootElement.FindFirst('Children', $c)
# A key from a script is not the person's, so it is stopped with its button.
$s = $bar.FindAll('Descendants', [System.Windows.Automation.Condition]::TrueCondition) | Where-Object { $_.Current.Name -eq 'Stop' } | Select-Object -First 1; $s.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke(); Start-Sleep 2; Shot 'stopped'
$all = $bar.FindAll('Descendants', [System.Windows.Automation.Condition]::TrueCondition); Is "stopped, it offers to go on: $(($all | ForEach-Object { $_.Current.Name }) -join ', ')" ([bool]($all | Where-Object { $_.Current.Name -eq 'Go on' }))
$go = $all | Where-Object { $_.Current.Name -eq 'Go on' } | Select-Object -First 1; if ($go) { $go.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() }
Start-Sleep 3; Shot 'on-again'; Start-Sleep 14; Shot 'on-again-done'
$p = Get-Process starfall | Select-Object -First 1; $a = $p.CPU; Start-Sleep 6; $p.Refresh(); "starfall at rest: $([math]::Round(($p.CPU - $a) / 6 * 100, 1))% of one core, $([int]($p.WorkingSet64 / 1MB)) MB"
Is 'starfall is still there' ([bool](Get-Process starfall -ErrorAction SilentlyContinue))
Get-Content -Encoding utf8 "$keep\log\*.txt" | Out-File -Encoding utf8 "$Out\log.txt"
Stop-Process -Name starfall -Force; Stop-Process -Id $ai.Id
"$script:faults faults"
exit [int]($script:faults -gt 0)
