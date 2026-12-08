# Solid-colour borderless backdrop window so corner pixels have a known contrasting background.
param([string]$Color = 'White', [int]$X = 0, [int]$Y = 0, [int]$W = 1400, [int]$H = 1000, [int]$Seconds = 300)
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$f = New-Object System.Windows.Forms.Form
$f.FormBorderStyle = 'None'; $f.StartPosition = 'Manual'; $f.ShowInTaskbar = $false
$f.BackColor = [System.Drawing.Color]::FromName($Color)
$f.Location = New-Object System.Drawing.Point($X, $Y); $f.Size = New-Object System.Drawing.Size($W, $H)
$f.Text = 'kit-backdrop'
$hwndPath = Join-Path $PSScriptRoot 'kit-backdrop.hwnd'
$f.Add_Load({ [IO.File]::WriteAllText($hwndPath, $f.Handle.ToInt64().ToString(), (New-Object Text.UTF8Encoding($false))) })
$f.Add_FormClosed({ Remove-Item $hwndPath -ErrorAction SilentlyContinue })
$t = New-Object System.Windows.Forms.Timer; $t.Interval = $Seconds * 1000; $t.add_Tick({ $f.Close() }); $t.Start()
[System.Windows.Forms.Application]::Run($f)
