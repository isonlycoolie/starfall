# What does Edge say it finds, and what does it mark when told to?
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$page = Start-Process python "-m http.server 8000 --directory $PSScriptRoot\..\new" -PassThru -WindowStyle Hidden
Start-Process msedge '--no-first-run --no-default-browser-check http://127.0.0.1:8000/page.html'; Start-Sleep 10
$A = [Windows.Automation.AutomationElement]; $T = [Windows.Automation.Text.TextPatternRangeEndpoint]; $U = [Windows.Automation.Text.TextUnit]
$is = { param($p, $v) New-Object Windows.Automation.PropertyCondition $p, $v }
$win = $null; foreach ($i in 1..10) { $win = $A::RootElement.FindAll('Children', (& $is $A::ClassNameProperty 'Chrome_WidgetWin_1')) | ? { $_.Current.Name -like '*starfall test page*' } | select -First 1; if ($win) { break }; Start-Sleep 1 }
$doc = $null; foreach ($i in 1..10) { $doc = $win.FindFirst('Descendants', (& $is $A::AutomationIdProperty 'RootWebArea')); if ($doc) { break }; Start-Sleep 1 }
$text = $doc.GetCurrentPattern([Windows.Automation.TextPattern]::Pattern)
function Header { ($doc.FindAll('Descendants', (& $is $A::ControlTypeProperty ([Windows.Automation.ControlType]::Text))) | % { $_.Current.Name } | ? { $_ -like 'Marked*' }) -join ' / ' }
function Show($what, $r) { "$what : [" + ($r.GetText(120) -replace "`r", '<r>' -replace "`n", '<n>') + "]" }
function Try-Mark($how, $r) { Show "$how range" $r; $r.Select(); Start-Sleep -m 700; Show "$how selection" ($text.GetSelection()[0]); "$how page says: " + (Header) }
$whole = $text.DocumentRange; $all = $whole.GetText(-1); "length $($all.Length), words at $($all.IndexOf('blue elephants dance'))"; Show 'start' $whole
foreach ($words in 'blue elephants dance', 'Begin marking here', 'Part 9 of the long', 'Part 60 of') {
  "==== $words"; $r = $text.DocumentRange.FindText($words, $false, $false); Try-Mark 'found' $r
  Try-Mark 'found again' ($text.DocumentRange.FindText($words, $false, $false))
  $p = $text.DocumentRange.FindText($words, $false, $false); $p.ExpandToEnclosingUnit($U::Paragraph); Show 'its paragraph' $p
  $q = $p.FindText($words, $false, $false); if ($q) { Try-Mark 'in its paragraph' $q } else { 'not in its paragraph' }
  $one = $doc.FindAll('Descendants', (& $is $A::ControlTypeProperty ([Windows.Automation.ControlType]::Text))) | ? { $_.Current.Name.Contains($words) } | select -First 1
  if ($one) { $c = $text.RangeFromChild($one); Show 'its element' $c; $q = $c.FindText($words, $false, $false); if ($q) { Try-Mark 'in its element' $q } else { 'not in its element' } }
}
Stop-Process -Id $page.Id
