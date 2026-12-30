$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$DistDir = Join-Path $RepoRoot "dist"

Set-Location -LiteralPath $RepoRoot

function Invoke-Checked {
    param(
        [Parameter(Mandatory = $true)][string]$Exe,
        [string[]]$Arguments = @()
    )
    & $Exe @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "Command failed (exit code $LASTEXITCODE): $Exe $($Arguments -join ' ')"
    }
}

if (-not (Get-Command "cargo" -ErrorAction SilentlyContinue)) {
    throw "Rust (cargo) was not found. Install it from https://rustup.rs/"
}

Write-Host "Building HymnOS release executable..." -ForegroundColor Cyan
Invoke-Checked -Exe "cargo" -Arguments @("build", "--release", "--locked")

$ExePath = Join-Path $RepoRoot "target\release\hymnos.exe"
if (-not (Test-Path -LiteralPath $ExePath)) {
    throw "Expected release executable was not found at $ExePath"
}

New-Item -ItemType Directory -Path $DistDir -Force | Out-Null
$DistExe = Join-Path $DistDir "HymnOS.exe"
Copy-Item -LiteralPath $ExePath -Destination $DistExe -Force
Write-Host "Standalone executable ready: $DistExe" -ForegroundColor Green

if (Get-Command "cargo-wix" -ErrorAction SilentlyContinue) {
    Write-Host "Building MSI installer with cargo-wix..." -ForegroundColor Cyan
    Invoke-Checked -Exe "cargo" -Arguments @("wix", "--nocapture", "--output", $DistDir)
    $Msi = Get-ChildItem -LiteralPath $DistDir -Filter "*.msi" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if ($Msi) {
        Write-Host "Installer build complete: $($Msi.FullName)" -ForegroundColor Green
    }
} else {
    Write-Host "Note: cargo-wix is not installed; skipped MSI generation." -ForegroundColor Yellow
    Write-Host "To build an MSI installer, install WiX Toolset and run: cargo install cargo-wix" -ForegroundColor Cyan
}
