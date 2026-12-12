$ErrorActionPreference = 'Continue'
$dir = 'C:\projects\yumi-icons-070\kit\docs\pkg\icons-070\evidence'
$log = Join-Path $dir 'capture-evidence.txt'
function L($m) { Add-Content -Path $log -Value ((Get-Date -Format 'HH:mm:ss') + ' ' + $m) }
Add-Type -MemberDefinition '[System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool SetCursorPos(int x,int y); [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern void mouse_event(uint f,uint x,uint y,int d,uint e); [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern IntPtr FindWindowW(string c,string t); [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h,out RECT r); public struct RECT{public int L; public int T; public int R; public int B;}' -Name U32 -Namespace WS
$exe = 'C:\projects\yumi-icons-070\kit\target\debug\cino-ui-gallery.exe'
Set-Location 'C:\projects\yumi-icons-070\kit'
function Side($theme, $file, $delta) {
  $out = Join-Path $dir $file
  Remove-Item Env:GALLERY_LIGHT -ErrorAction SilentlyContinue
  if ($theme -eq 'light') { $env:GALLERY_LIGHT = '1' }
  $p = Start-Process $exe -ArgumentList @('--gallery','--page','icons','--theme',$theme,'--freeze','--size','880x620','--out',$out) -PassThru
  $w = New-Object WS.U32+RECT
  $sent = 0
  for ($i = 0; $i -lt 60; $i++) {
    Start-Sleep -Milliseconds 50
    $p.Refresh()
    $h = $p.MainWindowHandle
    if ($h -ne [IntPtr]::Zero -and [WS.U32]::GetWindowRect($h, [ref]$w) -and ($w.R - $w.L) -gt 400) {
      $cx = [int](($w.L + $w.R) / 2); $cy = [int](($w.T + $w.B) / 2 + 100)
      [void][WS.U32]::SetCursorPos($cx, $cy)
      Start-Sleep -Milliseconds 20
      [WS.U32]::mouse_event(0x800, 0, 0, $delta, 0)
      $sent++
      if ($sent -ge 8) { break }
    }
  }
  if (-not $p.WaitForExit(20000)) { $p.Kill() }
  L "side $theme $file wheels=$sent exit=$($p.ExitCode)"
  if (Test-Path $out) { L ('FILE ' + $file + ' sha256=' + (Get-FileHash $out -Algorithm SHA256).Hash) } else { L ('MISSING ' + $file) }
}
L 'SCROLL-CAPTURE START v8'
Side 'dark' 'gallery-icons-dark-scrolled.png' 1200

Side 'light' 'gallery-icons-light-scrolled.png' 1200
L 'SCROLL-CAPTURE DONE'
Set-Content -Path (Join-Path $dir 'capture.done.txt') -Value 'ok'
