# The bubble and the window of starfall before and after the painter of Windows is started anew.
param([string]$Exe, [string]$Out)
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
New-Item -ItemType Directory -Force $Out, "$env:APPDATA\starfall" | Out-Null
Add-Type -ReferencedAssemblies System.Drawing @'
using System.Drawing;
public static class Look {
  public static int[] Count(string was, string now) { int lime = 0, lost = 0; using (var a = new Bitmap(was)) using (var b = new Bitmap(now))
    for (int y = 0; y < a.Height; y++) for (int x = 0; x < a.Width; x++) { var p = a.GetPixel(x, y); if (p.R > 8 || p.B > 8 || p.G < 247) continue; lime++; var q = b.GetPixel(x, y); if (q.R < 30 && q.G < 30 && q.B < 30) lost++; }
    return new[] { lime, lost }; } }
'@
function Shot($name) { $b = [Windows.Forms.Screen]::PrimaryScreen.Bounds; $i = New-Object Drawing.Bitmap $b.Width, $b.Height; $g = [Drawing.Graphics]::FromImage($i); $g.CopyFromScreen(0, 0, 0, 0, $i.Size); $i.Save("$Out\$name.png"); $g.Dispose(); $i.Dispose() }
$green = "Add-Type -AssemblyName System.Windows.Forms,System.Drawing; `$f = New-Object Windows.Forms.Form; `$f.FormBorderStyle = 'None'; `$f.WindowState = 'Maximized'; `$f.BackColor = [Drawing.Color]::Lime; [Windows.Forms.Application]::Run(`$f)"
Start-Process powershell "-NoProfile -WindowStyle Hidden -EncodedCommand $([Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($green)))"
'{"plan":"api","picked":true,"agreed":true,"api":{"address":"http://127.0.0.1:1234/v1","model":"pretend"}}' | Set-Content -Encoding ascii "$env:APPDATA\starfall\settings.json"
$ai = Start-Process node "$PSScriptRoot\..\agents\ai.js" -PassThru -NoNewWindow -RedirectStandardOutput "$Out\told.txt"
Start-Sleep 4; $faults = 0
function Renew($what) {
  Shot "$what-before"; $old = (Get-Process dwm).Id; Stop-Process -Id $old -Force; Start-Sleep 4; Shot "$what-after"
  $n = [Look]::Count("$Out\$what-before.png", "$Out\$what-after.png")
  "$what`: painter $old is now $((Get-Process dwm).Id), $($n[0]) points were see-through or behind, $($n[1]) are black now"
  if ($n[1] -gt 200) { $script:faults++ }
}
Start-Process $Exe; Start-Sleep 6; Renew 'window'
Start-Process $Exe; Start-Sleep 2; [Windows.Forms.SendKeys]::SendWait('what does it cost~'); Start-Sleep 5; Renew 'bubble'
Stop-Process -Id $ai.Id; "$faults faults"; exit [int]($faults -gt 0)
