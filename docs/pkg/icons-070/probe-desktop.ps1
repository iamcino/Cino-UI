$ErrorActionPreference = 'Continue'
$log = 'C:\projects\yumi-icons-070\kit\docs\pkg\icons-070\evidence\desktop-probe.txt'
Add-Content -Path $log -Value ((Get-Date -Format 'HH:mm:ss') + ' PROBE START')
$np = Start-Process notepad -PassThru
Start-Sleep -Seconds 5
$found = $null
$sig = @'
using System;using System.Text;using System.Runtime.InteropServices;
public class WP{public delegate bool CB(IntPtr h,IntPtr l);
[DllImport("user32.dll")] public static extern bool EnumWindows(CB cb,IntPtr l);
[DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h,StringBuilder s,int n);
[DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);}
'@
Add-Type -TypeDefinition $sig
$titles = @()
$cb = [WP+CB]{ param($h,$l) $sb=New-Object Text.StringBuilder 256; [void][WP]::GetWindowTextW($h,$sb,256); if ($sb.ToString() -match 'Notepad|Cino UI gallery') { $script:titles += "$($sb.ToString()):$([WP]::IsWindowVisible($h))" }; return $true }
[void][WP]::EnumWindows($cb,[IntPtr]::Zero)
Add-Content -Path $log -Value ("notepad pid=" + $np.Id + " exited=" + $np.HasExited + " windows=" + ($titles -join '; '))
Stop-Process -Id $np.Id -Force -ErrorAction SilentlyContinue
Add-Content -Path $log -Value ((Get-Date -Format 'HH:mm:ss') + ' PROBE END')
