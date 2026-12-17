# Installe Dionysos Glass sous Windows (utilisateur courant), sans droits administrateur.
#
#   irm https://raw.githubusercontent.com/PIWI10/dionysos-glass/glass/install.ps1 | iex
#
# Télécharge le dernier installeur, vérifie sa somme SHA-256, puis l'exécute en silencieux.
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$repo = 'PIWI10/dionysos-glass'
$asset = 'dionysos-glass-windows-x64-setup.exe'
$base = "https://github.com/$repo/releases/latest/download"

if ([Environment]::Is64BitOperatingSystem -eq $false) {
  throw 'Dionysos Glass needs 64-bit Windows.'
}

$dir = Join-Path $env:TEMP ('dionysos-glass-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $dir | Out-Null
try {
  $setup = Join-Path $dir $asset
  Write-Host "-> $asset"
  Invoke-WebRequest "$base/$asset" -OutFile $setup -UseBasicParsing
  $sumsFile = Join-Path $dir 'SHA256SUMS'
  Invoke-WebRequest "$base/SHA256SUMS" -OutFile $sumsFile -UseBasicParsing
  $line = Get-Content $sumsFile | Where-Object { $_ -match " $([regex]::Escape($asset))\s*$" } | Select-Object -First 1
  if (-not $line) { throw "No checksum for ${asset}: nothing installed." }
  $expected = ($line -split '\s+')[0].ToLower()
  $actual = (Get-FileHash $setup -Algorithm SHA256).Hash.ToLower()
  if ($actual -ne $expected) { throw "Wrong SHA-256 for ${asset}: nothing installed." }

  # NSIS : /S = silencieux, installation pour l'utilisateur courant.
  Start-Process -FilePath $setup -ArgumentList '/S' -Wait
  Write-Host 'Installed: "Dionysos Glass" is in the Start menu.'
  Write-Host 'Background picture: & "$env:LOCALAPPDATA\Dionysos Glass\dionysos-glass.exe" --wallpaper <picture>   (none = gradient)'
}
finally {
  Remove-Item -Recurse -Force $dir -ErrorAction SilentlyContinue
}
