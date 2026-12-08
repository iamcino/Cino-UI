Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class BdWin {
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint f);
}
'@
$f = New-Object System.Windows.Forms.Form
$f.FormBorderStyle = 'None'
$f.BackColor = [System.Drawing.Color]::Black
$f.WindowState = 'Maximized'
$f.TopMost = $false
$f.ShowInTaskbar = $false
$f.Text = 'd1-backdrop-owned'
[void]$f.Show()
[void][BdWin]::SetWindowPos($f.Handle, [IntPtr](-1), 0, 0, 1920, 1080, 64)
$f.Handle.ToInt64() | Set-Content 'C:\projects\cino-ui-defects-wt\docs\pkg\gallery-defects\d1-shots-light-en\backdrop-hwnd.txt'
while ($f.Visible) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 100 }
