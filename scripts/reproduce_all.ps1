$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
New-Item -ItemType Directory -Force -Path "$Root\bin" | Out-Null

$RustC = "$env:USERPROFILE\.cargo\bin\rustc.exe"
if (-not (Test-Path $RustC)) { $RustC = "rustc" }

$pillars = @(
    "pillar1_still_lifes",
    "pillar2_ecosystem",
    "pillar3_phase_diagram",
    "pillar4_rule_universe",
    "pillar5_theorems_and_n15",
    "pillar6_oscillators_spaceships",
    "pillar7_pareto_universes",
    "pillar8_fss_and_kinetics",
    "pillar9_repair_density_bounds",
    "pillar10_alien_engineering",
    "pillar11_perturbed_universality"
)

foreach ($name in $pillars) {
    Write-Host "Compiling $name.rs ..."
    & $RustC -C opt-level=3 -C target-cpu=native "$Root\src\$name.rs" -o "$Root\bin\$name.exe"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

foreach ($name in $pillars) {
    Write-Host "Running $name.exe ..."
    & "$Root\bin\$name.exe"
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "Running Python extraction, verification, and plotting ..."
python "$Root\scripts\extract_special_still_lifes.py"
python "$Root\scripts\export_and_verify_rles.py"
python "$Root\scripts\analyze_and_plot.py"
python "$Root\scripts\plot_phase2_and_gifs.py"
python "$Root\scripts\plot_phase3_and_gifs.py"
Write-Host "All 11 pillars and verification logs reproduced."
