$ErrorActionPreference = "Stop"

$RepoRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$VenvDir = Join-Path $RepoRoot ".venv-build"
$VenvPython = Join-Path $VenvDir "Scripts\python.exe"
$DistDir = Join-Path $RepoRoot "dist"
$BuildDir = Join-Path $RepoRoot "build"
$RequirementsBuild = Join-Path $RepoRoot "requirements-build.txt"

Set-Location -LiteralPath $RepoRoot

function Get-PythonCommand {
    if (Get-Command "py" -ErrorAction SilentlyContinue) {
        return @{ Exe = "py"; Args = @("-3") }
    }
    if (Get-Command "python" -ErrorAction SilentlyContinue) {
        return @{ Exe = "python"; Args = @() }
    }
    throw "Python was not found. Install Python 3.12+ from https://www.python.org/downloads/"
}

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

Write-Host "Cleaning previous build outputs..." -ForegroundColor Yellow
Remove-Item -LiteralPath $BuildDir -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $DistDir -Recurse -Force -ErrorAction SilentlyContinue

$Py = Get-PythonCommand

Write-Host "Setting up build environment..." -ForegroundColor Cyan
if (-not (Test-Path -LiteralPath $VenvPython)) {
    Invoke-Checked -Exe $Py.Exe -Arguments ($Py.Args + @("-m", "venv", $VenvDir))
}

Invoke-Checked -Exe $VenvPython -Arguments @("-m", "pip", "install", "-r", $RequirementsBuild)

Write-Host "Regenerating the large gospel icon from resources/gospel.png..." -ForegroundColor Cyan
Invoke-Checked -Exe $VenvPython -Arguments @((Join-Path $RepoRoot "make_gospel_icon.py"))
if (-not (Test-Path -LiteralPath (Join-Path $RepoRoot "resources\gospel.ico"))) {
    throw "Failed to generate resources/gospel.ico"
}

Write-Host "Building MSI installer with cx_Freeze..." -ForegroundColor Cyan
Invoke-Checked -Exe $VenvPython -Arguments @((Join-Path $RepoRoot "setup.py"), "bdist_msi")

$Msi = Get-ChildItem -LiteralPath $DistDir -Filter "*.msi" -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
if (-not $Msi) {
    throw "Built installer HymnOS*.msi was not found under dist/"
}

Write-Host "Installer build complete: $($Msi.FullName)" -ForegroundColor Green
Write-Host "Run the MSI to install HymnOS and create the desktop shortcut." -ForegroundColor Cyan
