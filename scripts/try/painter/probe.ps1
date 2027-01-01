# What a see-through window hears, and looks like, when the painter of Windows is started anew.
Add-Type -ReferencedAssemblies System.Drawing, System.Windows.Forms @'
using System; using System.Drawing; using System.Windows.Forms; using System.Collections.Generic; using System.Runtime.InteropServices;
public class Clear : Form {
  [StructLayout(LayoutKind.Sequential)] struct Blur { public int flags; public bool on; public IntPtr region; public bool max; }
  [DllImport("dwmapi.dll")] static extern int DwmEnableBlurBehindWindow(IntPtr h, ref Blur b);
  [DllImport("gdi32.dll")] static extern IntPtr CreateRectRgn(int a, int b, int c, int d);
  [DllImport("gdi32.dll")] static extern bool PatBlt(IntPtr dc, int x, int y, int w, int h, uint op);
  public List<string> Heard = new List<string>();
  public Clear() { FormBorderStyle = FormBorderStyle.None; StartPosition = FormStartPosition.Manual; Bounds = new Rectangle(200, 200, 200, 200); TopMost = true; ShowInTaskbar = false; }
  public int Ask() { var b = new Blur { flags = 3, on = true, region = CreateRectRgn(0, 0, -1, -1) }; return DwmEnableBlurBehindWindow(Handle, ref b); }
  protected override void OnPaintBackground(PaintEventArgs e) { var dc = e.Graphics.GetHdc(); PatBlt(dc, 0, 0, 200, 200, 0x42); e.Graphics.ReleaseHdc(dc); }
  protected override void WndProc(ref Message m) { Heard.Add(DateTime.Now.ToString("HH:mm:ss.fff") + " 0x" + m.Msg.ToString("X4") + " " + m.WParam); base.WndProc(ref m); }
  public static string Seen() { using (var b = new Bitmap(1, 1)) using (var g = Graphics.FromImage(b)) { g.CopyFromScreen(300, 300, 0, 0, new Size(1, 1)); return b.GetPixel(0, 0).ToString(); } }
  public static void Run(int ms) { var t = DateTime.Now.AddMilliseconds(ms); while (DateTime.Now < t) { Application.DoEvents(); System.Threading.Thread.Sleep(10); } }
}
'@
$back = New-Object Windows.Forms.Form -Property @{ FormBorderStyle = 'None'; StartPosition = 'Manual'; BackColor = [Drawing.Color]::Lime; TopMost = $true }
$back.Bounds = New-Object Drawing.Rectangle 100, 100, 400, 400; $back.Show()
$w = New-Object Clear; $w.Show(); [Clear]::Run(500)
"never asked: $([Clear]::Seen())"
"asked ($($w.Ask())): "; $w.Invalidate(); [Clear]::Run(1000); [Clear]::Seen()
$old = (Get-Process dwm).Id; $w.Heard.Clear()
"painter $old is ended at $(Get-Date -Format HH:mm:ss.fff)"; Stop-Process -Id $old -Force
[Clear]::Run(8000)
"painter now $((Get-Process dwm -ErrorAction SilentlyContinue).Id)"
"after it: $([Clear]::Seen())"; $w.Invalidate(); [Clear]::Run(1000); "drawn again: $([Clear]::Seen())"
"heard:"; $w.Heard
"asked anew ($($w.Ask())): "; [Clear]::Run(1000); [Clear]::Seen()
$w.Invalidate(); [Clear]::Run(1000); "and drawn: $([Clear]::Seen())"
