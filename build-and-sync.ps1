param(
    [ValidateSet("debug", "release")]
    [string]$Profile = "release"
)

$ErrorActionPreference = "Stop"

$projectRoot = Split-Path -Parent $PSCommandPath
$cliRoot = Join-Path $projectRoot "cli"
$skillScripts = Join-Path $projectRoot "msa-analysis\scripts"
$targetDir = if ($Profile -eq "release") { "release" } else { "debug" }
$source = Join-Path $cliRoot "target\$targetDir\msa-analysis-cli.exe"
$destination = Join-Path $skillScripts "msa-analysis-cli.exe"

Push-Location $cliRoot
try {
    if ($Profile -eq "release") {
        & "$env:USERPROFILE\.cargo\bin\cargo.exe" build --release
    } else {
        & "$env:USERPROFILE\.cargo\bin\cargo.exe" build
    }
}
finally {
    Pop-Location
}

if (-not (Test-Path $source)) {
    throw "Built binary not found: $source"
}

Copy-Item -Path $source -Destination $destination -Force
Write-Host "Synced Windows binary to $destination"
