# Local CI. Run from the repo root: powershell -File scripts/ci.ps1
$ErrorActionPreference = 'Stop'
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
function Step($name, [scriptblock]$b) { Write-Host "== $name"; & $b; if ($LASTEXITCODE -ne 0) { throw "$name failed" } }
Step 'fmt'    { cargo fmt --all --check }
Step 'clippy' { cargo clippy --workspace --all-targets -- -D warnings }
Step 'test'   { cargo test --workspace }
# Fuzzing (fuzz/, needs nightly + cargo-fuzz) is intentionally not part of this script.
Step 'bundled portraits' {
  # A clean checkout (as on GitHub) only has tracked files: all seven must be tracked.
  if (@(git ls-files ui/public/portraits).Count -eq 7) { cmd /c exit 0 } else { cmd /c exit 1 }
}
foreach ($t in 'audit','deny') {
  if (Get-Command "cargo-$t" -ErrorAction SilentlyContinue) { Step $t { if ($t -eq 'audit') { cargo audit } else { cargo deny check } } } else { Write-Host "== $t : SKIPPED (not installed)" }
}