$ErrorActionPreference = 'Continue'
$dir = 'C:\projects\yumi-icons-070\kit\docs\pkg\icons-070\evidence'
$log = Join-Path $dir 'capture-evidence.txt'
New-Item -ItemType Directory -Force $dir | Out-Null
function L($m) { Add-Content -Path $log -Value ((Get-Date -Format 'HH:mm:ss') + ' ' + $m) }
Set-Location 'C:\projects\yumi-icons-070\kit'
L 'CAPTURE START v7 (in-binary --out lane, 880x2650 full icons page)'
& '.\target\debug\cino-ui-gallery.exe' --gallery --page icons --theme dark --freeze --size 880x2650 --out (Join-Path $dir 'gallery-icons-dark-full.png') 2>&1 | ForEach-Object { L "dark: $_" }
L ('dark rc=' + $LASTEXITCODE)
& '.\target\debug\cino-ui-gallery.exe' --gallery --page icons --theme light --freeze --size 880x2650 --out (Join-Path $dir 'gallery-icons-light-full.png') 2>&1 | ForEach-Object { L "light: $_" }
L ('light rc=' + $LASTEXITCODE)
foreach ($f in @('gallery-icons-dark-full.png','gallery-icons-light-full.png')) {
  $p = Join-Path $dir $f
  if (Test-Path $p) { L ('FILE ' + $f + ' bytes=' + (Get-Item $p).Length + ' sha256=' + (Get-FileHash $p -Algorithm SHA256).Hash) }
  else { L ('MISSING ' + $f) }
}
L 'CAPTURE DONE'
Set-Content -Path (Join-Path $dir 'capture.done.txt') -Value 'ok'
