$ErrorActionPreference = 'Continue'
$dir = 'C:\projects\yumi-icons-070\kit\docs\pkg\icons-070\evidence'
$log = Join-Path $dir 'capture-evidence.txt'
New-Item -ItemType Directory -Force $dir | Out-Null
function L($m) { Add-Content -Path $log -Value ((Get-Date -Format 'HH:mm:ss') + ' ' + $m) }
Add-Type -MemberDefinition '[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y); [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern void mouse_event(uint f,uint x,uint y,int d,uint e); [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out RECT r); [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h); [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern IntPtr FindWindowW(string c,string t); public struct RECT{public int L; public int T; public int R; public int B;}' -Name U32 -Namespace W
$commit = 'b14c2ac3f49a16ff747735f97313f42ecbc5f155'
$exe = 'C:\projects\yumi-icons-070\kit\target\debug\cino-ui-gallery.exe'
function Leg($theme, $file) {
  $out = Join-Path $dir $file
  if ($theme -eq 'light') { $env:GALLERY_LIGHT = '1' } else { Remove-Item Env:GALLERY_LIGHT -ErrorAction SilentlyContinue }
  $env:GALLERY_PAGE = '3'
  $p = Start-Process $exe -PassThru
  $hwnd = [IntPtr]::Zero
  for ($i = 0; $i -lt 20; $i++) {
    Start-Sleep -Milliseconds 500
    $h = [W.U32]::FindWindowW($null, 'Cino UI gallery')
    if ($i % 6 -eq 5) { L "poll $file i=$i exited=$($p.HasExited) hwnd=$h" }
    if ($h -ne [IntPtr]::Zero) {
      $t = New-Object W.U32+RECT
      if ([W.U32]::GetWindowRect($h, [ref]$t) -and ($t.R - $t.L) -gt 400) { $hwnd = $h; break }
    }
  }
  if ($hwnd -eq [IntPtr]::Zero) { L "NOHWND $file"; Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue; return }
  Start-Sleep -Seconds 1
  [void][W.U32]::SetForegroundWindow($hwnd)
  $rc = New-Object W.U32+RECT
  $okr = [W.U32]::GetWindowRect($hwnd, [ref]$rc)
  $cx = [int](($rc.L + $rc.R) / 2); $cy = [int](($rc.T + $rc.B) / 2)
  L "win $file hwnd=$hwnd ok=$okr rect=$($rc.L),$($rc.T),$($rc.R),$($rc.B)"
  [void][W.U32]::SetCursorPos($cx, $cy)
  Start-Sleep -Milliseconds 400
  for ($i = 0; $i -lt 40; $i++) { [W.U32]::mouse_event(0x800, 0, 0, 120, 0); Start-Sleep -Milliseconds 25 }
  Start-Sleep -Milliseconds 800
  & python 'C:\projects\yumi-icons-070\kit\tools\os_capture.py' -Title 'Cino UI gallery' -Out $out -LogicalWidth 880 -Commit $commit -KitVersion '0.4.7' 2>&1 | ForEach-Object { L "cap: $_" }
  L "leg $file rc=$LASTEXITCODE"
  Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
  Start-Sleep -Seconds 1
}
Set-Location 'C:\projects\yumi-icons-070\kit'
L 'CAPTURE START v4 (env page 3, own HWND, wheel, os_capture)'
Leg 'dark' 'gallery-icons-dark-bottom.png'
Leg 'light' 'gallery-icons-light-bottom.png'
foreach ($f in @('gallery-icons-dark-bottom.png','gallery-icons-light-bottom.png')) {
  $p = Join-Path $dir $f
  if (Test-Path $p) { L ('FILE ' + $f + ' bytes=' + (Get-Item $p).Length + ' sha256=' + (Get-FileHash $p -Algorithm SHA256).Hash) }
  else { L ('MISSING ' + $f) }
}
L 'CAPTURE DONE'
Set-Content -Path (Join-Path $dir 'capture.done.txt') -Value 'ok'
