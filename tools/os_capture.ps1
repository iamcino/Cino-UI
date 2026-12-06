# Window screenshot fallback for the gallery capture CLI.
# Finds a top-level window by title, captures its rectangle plus an 8px
# margin so corner triangles can be compared with the desktop, and writes
# a sidecar json (margin, size, scale against the requested logical width).
param(
    [Parameter(Mandatory = $true)][string]$Title,
    [Parameter(Mandatory = $true)][string]$Out,
    [int]$LogicalWidth = 1280
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class GalleryCap {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc lpEnumFunc, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder lpString, int nMaxCount);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT lpRect);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    public struct RECT { public int Left, Top, Right, Bottom; }
}
"@
$found = [IntPtr]::Zero
$cb = [GalleryCap+EnumProc]{
    param($h, $l)
    if (-not [GalleryCap]::IsWindowVisible($h)) { return $true }
    $sb = New-Object System.Text.StringBuilder 512
    [void][GalleryCap]::GetWindowText($h, $sb, $sb.Capacity)
    if ($sb.ToString() -eq $Title) { $script:found = $h; return $false }
    return $true
}
[void][GalleryCap]::EnumWindows($cb, [IntPtr]::Zero)
if ($found -eq [IntPtr]::Zero) { Write-Error "window not found: $Title"; exit 2 }
[void][GalleryCap]::SetForegroundWindow($found)
Start-Sleep -Milliseconds 200
$rect = New-Object GalleryCap+RECT
[void][GalleryCap]::GetWindowRect($found, [ref]$rect)
$margin = 8
$left = $rect.Left - $margin
$top = $rect.Top - $margin
$width = ($rect.Right - $rect.Left) + (2 * $margin)
$height = ($rect.Bottom - $rect.Top) + (2 * $margin)
$bmp = New-Object System.Drawing.Bitmap $width, $height
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.CopyFromScreen($left, $top, 0, 0, (New-Object System.Drawing.Size $width, $height))
$g.Dispose()
$dir = Split-Path -Parent $Out
if ($dir -and -not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir | Out-Null }
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
$innerW = $rect.Right - $rect.Left
$scale = 1.0
if ($LogicalWidth -gt 0) { $scale = $innerW / $LogicalWidth }
$meta = @{
    margin = $margin
    scale = $scale
    physical_width = $innerW
    physical_height = ($rect.Bottom - $rect.Top)
    image_width = $width
    image_height = $height
    capture = "os"
} | ConvertTo-Json -Compress
$metaPath = $Out + ".json"
Set-Content -Path $metaPath -Value $meta -Encoding utf8
Write-Output $metaPath
