# A lesson beside a page on Windows: is the board in front at once, does it stay there, and does the pen wait for it?
param([string]$Out)
$ErrorActionPreference = 'Continue'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes
Add-Type -ReferencedAssemblies System.Drawing @'
using System; using System.Text; using System.Drawing; using System.Runtime.InteropServices;
public static class W {
  [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
  [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr w, int which);
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindowW(string c, string t);
  [DllImport("user32.dll")] static extern int GetWindowLongW(IntPtr w, int i);
  [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr w, int[] r);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr w);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr w);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w, int how);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  public static IntPtr Board() { return FindWindowW(null, "starfall board"); }
  public static bool Topmost(IntPtr w) { return (GetWindowLongW(w, -20) & 8) != 0; }
  public static int[] Rect(IntPtr w) { var r = new int[4]; GetWindowRect(w, r); return r; }
  // Is it what one sees in its own middle, and a little inside each corner?
  public static bool Seen(IntPtr w) { var r = Rect(w); int dx = (r[2] - r[0]) / 5, dy = (r[3] - r[1]) / 5;
    foreach (var p in new[] { new Point((r[0] + r[2]) / 2, (r[1] + r[3]) / 2), new Point(r[0] + dx, r[1] + dy), new Point(r[2] - dx, r[3] - dy) })
      if (GetAncestor(WindowFromPoint(p), 2) != w) return false;
    return true; }
  public static int Drawn(Bitmap b, int[] r) { int n = 0;
    for (int y = r[1] + (r[3] - r[1]) / 10; y < r[3] - (r[3] - r[1]) / 5; y += 2) for (int x = r[0] + 20; x < r[2] - 20; x += 2)
      if (x >= 0 && y >= 0 && x < b.Width && y < b.Height) { var c = b.GetPixel(x, y); if (Math.Min(c.R, Math.Min(c.G, c.B)) < 140) n++; }
    return n; }
}
'@
[void][W]::SetProcessDPIAware()
New-Item -ItemType Directory -Force $Out | Out-Null
$script:n = 0; $script:faults = 0; $keep = "$env:APPDATA\starfall"
function Shot($name) {
  $script:n++; $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $i = New-Object System.Drawing.Bitmap $b.Width, $b.Height; $g = [System.Drawing.Graphics]::FromImage($i)
  $g.CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$Out\$('{0:d2}' -f $script:n)-$name.png")
  $script:drawn = [W]::Drawn($i, [W]::Rect([W]::Board())); $g.Dispose(); $i.Dispose()
}
function Is($what, $ok) { if ($ok) { "ok     $what" } else { $script:faults++; "FAULT  $what" } }
function Until($seconds, $test) { $w = [Diagnostics.Stopwatch]::StartNew(); while ($w.Elapsed.TotalSeconds -lt $seconds) { if (& $test) { return $true }; Start-Sleep -Milliseconds 100 }; $false }
$all = [System.Windows.Automation.Condition]::TrueCondition
function Press($window, $name) {
  $e = [System.Windows.Automation.AutomationElement]::FromHandle($window).FindAll('Descendants', $all) | Where-Object { $_.Current.Name -eq $name } | Select-Object -First 1
  if (-not $e) { Is "there is `"$name`"" $false; return }
  $p = $null; foreach ($how in [System.Windows.Automation.InvokePattern], [System.Windows.Automation.SelectionItemPattern], [System.Windows.Automation.TogglePattern]) {
    if ($e.TryGetCurrentPattern($how::Pattern, [ref]$p)) { if ($p.Invoke) { $p.Invoke() } elseif ($p.Select) { $p.Select() } else { $p.Toggle() }; return } }
  Is "`"$name`" can be pressed" $false
}
function Told { Get-Content -Encoding utf8 "$Out\told.txt" -Raw }

New-Item -ItemType Directory -Force $keep | Out-Null
'{"plan":"api","picked":true,"agreed":true,"api":{"address":"http://127.0.0.1:1235/v1","model":"pretend"}}' | Set-Content -Encoding ascii "$keep\settings.json"
$ai = Start-Process node "$PSScriptRoot\ai.js 1235" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told.txt"; Start-Sleep 2
$edge = @('C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe', 'C:\Program Files\Microsoft\Edge\Application\msedge.exe') | Where-Object { Test-Path $_ } | Select-Object -First 1
Start-Process $edge "--user-data-dir=$Out\profile --no-first-run --no-default-browser-check --disable-sync --new-window http://127.0.0.1:1235/notes"; Start-Sleep 10
Start-Process "$PWD\target\dist\starfall.exe"; Start-Sleep 7
[System.Windows.Forms.SendKeys]::SendWait('Teach me this page{ENTER}')
Is 'the board opens' (Until 20 { [W]::IsWindowVisible([W]::Board()) }); $b = [W]::Board()
Is 'it is in front within a second' (Until 1 { [W]::Seen($b) }); Is 'and is kept there' (Until 2 { [W]::Topmost($b) }); Shot 'opens'
Start-Sleep 9; Shot 'draws'; Is "it draws: $script:drawn points" ($script:drawn -gt 60)
Start-Process $edge "--user-data-dir=$Out\profile --new-window --start-maximized about:blank"; Start-Sleep 5; Shot 'another-window'; Is 'another window does not cover it' ([W]::Seen($b))
$place = [W]::Rect($b) -join ','; Press $b 'Minimise'; Is 'it is minimised' (Until 3 { [W]::IsIconic($b) }); $before = $script:drawn; Start-Sleep 12; Shot 'minimised'

[void][W]::ShowWindow($b, 9); foreach ($i in 1..4) { Start-Sleep -Milliseconds 300; "       it stands at $([W]::Rect($b) -join ',')" }; Shot 'back'; $back = $script:drawn
Is "the pen waited: $before points before, $back right after" ($back -lt $before * 1.5 + 200); Is "it has its size again: $place" (([W]::Rect($b) -join ',') -eq $place); Is 'it is in front again' ((Until 1 { [W]::Seen($b) }) -and [W]::Topmost($b))
Start-Sleep 10; Shot 'goes-on'; Is "and goes on: $script:drawn points" ($script:drawn -gt $back)
Start-Sleep 30; Shot 'question'; Press $b 'Oxygen'; Is 'the answer reaches the teacher' (Until 20 { (Told) -match 'RIGHT' }); Start-Sleep 20; Shot 'answered'
Is 'after the lesson it stays like any window' (Until 30 { -not [W]::Topmost($b) }); Shot 'end'
Press $b 'Close the board'; Is 'it closes' (Until 3 { -not [W]::IsWindowVisible($b) })
Get-Content -Encoding utf8 "$keep\log\*.txt" | Out-File -Encoding utf8 "$Out\log.txt"
Stop-Process -Name starfall -Force; Stop-Process -Id $ai.Id; Remove-Item -Recurse -Force "$Out\profile" -ErrorAction SilentlyContinue
"$script:faults faults"
exit [int]($script:faults -gt 0)
