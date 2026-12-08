# D1 legs rig: composited CopyFromScreen captures in the console session.
# Runs in the session that owns the display (post-tscon). PrintWindow is never
# used as evidence. Gallery HWND comes from the owned process handle (no
# cross-process title enumeration: that AV-crashed the K4 predecessor).
param(
    [ValidateSet('dark', 'light')][string]$Theme = 'dark',
    [string]$OutDir = '',
    [ValidateSet('en', 'vi')][string]$Lang = 'en',
    [string]$Backdrop = 'auto',
    [string]$Page = '0'
)
$ErrorActionPreference = 'Stop'
if (-not $OutDir) { $OutDir = Join-Path $PSScriptRoot 'd1-shots' }
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$log = Join-Path $OutDir "d1-legs-$Theme.log"
function L($m) {
    $line = "$(Get-Date -Format 'HH:mm:ss.fff') $m"
    Add-Content $log $line
    Write-Output $line
}
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
Add-Type @"
using System;
using System.Runtime.InteropServices;
public class D1W {
    public delegate bool EnumCb(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumCb cb, IntPtr l);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, ref RECT r);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] public static extern int GetWindowRgn(IntPtr h, IntPtr rgn);
    [DllImport("gdi32.dll")] public static extern int GetRgnBox(IntPtr rgn, ref RECT r);
    [DllImport("gdi32.dll")] public static extern IntPtr CreateRectRgn(int a, int b, int c, int d);
    [DllImport("gdi32.dll")] public static extern bool DeleteObject(IntPtr o);
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, ref int v, int sz);
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
$SWP = @{ NOSIZE = 1; NOMOVE = 2; NOZORDER = 4; NOACTIVATE = 16 }
$exe = 'C:\projects\cino-ui-defects-wt\target\debug\cino-ui-gallery.exe'
if ($Backdrop -eq 'auto') {
    $backdropColor = if ($Theme -eq 'dark') { 'Magenta' } else { 'Blue' }
} else {
    $backdropColor = $Backdrop
}
L "theme=$Theme backdrop=$backdropColor out=$OutDir"
L ("virtualscreen={0}x{1} primary={2}x{3}" -f [System.Windows.Forms.SystemInformation]::VirtualScreen.Width, [System.Windows.Forms.SystemInformation]::VirtualScreen.Height, [System.Windows.Forms.SystemInformation]::PrimaryMonitorSize.Width, [System.Windows.Forms.SystemInformation]::PrimaryMonitorSize.Height)

function Get-RegionState($hwnd) {
    $probe = [D1W]::CreateRectRgn(0, 0, 1, 1)
    $kind = [D1W]::GetWindowRgn($hwnd, $probe)
    $box = 'n/a'
    if ($kind -ne 0) {
        $r = New-Object D1W+RECT
        if ([D1W]::GetRgnBox($probe, [ref]$r)) { $box = "$($r.Left),$($r.Top),$($r.Right),$($r.Bottom)" }
    }
    [D1W]::DeleteObject($probe) | Out-Null
    return "kind=$kind box=$box"
}

function Get-CornerPref($hwnd) {
    $v = 0
    $hr = [D1W]::DwmGetWindowAttribute($hwnd, 33, [ref]$v, 4)
    return @{ pref = $v; hr = $hr }
}

# The gallery process owns a 16x16 visible helper window besides the real
# 880x620 Slint window, and MainWindowHandle can latch onto the helper
# (pref 0 forever, caught by the corner-pref gate). Select the largest
# visible window of the PID instead; the helper never passes the size gate.
function Select-GalleryHwnd($pidWanted) {
    for ($i = 0; $i -lt 60; $i++) {
        $best = [IntPtr]::Zero
        $bestArea = 0
        $found = New-Object System.Collections.Generic.List[object]
        $cb = [D1W+EnumCb]{
            param($h, $l)
            $pidOut = 0
            [void][D1W]::GetWindowThreadProcessId($h, [ref]$pidOut)
            if ($pidOut -eq $pidWanted -and [D1W]::IsWindowVisible($h)) {
                $r = New-Object D1W+RECT
                if ([D1W]::GetWindowRect($h, [ref]$r)) {
                    $w = $r.Right - $r.Left; $hh = $r.Bottom - $r.Top
                    if ($w -ge 200 -and $hh -ge 200) { $found.Add(@($h, ($w * $hh))) }
                }
            }
            return $true
        }
        [void][D1W]::EnumWindows($cb, [IntPtr]::Zero)
        foreach ($e in $found) { if ($e[1] -gt $bestArea) { $bestArea = $e[1]; $best = $e[0] } }
        if ($best -ne [IntPtr]::Zero) { return $best }
        Start-Sleep -Milliseconds 500
    }
    return [IntPtr]::Zero
}

function Ensure-Foreground($hwnd, $tag) {
    for ($i = 0; $i -lt 10; $i++) {
        [D1W]::SetForegroundWindow($hwnd) | Out-Null
        Start-Sleep -Milliseconds 300
        if ([D1W]::GetForegroundWindow() -eq $hwnd) { return $true }
    }
    L "WARN $tag not foreground after retries"
    return $false
}

function Shoot($tag, $hwnd) {
    $r = New-Object D1W+RECT
    [D1W]::GetWindowRect($hwnd, [ref]$r) | Out-Null
    $margin = 8
    $left = $r.Left - $margin; $top = $r.Top - $margin
    $w = ($r.Right - $r.Left) + 2 * $margin
    $h = ($r.Bottom - $r.Top) + 2 * $margin
    $bmp = New-Object System.Drawing.Bitmap($w, $h)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($left, $top, 0, 0, (New-Object System.Drawing.Size($w, $h)))
    $g.Dispose()
    $path = Join-Path $OutDir "d1-$Theme-$tag.png"
    $bmp.Save($path, [System.Drawing.Imaging.ImageFormat]::Png)
    $meta = @{ margin = $margin; scale = 1.0; physical_width = ($r.Right - $r.Left); physical_height = ($r.Bottom - $r.Top); image_width = $w; image_height = $h; capture = 'os' } | ConvertTo-Json -Compress
    Set-Content -Path ($path + '.json') -Value $meta -Encoding utf8
    $bmp.Dispose()
    $cp = Get-CornerPref $hwnd
    $rs = Get-RegionState $hwnd
    L "shot $tag rect=$($r.Left),$($r.Top) w=$($r.Right-$r.Left) h=$($r.Bottom-$r.Top) cornerPref=$($cp.pref) hr=$($cp.hr) region=$rs -> $path"
    return $path
}

# --- backdrop: fullscreen bottom-most solid window (owned process) ---
$bdScript = Join-Path $OutDir 'backdrop-helper.ps1'
Set-Content $bdScript @"
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public class BdWin {
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint f);
}
'@
`$f = New-Object System.Windows.Forms.Form
`$f.FormBorderStyle = 'None'
`$f.BackColor = [System.Drawing.Color]::$backdropColor
`$f.WindowState = 'Maximized'
`$f.TopMost = `$false
`$f.ShowInTaskbar = `$false
`$f.Text = 'd1-backdrop-owned'
[void]`$f.Show()
[void][BdWin]::SetWindowPos(`$f.Handle, [IntPtr](-1), 0, 0, 1920, 1080, 64)
`$f.Handle.ToInt64() | Set-Content '$($OutDir -replace "'", "''")\backdrop-hwnd.txt'
while (`$f.Visible) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 100 }
"@ -Encoding utf8
$bd = Start-Process pwsh -ArgumentList @('-NoProfile', '-File', $bdScript) -PassThru
$bdHwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 30; $i++) {
    Start-Sleep -Milliseconds 500
    $hf = Join-Path $OutDir 'backdrop-hwnd.txt'
    if (Test-Path $hf) {
        $hv = (Get-Content $hf -Raw).Trim()
        if ($hv -match '^\d+$') { $bdHwnd = [IntPtr]([int64]$hv); break }
    }
    $bd.Refresh()
    if ($bd.HasExited) { break }
}
L "backdrop pid=$($bd.Id) hwnd=$bdHwnd color=$backdropColor"
if ($bdHwnd -eq [IntPtr]::Zero) { L 'FAIL no backdrop hwnd'; throw 'no backdrop hwnd' }

# --- gallery (owned process) ---
try {
$env:GALLERY_LIGHT = if ($Theme -eq 'light') { '1' } else { $null }
if ($Lang -eq 'en') { $env:GALLERY_EN = '1' } else { Remove-Item Env:\GALLERY_EN -ErrorAction SilentlyContinue }
$env:GALLERY_PAGE = $Page
$p = Start-Process -FilePath $exe -WorkingDirectory (Split-Path $exe -Parent) -PassThru
L "gallery pid=$($p.Id) page=$Page lang=$Lang"
$hwnd = Select-GalleryHwnd $p.Id
if ($hwnd -eq [IntPtr]::Zero) { L 'FAIL no window'; throw 'no window' }
$pidOut = 0
[void][D1W]::GetWindowThreadProcessId($hwnd, [ref]$pidOut)
L "gallery hwnd=$hwnd pid-validated=$pidOut"
if ($pidOut -ne $p.Id) { L 'FAIL hwnd pid mismatch'; throw 'hwnd pid mismatch' }
# centre the window so all four corner margins sit over the backdrop, then
# pin it TOPMOST so no foreign console can occlude it (backdrop is TOPMOST
# first, so margins stay pure backdrop; nothing foreign is moved or killed)
[void][D1W]::SetWindowPos($hwnd, [IntPtr](-1), 520, 230, 0, 0, ($SWP.NOSIZE -bor $SWP.NOACTIVATE))
Start-Sleep -Milliseconds 500
[void][D1W]::SetWindowPos($hwnd, [IntPtr](-1), 0, 0, 0, 0, 0x0043)
Start-Sleep -Milliseconds 500
# corner-preference readback must be 2 before any capture counts
$prefOk = $false
for ($i = 0; $i -lt 30; $i++) {
    $cp = Get-CornerPref $hwnd
    if ($cp.pref -eq 2) { $prefOk = $true; break }
    Start-Sleep -Milliseconds 500
}
L "corner-preference readback pref=$($cp.pref) hr=$($cp.hr) ok=$prefOk"
if (-not $prefOk) { L 'FAIL corner pref never 2'; throw 'corner pref' }

Ensure-Foreground $hwnd 'initial' | Out-Null
Start-Sleep -Seconds 2
Shoot 'initial' $hwnd | Out-Null

# leg: move (drag equivalent displacement) - region must follow
$r0 = New-Object D1W+RECT; [D1W]::GetWindowRect($hwnd, [ref]$r0) | Out-Null
[void][D1W]::SetWindowPos($hwnd, [IntPtr](-1), $r0.Left + 60, $r0.Top + 40, 0, 0, ($SWP.NOSIZE -bor $SWP.NOACTIVATE))
Start-Sleep -Seconds 1
L "after move region=$(Get-RegionState $hwnd)"
Ensure-Foreground $hwnd 'moved' | Out-Null
Start-Sleep -Seconds 1
Shoot 'moved' $hwnd | Out-Null

# leg: resize - region must follow
[void][D1W]::SetWindowPos($hwnd, [IntPtr](-1), 0, 0, 940, 660, ($SWP.NOMOVE -bor $SWP.NOACTIVATE))
Start-Sleep -Seconds 1
L "after resize region=$(Get-RegionState $hwnd)"
Ensure-Foreground $hwnd 'resized' | Out-Null
Start-Sleep -Seconds 1
Shoot 'resized' $hwnd | Out-Null
# restore field size
[void][D1W]::SetWindowPos($hwnd, [IntPtr](-1), 0, 0, 880, 620, ($SWP.NOMOVE -bor $SWP.NOACTIVATE))
Start-Sleep -Seconds 1

# leg: maximize removes region
[void][D1W]::ShowWindow($hwnd, 3)
Start-Sleep -Seconds 1
L "maximized region=$(Get-RegionState $hwnd)"
Ensure-Foreground $hwnd 'maximized' | Out-Null
Start-Sleep -Seconds 1
Shoot 'maximized' $hwnd | Out-Null
[void][D1W]::ShowWindow($hwnd, 9)
Start-Sleep -Seconds 1
L "restored region=$(Get-RegionState $hwnd)"

# leg: minimize / restore
[void][D1W]::ShowWindow($hwnd, 6)
Start-Sleep -Seconds 1
[void][D1W]::ShowWindow($hwnd, 9)
Start-Sleep -Seconds 6
L "min-restore region=$(Get-RegionState $hwnd)"
Ensure-Foreground $hwnd 'minrestored' | Out-Null
Start-Sleep -Seconds 1
Shoot 'minrestored' $hwnd | Out-Null

}
finally {
L 'cleanup: stopping owned gallery + backdrop'
if ($p) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue }
if ($bd) { Stop-Process -Id $bd.Id -Force -ErrorAction SilentlyContinue }
L 'd1-legs done'
}
