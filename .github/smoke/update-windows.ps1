# Installe Dionysos Glass, puis lui propose une fausse version plus récente (update-feed.mjs) avec la mise
# à jour automatique allumée : l'appli doit télécharger l'installeur, le lancer et se rouvrir toute seule.
#   update-windows.ps1 <installeur.exe>
param([Parameter(Mandatory)][string]$Setup)
$ErrorActionPreference = 'Stop'
$exe = Join-Path $env:LOCALAPPDATA 'Dionysos Glass\dionysos-glass.exe'
$data = Join-Path $env:APPDATA 'dionysos-glass'
$appLog = Join-Path $data 'logs\latest.log'

function Read-Log { if (Test-Path $appLog) { Get-Content $appLog -Raw -Encoding utf8 } else { '' } }
function Wait-For([string]$What, [int]$Seconds, [scriptblock]$Test) {
  for ($i = 0; $i -lt $Seconds; $i += 3) { if (& $Test) { "✓ $What"; return }; Start-Sleep 3 }
  Add-Type -AssemblyName System.Windows.Forms, System.Drawing
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  [System.Drawing.Graphics]::FromImage($bmp).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $bmp.Save("$PWD\failure.png")
  Read-Log
  Get-Content feed.log -ErrorAction SilentlyContinue
  throw "timeout: $What"
}

Start-Process $Setup '/S' -Wait
if (-not (Test-Path $exe)) { throw "not installed: $exe" }

# Premier lancement : l'appli écrit ses réglages et cherche une mise à jour sur GitHub.
$answered = 'est à jour|Mise à jour disponible|status client error \((403|429)'
$first = Start-Process $exe -PassThru
for ($i = 0; $i -lt 90 -and (Read-Log) -notmatch $answered; $i += 3) { Start-Sleep 3 }
if ((Read-Log) -notmatch $answered) {
  # Réseau d'une machine neuve, ou Discord qui répond 502 (1 fois sur 48 mesurées) : un second essai, signalé.
  Write-Host '::warning::Discord did not load on the first start, trying once more'
  Get-Process dionysos-glass, msedgewebview2 -ErrorAction SilentlyContinue | Stop-Process -Force
  Start-Sleep 3
  $first = Start-Process $exe -PassThru
}
Wait-For 'first start, update check answered' 240 { (Read-Log) -match $answered }
Copy-Item $appLog first-start.log
Get-Process dionysos-glass | Stop-Process -Force
Start-Sleep 5

$config = Join-Path $data 'config.json'
$json = Get-Content $config -Raw | ConvertFrom-Json
$json | Add-Member autoupdate $true -Force
[System.IO.File]::WriteAllText($config, ($json | ConvertTo-Json -Depth 20))

Start-Process node ".github/smoke/update-feed.mjs $Setup" -RedirectStandardOutput feed.log -RedirectStandardError feed-errors.log -NoNewWindow
Start-Sleep 2
$env:DIONYSOS_UPDATE_FEED = 'http://127.0.0.1:8099/latest'
$old = Start-Process $exe -PassThru
Wait-For 'package downloaded' 240 { (Get-Content feed.log -Raw) -match '/dionysos-glass-windows-x64-setup\.exe' }
Wait-For 'old instance closed' 60 { $old.HasExited }
Wait-For 'reopened by the installer' 120 { Get-Process dionysos-glass -ErrorAction SilentlyContinue | Where-Object { $_.Id -ne $old.Id } }
Wait-For 'the reopened app runs' 240 { (Read-Log) -match 'est à jour|status client error \((403|429)' }
Copy-Item $appLog after-update.log
"✓ Dionysos Glass updated itself on Windows"
