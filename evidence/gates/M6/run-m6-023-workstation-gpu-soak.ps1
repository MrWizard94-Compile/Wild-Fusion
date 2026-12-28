param(
    [int]$SoakSecs = 600,
    [int]$RunsPerScene = 3
)
$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..\..")
Set-Location $RepoRoot
$TargetDir = Join-Path $env:TEMP ("wf-m6-023-target-" + [Guid]::NewGuid().ToString("N").Substring(0,8))
New-Item -ItemType Directory -Force -Path $TargetDir | Out-Null
try {
    $env:CARGO_TARGET_DIR = $TargetDir
    Write-Host "[M6-023] Running hardware GTX 1660 Ti soak ($RunsPerScene x ${SoakSecs}s per scene) in $RepoRoot"
    node evidence/gates/M6/run-m6-023-workstation-gpu-soak.mjs "--duration-secs=$SoakSecs" "--runs=$RunsPerScene"
} finally {
    if (Test-Path $TargetDir) {
        Remove-Item -Recurse -Force $TargetDir
    }
}
