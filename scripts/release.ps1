# Builds the installer and its SHA-256 sum. Run from the repo root: powershell -File scripts/release.ps1
$ErrorActionPreference = 'Stop'
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
python -I scripts/build_notices.py
if ($LASTEXITCODE -ne 0) { throw 'notices failed' }
Push-Location src-tauri
cargo tauri build
$code = $LASTEXITCODE
Pop-Location
if ($code -ne 0) { throw 'build failed' }
$dir = 'target\release\bundle\nsis'
$lines = Get-ChildItem $dir -Filter *-setup.exe | ForEach-Object { "$((Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower())  $($_.Name)" }
$lines | Set-Content -Encoding ascii "$dir\SHA256SUMS.txt"
$lines
