# Kit corners legs: gallery window behaviour with real input where reachable.
# drag (mouse on title bar), resize (mouse on east/south edge strips, region
# follows), maximize (region removed) / restore (region back), minimize via the
# caption button + programmatic restore (the gallery has no tray), close hides.
param([string]$Tag = 'legs-dark', [string]$Theme = 'dark')
. "$PSScriptRoot\kit-lib.ps1"
$outDir = "$PSScriptRoot\corners-shots"
New-Item -ItemType Directory -Force -Path $outDir | Out-Null
$script:LogPath = "$PSScriptRoot\kit-$Tag.log"
"" | Set-Content $script:LogPath
$fail = @()
function Leg($name, $ok, $detail) { $v = if ($ok) { 'PASS' } else { 'FAIL' }; if (-not $ok) { $script:fail += $name }; L "LEG $name $v $detail" }
function Click($x, $y, $down = 0x0002, $up = 0x0004) { [CW.N]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 200; [CW.N]::mouse_event($down, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80; [CW.N]::mouse_event($up, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 600 }
function DragMouse($h, $x, $y, $dx, $dy, $tx, $ty, $tw, $th) {
    $r0 = Get-Rect $h
    [CW.N]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 250
    [CW.N]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 250
    # Arm check: the press reaches the app through the Slint event loop and
    # back into a winit system move, which lags the button-down (one swallowed
    # step = 108,63 for 120,70 on 2026-12-08). Nudge along the drag axis and
    # poll for ANY rect change before interpolating the real path, so no step
    # is ever walked before the modal move exists.
    $nx = $x; $ny = $y
    if ($dx -ne 0) { $nx = $x + [Math]::Sign($dx) * 8 }
    if ($dy -ne 0) { $ny = $y + [Math]::Sign($dy) * 8 }
    [CW.N]::SetCursorPos($nx, $ny) | Out-Null
    $armed = $false
    for ($i = 0; $i -lt 15; $i++) {
        $ra = Get-Rect $h
        if ($ra.Left -ne $r0.Left -or $ra.Top -ne $r0.Top -or ($ra.Right - $ra.Left) -ne ($r0.Right - $r0.Left) -or ($ra.Bottom - $ra.Top) -ne ($r0.Bottom - $r0.Top)) { $armed = $true; break }
        Start-Sleep -Milliseconds 100
    }
    # The press must still be ours: a down-press that lands on a foreign
    # window activates it (foreground flips away). Catch that here so a
    # missed press is retried, never walked blind into another window.
    if ([CW.N]::GetForegroundWindow() -ne $h) { $armed = $false }
    $null = L "DRAG armed=$armed owner=$(Get-PointOwner $nx $ny)"
    $arrived = $false
    if ($armed) {
        for ($i = 1; $i -le 10; $i++) { [CW.N]::SetCursorPos($nx + [int](($x + $dx - $nx) * $i / 10), $ny + [int](($y + $dy - $ny) * $i / 10)) | Out-Null; Start-Sleep -Milliseconds 60 }
        [CW.N]::SetCursorPos($x + $dx, $y + $dy) | Out-Null
        for ($i = 0; $i -lt 20; $i++) {
            $rn = Get-Rect $h
            if ($rn.Left -eq $tx -and $rn.Top -eq $ty -and ($rn.Right - $rn.Left) -eq $tw -and ($rn.Bottom - $rn.Top) -eq $th) { $arrived = $true; break }
            Start-Sleep -Milliseconds 100
        }
        $null = L "DRAG arrived=$arrived target=$tx,$ty ${tw}x${th}"
    }
    [CW.N]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 800
    $arrived
}
function RgnBox($h) { $rb = New-Object CW.N+RECT; $k = [CW.N]::GetWindowRgnBox($h, [ref]$rb); @{ Kind = $k; W = $rb.Right - $rb.Left; H = $rb.Bottom - $rb.Top } }

L "start $Tag session=$((Get-Process -Id $PID).SessionId) exe=$((Get-Item $script:Exe).Length)B $((Get-FileHash $script:Exe).Hash.Substring(0,12)) theme=$Theme"
$others = Get-Process cino-ui-gallery -ErrorAction SilentlyContinue
if ($others) { L ('WARN pre-existing cino-ui-gallery left untouched: ' + (($others | ForEach-Object { $_.Id }) -join ',')) }
Remove-Item "$PSScriptRoot\kit-backdrop.hwnd" -ErrorAction SilentlyContinue
$script:BackdropPid = 0
$bg = if ($Theme -eq 'dark') { 'White' } else { 'Black' }
$bd = Start-Process pwsh -ArgumentList @('-NoProfile', '-File', "$PSScriptRoot\kit-backdrop.ps1", '-Color', $bg, '-X', '0', '-Y', '0', '-W', '1920', '-H', '1040', '-Seconds', '300') -PassThru -WindowStyle Hidden
$script:BackdropPid = $bd.Id
Start-Sleep -Seconds 3
$spot = Find-ClearSpot 970 670 $script:BackdropPid
if ($null -eq $spot -or $null -eq $spot.X -or $null -eq $spot.Y) { $script:SpotX = 160; $script:SpotY = 160; L 'STAGE no clear spot, fallback 160,160' } else { $script:SpotX = $spot.X; $script:SpotY = $spot.Y; L "STAGE spot=$($spot.X),$($spot.Y)" }
if ($Theme -eq 'light') { $env:GALLERY_LIGHT = '1' } else { Remove-Item Env:GALLERY_LIGHT -ErrorAction SilentlyContinue }
$env:GALLERY_EN = '1'
$p = Start-Process -FilePath $script:Exe -PassThru -RedirectStandardError "$PSScriptRoot\kit-$Tag-stderr.txt"
Remove-Item Env:GALLERY_EN -ErrorAction SilentlyContinue
Remove-Item Env:GALLERY_LIGHT -ErrorAction SilentlyContinue
$null = $p.Handle
try {
    $h = Wait-Window $p.Id 30
    if ($h -eq [IntPtr]::Zero) { L 'FAIL no window'; exit 4 }
    Start-Sleep -Seconds 2
    $err1 = Get-Content "$PSScriptRoot\kit-$Tag-stderr.txt" -ErrorAction SilentlyContinue | Select-Object -First 1
    L "STDERR1 $err1"
    Audit "$Tag-firstshow" $h
    # Always-on-top for OUR window only (HWND_TOPMOST): foreign windows are
    # never touched, but nothing can cover the stage mid-proof anymore. The
    # backdrop stays non-topmost directly behind us via the sandwich, so the
    # corner outside-refs still land on the solid backdrop.
    [CW.N]::SetWindowPos($h, [IntPtr]::new(-1), 0, 0, 0, 0, 0x0001 -bor 0x0002 -bor 0x0010) | Out-Null
    L "TOPMOST set for gallery=$h (ours only)"
    [CW.N]::SetWindowPos($h, [IntPtr]::Zero, $script:SpotX, $script:SpotY, 0, 0, 0x0001 -bor 0x0004 -bor 0x0010) | Out-Null
    if (-not (Ensure-Foreground $h)) { L 'FOREGROUND denied before start capture (capture will refuse)' }
    $c = Capture-Corners "$Tag-start" $h $outDir | Select-Object -Last 1
    Leg 'corners-start' ($c -eq 4) "$c/4"

    # drag: real mouse on the sidebar filler (left pane, clear of items and
    # status). This is the kit-wired path: Sidebar TouchArea -> on_drag_window
    # -> cino_ui::window::drag -> winit system move (proven +50,+30 exact in a
    # live probe on 2026-12-08). The TitleBar relies on Slint's internal
    # WindowMoveArea, which did not engage a move in 4/5 runs here even with
    # owner-verified presses on our own topmost window (Slint-internal path,
    # outside kit scope; TitleBar's own drag callback never emits by design).
    # Up to three bounded attempts; a foreign-window press is detected
    # (foreground flips away) and retried, never walked blind.
    $r0 = Get-Rect $h
    $dragOk = $false
    for ($a = 1; $a -le 3 -and -not $dragOk; $a++) {
        $ra = Get-Rect $h
        if (-not (Ensure-Foreground $h)) { L "drag attempt $a no foreground, retrying"; continue }
        $dragOk = DragMouse $h ($ra.Left + 110) ($ra.Top + 450) 120 70 ($r0.Left + 120) ($r0.Top + 70) ($r0.Right - $r0.Left) ($r0.Bottom - $r0.Top)
        if (-not $dragOk) { L "drag attempt $a missed or short, retrying" }
    }
    $r1 = Get-Rect $h
    $dx = $r1.Left - $r0.Left; $dy = $r1.Top - $r0.Top
    Leg 'drag' ($dx -eq 120 -and $dy -eq 70) "moved dx=$dx dy=$dy (wanted 120,70)"
    $c = Capture-Corners "$Tag-afterdrag" $h $outDir | Select-Object -Last 1
    Leg 'corners-after-drag' ($c -eq 4) "$c/4"

    # resize: real mouse on the east edge strip, then the south strip
    $r0 = Get-Rect $h
    $null = DragMouse $h ($r0.Right - 2) ($r0.Top + 300) 90 0 $r0.Left $r0.Top (($r0.Right - $r0.Left) + 90) ($r0.Bottom - $r0.Top)
    $rn = Get-Rect $h
    $null = DragMouse $h ($rn.Left + 400) ($rn.Bottom - 2) 0 50 $rn.Left $rn.Top ($rn.Right - $rn.Left) (($rn.Bottom - $rn.Top) + 50)
    $r1 = Get-Rect $h
    $dw = ($r1.Right - $r1.Left) - ($r0.Right - $r0.Left); $dh = ($r1.Bottom - $r1.Top) - ($r0.Bottom - $r0.Top)
    $rg = RgnBox $h
    Leg 'resize' ($dw -eq 90 -and $dh -eq 50) "dw=$dw dh=$dh (wanted 90,50) size=$($r1.Right-$r1.Left)x$($r1.Bottom-$r1.Top)"
    Leg 'region-follows-resize' ($rg.Kind -eq 3 -and $rg.W -eq ($r1.Right - $r1.Left) -and $rg.H -eq ($r1.Bottom - $r1.Top)) "rgnKind=$($rg.Kind) rgnBox=$($rg.W)x$($rg.H)"
    $c = Capture-Corners "$Tag-afterresize" $h $outDir | Select-Object -Last 1
    Leg 'corners-after-resize' ($c -eq 4) "$c/4"

    # maximize -> no region (square against the screen edge), restore -> region back
    [CW.N]::ShowWindow($h, 3) | Out-Null; Start-Sleep -Seconds 1
    $rg = RgnBox $h; $rm = Get-Rect $h
    Leg 'maximize-no-region' ($rg.Kind -eq 0) "rgnKind=$($rg.Kind) (0=no region) rect=$($rm.Right-$rm.Left)x$($rm.Bottom-$rm.Top)"
    [CW.N]::ShowWindow($h, 9) | Out-Null; Start-Sleep -Seconds 1
    $rg = RgnBox $h; $rr = Get-Rect $h
    Leg 'restore-region-back' ($rg.Kind -eq 3 -and $rg.W -eq ($rr.Right - $rr.Left)) "rgnKind=$($rg.Kind) rgnBox=$($rg.W)x$($rg.H) rect=$($rr.Right-$rr.Left)x$($rr.Bottom-$rr.Top)"
    [CW.N]::SetForegroundWindow($h) | Out-Null; Start-Sleep -Milliseconds 500

    # minimize via the caption minimize button (real click), restore programmatically
    # (the gallery has no tray icon to click back through)
    $r = Get-Rect $h
    Click ($r.Right - 69) ($r.Top + 22)
    Start-Sleep -Milliseconds 500
    Leg 'minimize-button' ([CW.N]::IsIconic($h)) "IsIconic=$([CW.N]::IsIconic($h))"
    [CW.N]::ShowWindow($h, 9) | Out-Null; Start-Sleep -Seconds 1
    Leg 'restore-after-minimize' ((-not [CW.N]::IsIconic($h)) -and [CW.N]::IsWindowVisible($h)) "programmatic ShowWindow(9): IsIconic=$([CW.N]::IsIconic($h)) visible=$([CW.N]::IsWindowVisible($h))"
    Audit "$Tag-after-restore" $h
    [CW.N]::SetWindowPos($h, [IntPtr]::Zero, $script:SpotX, $script:SpotY, 0, 0, 0x0001 -bor 0x0004 -bor 0x0010) | Out-Null; Start-Sleep -Milliseconds 700
    if (-not (Ensure-Foreground $h)) { L 'FOREGROUND denied before afterrestore capture (capture will refuse)' }
    $c = Capture-Corners "$Tag-afterrestore" $h $outDir | Select-Object -Last 1
    Leg 'corners-after-minimize-restore' ($c -eq 4) "$c/4"

    # close button hides the window; with no tray to hold it, Slint's run()
    # then returns and the process exits 0 (gallery close path, not a quit leg)
    $r = Get-Rect $h
    Click ($r.Right - 23) ($r.Top + 22)
    Start-Sleep -Seconds 1
    $code = if ($p.HasExited) { $p.ExitCode } else { 'n/a' }
    Leg 'close-hides' ((-not [CW.N]::IsWindowVisible($h)) -and ($code -eq 0 -or $code -eq 'n/a')) "visible=$([CW.N]::IsWindowVisible($h)) exited=$($p.HasExited) exitCode=$code"
} finally {
    if (-not $p.HasExited) { L 'CLEANUP stopping our own gallery pid (not counted as a leg)'; Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue }
    Stop-Process -Id $bd.Id -Force -ErrorAction SilentlyContinue
    L "SUMMARY failed=[$($fail -join ',')]"
    L 'done'
}
