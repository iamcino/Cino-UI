# kit-lib.ps1 - shared helpers for the cino-ui kit corners proof.
# Composited capture only (CopyFromScreen on the console session). PrintWindow
# is never used as evidence: it bypasses DWM composition.
$ErrorActionPreference = 'Continue'
Add-Type -AssemblyName System.Drawing
Add-Type -AssemblyName System.Windows.Forms
if (-not ('CW.N' -as [type])) {
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
namespace CW {
public static class N {
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left,Top,Right,Bottom; }
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h,int a,ref int v,int sz);
  [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h,int a,ref RECT v,int sz);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, ref RECT r);
  [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr h, ref RECT r);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h,int cmd);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f,int dx,int dy,uint d,UIntPtr e);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X; public int Y; }
  [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(POINT p);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h,IntPtr a,int x,int y,int cx,int cy,uint f);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h,uint m,IntPtr w,IntPtr l);
  [DllImport("user32.dll")] public static extern IntPtr GetWindowLongPtr(IntPtr h,int i);
  [DllImport("user32.dll")] public static extern int GetClassName(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern int GetWindowRgnBox(IntPtr h, ref RECT r);
  [DllImport("user32.dll")] public static extern int GetWindowRgn(IntPtr h, IntPtr rgn);
  [DllImport("gdi32.dll")] public static extern IntPtr CreateRectRgn(int a,int b,int c,int d);
  [DllImport("gdi32.dll")] public static extern bool PtInRegion(IntPtr r,int x,int y);
  [DllImport("gdi32.dll")] public static extern bool DeleteObject(IntPtr o);
  [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr h);
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc p, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  public static string Cls(IntPtr h){ var s=new StringBuilder(256); GetClassName(h,s,256); return s.ToString(); }
}
}
"@
}

function L($m) { $line = (Get-Date -Format 'HH:mm:ss') + ' ' + $m; Add-Content $script:LogPath $line; Write-Output $line }
function Rgb($c) { "($($c.R),$($c.G),$($c.B))" }
function Dist($a, $b) { [Math]::Sqrt([Math]::Pow($a.R - $b.R, 2) + [Math]::Pow($a.G - $b.G, 2) + [Math]::Pow($a.B - $b.B, 2)) }
function Get-Rect($h) { $r = New-Object CW.N+RECT; [CW.N]::GetWindowRect($h, [ref]$r) | Out-Null; $r }

$script:Exe = 'C:\projects\cino-ui-corners-wt\target\release\cino-ui-gallery.exe'

# Main visible top-level HWND of a pid, by enumeration (MainWindowHandle misses hidden windows).
function Find-Main($procId) {
    $script:found = [IntPtr]::Zero
    $cb = [CW.N+EnumProc] {
        param($h, $l)
        $wp = 0; [CW.N]::GetWindowThreadProcessId($h, [ref]$wp) | Out-Null
        if ($wp -eq $procId) {
            $r = Get-Rect $h
            if (($r.Right - $r.Left) -ge 300 -and ($r.Bottom - $r.Top) -ge 200 -and [CW.N]::Cls($h) -notmatch 'tray|Tray|muda') { $script:found = $h; return $false }
        }
        return $true
    }
    [CW.N]::EnumWindows($cb, [IntPtr]::Zero) | Out-Null
    $script:found
}

function Wait-Window($procId, $sec) {
    for ($i = 0; $i -lt $sec * 4; $i++) {
        $h = Find-Main $procId
        if ($h -ne [IntPtr]::Zero -and [CW.N]::IsWindowVisible($h)) { return $h }
        Start-Sleep -Milliseconds 250
    }
    [IntPtr]::Zero
}

function Dwm-Int($h, $attr) { $v = 0; $hr = [CW.N]::DwmGetWindowAttribute($h, $attr, [ref]$v, 4); "$v(hr=$hr)" }

# Backdrop HWND published by kit-backdrop.ps1 in kit-backdrop.hwnd. No title
# enumeration here: cross-process GetWindowTextW inside EnumWindows AV-crashed
# the harness host (0xC0000005, fail-fast, no catch/finally) on 2026-12-08,
# killing the dark run right after the firstshow audit with zero captures.
# Validated by visibility, nonzero rect, and (when known) owning PID.
function Get-BackdropHwnd($dir) {
    $p = Join-Path $dir 'kit-backdrop.hwnd'
    if (-not (Test-Path $p)) { return [IntPtr]::Zero }
    try { $v = [int64]([IO.File]::ReadAllText($p).Trim()) } catch { return [IntPtr]::Zero }
    if ($v -eq 0) { return [IntPtr]::Zero }
    $h = [IntPtr]::new($v)
    if (-not [CW.N]::IsWindowVisible($h)) { return [IntPtr]::Zero }
    $r = Get-Rect $h
    if (($r.Right - $r.Left) -le 0 -or ($r.Bottom - $r.Top) -le 0) { return [IntPtr]::Zero }
    if ($script:BackdropPid) {
        $wp = 0; [CW.N]::GetWindowThreadProcessId($h, [ref]$wp) | Out-Null
        if ($wp -ne $script:BackdropPid) { return [IntPtr]::Zero }
    }
    $h
}

# Visible top-level windows (read-only sensing: no title reads, no input, no
# foreign process touched) with area >= 5000px2, minus one PID (the backdrop).
# Used to park our gallery where nothing overlaps it.
function Get-Occluders($excludePid) {
    $cb = [CW.N+EnumProc] {
        param($h, $l)
        if (-not [CW.N]::IsWindowVisible($h)) { return $true }
        $cls = [CW.N]::Cls($h)
        if ($cls -eq 'Progman' -or $cls -eq 'WorkerW') { return $true }
        $wp = 0; [CW.N]::GetWindowThreadProcessId($h, [ref]$wp) | Out-Null
        if ($wp -eq $script:occlExclude) { return $true }
        $r = Get-Rect $h
        $w = $r.Right - $r.Left; $hh = $r.Bottom - $r.Top
        if ($w -le 0 -or $hh -le 0 -or ($w * $hh) -lt 5000) { return $true }
        if ((Dwm-Int $h 14) -notlike '0(*') { return $true }
        $script:occlList.Add(@{ L = $r.Left; T = $r.Top; R = $r.Right; B = $r.Bottom }) | Out-Null
        return $true
    }
    $script:occlExclude = $excludePid
    $script:occlList = New-Object System.Collections.ArrayList
    [CW.N]::EnumWindows($cb, [IntPtr]::Zero) | Out-Null
    , $script:occlList.ToArray()
}

# First grid spot whose (w,h) plus an 8px margin (corner outside-refs) hits no
# occluder, capped to the 1920x1040 backdrop. $null when the desktop is full.
function Find-ClearSpot($w, $h, $excludePid) {
    $occl = Get-Occluders $excludePid
    # NOTE: L emits to the success stream, so inside a value-returning
    # function its output must be discarded, or it contaminates the return.
    $null = L "STAGE occluders=$($occl.Count)"
    for ($y = 40; $y + $h + 8 -le 1040; $y += 80) {
        for ($x = 40; $x + $w + 8 -le 1920; $x += 80) {
            $hit = $false
            foreach ($o in $occl) {
                if ($x - 8 -lt $o.R -and $x + $w + 8 -gt $o.L -and $y - 8 -lt $o.B -and $y + $h + 8 -gt $o.T) { $hit = $true; break }
            }
            if (-not $hit) { return @{ X = $x; Y = $y } }
        }
    }
    $null
}

# Real-input click (activates even under foreground lock, like a user click).
function Activate-Click($x, $y) {
    [CW.N]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 200
    [CW.N]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80
    [CW.N]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 600
}

# Who owns the topmost window at a screen point (read-only: no title reads,
# no input). Names the window that would receive a press there.
function Get-PointOwner($x, $y) {
    $pt = New-Object CW.N+POINT; $pt.X = $x; $pt.Y = $y
    $hw = [CW.N]::WindowFromPoint($pt)
    $wp = 0; [CW.N]::GetWindowThreadProcessId($hw, [ref]$wp) | Out-Null
    $pn = (Get-Process -Id $wp -ErrorAction SilentlyContinue).ProcessName
    "hwnd=$hw pid=$wp proc=$pn cls=$([CW.N]::Cls($hw))"
}

# Gallery to the true foreground, verified via GetForegroundWindow. Falls back
# to a real title-bar click (foreground lock denies SetForegroundWindow to a
# background launcher while another window holds focus). Returns $true only
# when verified; captures must refuse to sample otherwise.
function Ensure-Foreground($h) {
    [CW.N]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 500
    if ([CW.N]::GetForegroundWindow() -eq $h) { return $true }
    $r = Get-Rect $h
    Activate-Click ($r.Left + [int](($r.Right - $r.Left) / 2)) ($r.Top + 12)
    Start-Sleep -Milliseconds 500
    if ([CW.N]::GetForegroundWindow() -eq $h) { return $true }
    Activate-Click ($r.Left + 200) ($r.Top + 12)
    Start-Sleep -Milliseconds 500
    [CW.N]::GetForegroundWindow() -eq $h
}

function Audit($tag, $h) {
    $r = Get-Rect $h; $c = New-Object CW.N+RECT; [CW.N]::GetClientRect($h, [ref]$c) | Out-Null
    $rb = New-Object CW.N+RECT; $rk = [CW.N]::GetWindowRgnBox($h, [ref]$rb)
    L ("AUDIT $tag rect=$($r.Left),$($r.Top),$($r.Right),$($r.Bottom) client=$($c.Right)x$($c.Bottom) rgnKind=$rk rgnBox=$($rb.Left),$($rb.Top),$($rb.Right),$($rb.Bottom) dpi=$([CW.N]::GetDpiForWindow($h))")
    L ("AUDIT $tag dwm ncrendering(2)=$(Dwm-Int $h 1) cornerPref(33)=$(Dwm-Int $h 33) backdrop(38)=$(Dwm-Int $h 38) borderColor(34)=$(Dwm-Int $h 34) cloaked(14)=$(Dwm-Int $h 14)")
}

# Full-screen composited capture plus four-corner sampling. Returns count of corners nearer=wallpaper.
# Sandwiches the kit-backdrop directly behind the gallery first, so the 6px
# outside references land on the solid backdrop even with other windows open.
function Capture-Corners($tag, $h, $outDir) {
    L "CAPTURE-BEGIN $tag"
    if (-not (Ensure-Foreground $h)) { L "FOREGROUND denied for $tag (refusing to sample a buried window)"; return -1 }
    $bd = Get-BackdropHwnd $PSScriptRoot
    if ($bd -ne [IntPtr]::Zero) {
        [CW.N]::SetWindowPos($bd, $h, 0, 0, 0, 0, 0x0001 -bor 0x0002 -bor 0x0010) | Out-Null
        L "SANDWICH backdrop=$bd behind gallery=$h"
    } else { L 'SANDWICH no kit-backdrop hwnd file (continuing without sandwich)' }
    [CW.N]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 700
    [CW.N]::SetCursorPos(5, 5) | Out-Null; Start-Sleep -Milliseconds 400
    $r = Get-Rect $h
    $vs = [System.Windows.Forms.SystemInformation]::VirtualScreen
    $bmp = New-Object System.Drawing.Bitmap($vs.Width, $vs.Height)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($vs.Left, $vs.Top, 0, 0, (New-Object System.Drawing.Size($vs.Width, $vs.Height))); $g.Dispose()
    $bmp.Save("$outDir\$tag-full.png", [System.Drawing.Imaging.ImageFormat]::Png)
    $ox = $r.Left - $vs.Left; $oy = $r.Top - $vs.Top; $w = $r.Right - $r.Left; $hh = $r.Bottom - $r.Top
    L "CAPTURE $tag rect=$($r.Left),$($r.Top) ${w}x${hh} cornerPref=$(Dwm-Int $h 33) fg=$([CW.N]::GetForegroundWindow() -eq $h)"
    $wins = 0
    foreach ($cn in @('tl', 'tr', 'bl', 'br')) {
        $sx = if ($cn -like '*l') { 1 } else { -1 }; $sy = if ($cn -like 't*') { 1 } else { -1 }
        $cx = if ($sx -eq 1) { $ox } else { $ox + $w - 1 }; $cy = if ($sy -eq 1) { $oy } else { $oy + $hh - 1 }
        # Wallpaper reference: 6px outside the window, diagonally, sampled in the same capture.
        $wx = [Math]::Min([Math]::Max(0, $cx - 6 * $sx), $vs.Width - 1); $wy = [Math]::Min([Math]::Max(0, $cy - 6 * $sy), $vs.Height - 1)
        $wp = $bmp.GetPixel($wx, $wy)
        $inner = $bmp.GetPixel($cx + 12 * $sx, $cy + 12 * $sy)
        $cp = $bmp.GetPixel($cx + $sx, $cy + $sy)   # 1px in on both axes (the outermost diagonal pixel inside the rect)
        $dW = Dist $cp $wp; $dI = Dist $cp $inner
        $near = if ($dW -lt $dI) { 'wallpaper' } else { 'inner' }
        if ($near -eq 'wallpaper') { $wins++ }
        $cnt = 0
        for ($dy = 0; $dy -lt 8; $dy++) { for ($dx = 0; $dx -lt 8; $dx++) { $px = $bmp.GetPixel($cx + $dx * $sx, $cy + $dy * $sy); if ((Dist $px $wp) -lt (Dist $px $inner)) { $cnt++ } } }
        L ("  CORNER $tag $cn corner(1,1)=$(Rgb $cp) inner(12,12)=$(Rgb $inner) wallpaper(-6,-6)=$(Rgb $wp) dW=$([Math]::Round($dW,1)) dI=$([Math]::Round($dI,1)) nearer=$near wallpaperPx8x8=$cnt/64")
        $crop = New-Object System.Drawing.Bitmap(160, 160); $cg = [System.Drawing.Graphics]::FromImage($crop)
        $cg.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::NearestNeighbor
        $cg.PixelOffsetMode = [System.Drawing.Drawing2D.PixelOffsetMode]::Half
        $srcX = if ($sx -eq 1) { $cx - 4 } else { $cx - 35 }; $srcY = if ($sy -eq 1) { $cy - 4 } else { $cy - 35 }
        $cg.DrawImage($bmp, (New-Object System.Drawing.Rectangle(0, 0, 160, 160)), (New-Object System.Drawing.Rectangle($srcX, $srcY, 40, 40)), [System.Drawing.GraphicsUnit]::Pixel)
        $cg.Dispose(); $crop.Save("$outDir\$tag-corner-$cn.png", [System.Drawing.Imaging.ImageFormat]::Png); $crop.Dispose()
    }
    $bmp.Dispose()
    L "RESULT $tag corners nearer=wallpaper $wins/4"
    $wins
}
