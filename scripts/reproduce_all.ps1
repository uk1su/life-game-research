$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
New-Item -ItemType Directory -Force -Path "$Root\bin" | Out-Null

$RustC = "$env:USERPROFILE\.cargo\bin\rustc.exe"
if (-not (Test-Path $RustC)) { $RustC = "rustc" }

foreach ($name in @("pillar1_still_lifes", "pillar2_ecosystem", "pillar3_phase_diagram", "pillar4_rule_universe")) {
    Write-Host "Compiling $name.rs ..."
    & $RustC -C opt-level=3 -C target-cpu=native "$Root\src\$name.rs" -o "$Root\bin\$name.exe"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "Running Pillar 1..4 ..."
& "$Root\bin\pillar1_still_lifes.exe"
& "$Root\bin\pillar2_ecosystem.exe"
& "$Root\bin\pillar3_phase_diagram.exe"
& "$Root\bin\pillar4_rule_universe.exe"

Write-Host "Running Python extraction and kinetic synthesis ..."
python "$Root\scripts\extract_special_still_lifes.py"
python "$Root\scripts\analyze_and_plot.py"
Write-Host "All pillars reproduced."
