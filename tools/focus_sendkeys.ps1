# Send real Tab keys to the gallery probe.
# AppActivate alone loses the foreground lock when another app (EasyKey)
# is in front: it returns true, then the keys land elsewhere and the
# focus log stays empty. Hold the probe topmost for the duration of the
# send, then drop that flag.
param(
    [Parameter(Mandatory = $true)][string]$Title,
    [Parameter(Mandatory = $true)][string]$Key,
    [Parameter(Mandatory = $true)][int]$Count
)
$ErrorActionPreference = 'Stop'
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public static class FocusSend {
    public delegate bool EnumProc(IntPtr hWnd, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc lpEnumFunc, IntPtr lParam);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int GetWindowText(IntPtr hWnd, StringBuilder lpString, int nMaxCount);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr hWnd);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hWnd, IntPtr hWndInsertAfter, int X, int Y, int cx, int cy, uint uFlags);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint pid);
    [DllImport("user32.dll")] public static extern bool AttachThreadInput(uint idAttach, uint idAttachTo, bool fAttach);
    [DllImport("user32.dll")] public static extern void keybd_event(byte bVk, byte bScan, uint dwFlags, System.UIntPtr dwExtraInfo);
    [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr hWnd, uint msg, IntPtr wParam, IntPtr lParam);
}
"@

$found = [IntPtr]::Zero
$cb = [FocusSend+EnumProc]{
    param($h, $l)
    if (-not [FocusSend]::IsWindowVisible($h)) { return $true }
    $sb = New-Object System.Text.StringBuilder 512
    [void][FocusSend]::GetWindowText($h, $sb, $sb.Capacity)
    if ($sb.ToString() -eq $Title) { $script:found = $h; return $false }
    return $true
}
[void][FocusSend]::EnumWindows($cb, [IntPtr]::Zero)
if ($found -eq [IntPtr]::Zero) {
    Write-Output "activate=False fg=missing"
    exit 0
}

function Set-ProbeFront {
    $fg = [FocusSend]::GetForegroundWindow()
    $junk = 0
    $fgThread = [FocusSend]::GetWindowThreadProcessId($fg, [ref]$junk)
    $myThread = [FocusSend]::GetCurrentThreadId()
    # Alt tap lifts the foreground lock for a process that is not already in front.
    [FocusSend]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero)
    [FocusSend]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero)
    [void][FocusSend]::AttachThreadInput($myThread, $fgThread, $true)
    [void][FocusSend]::ShowWindow($script:found, 5)
    [void][FocusSend]::BringWindowToTop($script:found)
    # HWND_TOPMOST = -1. SWP_NOMOVE | SWP_NOSIZE.
    [void][FocusSend]::SetWindowPos($script:found, [IntPtr](-1), 0, 0, 0, 0, 0x0003)
    [void][FocusSend]::SetForegroundWindow($script:found)
    [void][FocusSend]::AttachThreadInput($myThread, $fgThread, $false)
}

function Get-FgTitle {
    $sb = New-Object System.Text.StringBuilder 512
    [void][FocusSend]::GetWindowText([FocusSend]::GetForegroundWindow(), $sb, $sb.Capacity)
    return $sb.ToString()
}

Set-ProbeFront
Start-Sleep -Milliseconds 120
$shift = $Key.StartsWith('+')
if ((Get-FgTitle) -eq $Title) {
    $ws = New-Object -ComObject WScript.Shell
    1..$Count | ForEach-Object {
        if ((Get-FgTitle) -ne $Title) { Set-ProbeFront; Start-Sleep -Milliseconds 40 }
        $ws.SendKeys($Key)
        Start-Sleep -Milliseconds 160
    }
} else {
    # An elevated window can hold the foreground lock. Post the tabs to the
    # probe HWND so they still arrive while its event loop is pumping.
    1..$Count | ForEach-Object {
        if ($shift) { [void][FocusSend]::PostMessage($script:found, 0x100, [IntPtr]0x10, [IntPtr]::Zero) }
        [void][FocusSend]::PostMessage($script:found, 0x100, [IntPtr]0x09, [IntPtr]::Zero)
        [void][FocusSend]::PostMessage($script:found, 0x101, [IntPtr]0x09, [IntPtr]::Zero)
        if ($shift) { [void][FocusSend]::PostMessage($script:found, 0x101, [IntPtr]0x10, [IntPtr]::Zero) }
        Start-Sleep -Milliseconds 120
    }
}
# HWND_NOTOPMOST = -2.
[void][FocusSend]::SetWindowPos($found, [IntPtr](-2), 0, 0, 0, 0, 0x0003)
$fgTitle = Get-FgTitle
$ok = $fgTitle -eq $Title
Write-Output ("activate=" + $ok + " fg=" + $fgTitle)
