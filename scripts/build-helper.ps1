param(
    [string]$PythonExe = "python"
)

$ErrorActionPreference = "Stop"

function Assert-WithinWorkspace {
    param(
        [Parameter(Mandatory = $true)]
        [string]$WorkspaceRoot,
        [Parameter(Mandatory = $true)]
        [string]$CandidatePath
    )

    $workspace = [System.IO.Path]::GetFullPath($WorkspaceRoot)
    $candidate = [System.IO.Path]::GetFullPath($CandidatePath)
    if (-not $candidate.StartsWith($workspace, [System.StringComparison]::OrdinalIgnoreCase)) {
        throw "Refusing to modify path outside workspace: $candidate"
    }
}

$repoRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$tauriRoot = Join-Path $repoRoot "src-tauri"
$scriptRoot = Join-Path $tauriRoot "scripts"
$specPath = Join-Path $scriptRoot "export_controller.spec"
$bundledRoot = Join-Path $tauriRoot "bundled"
$bundlePath = Join-Path $bundledRoot "export_controller"
$workPath = Join-Path $scriptRoot "build"

Assert-WithinWorkspace -WorkspaceRoot $repoRoot -CandidatePath $bundledRoot
Assert-WithinWorkspace -WorkspaceRoot $repoRoot -CandidatePath $bundlePath
Assert-WithinWorkspace -WorkspaceRoot $repoRoot -CandidatePath $workPath

try {
    & $PythonExe -m PyInstaller --version *> $null
} catch {
    throw "PyInstaller was not found for '$PythonExe'. Install it with: $PythonExe -m pip install pyinstaller"
}

if (-not (Test-Path -LiteralPath $specPath)) {
    throw "Missing spec file: $specPath"
}

if (Test-Path -LiteralPath $bundlePath) {
    Remove-Item -LiteralPath $bundlePath -Recurse -Force
}

if (Test-Path -LiteralPath $workPath) {
    Remove-Item -LiteralPath $workPath -Recurse -Force
}

New-Item -ItemType Directory -Path $bundledRoot -Force | Out-Null
New-Item -ItemType Directory -Path $workPath -Force | Out-Null

Push-Location $scriptRoot
try {
    & $PythonExe -m PyInstaller `
        --noconfirm `
        --clean `
        --distpath $bundledRoot `
        --workpath $workPath `
        $specPath

    if ($LASTEXITCODE -ne 0) {
        throw "PyInstaller exited with code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

$helperExe = Join-Path $bundlePath "export_controller.exe"
if (-not (Test-Path -LiteralPath $helperExe)) {
    throw "Build finished but helper executable was not created: $helperExe"
}

Write-Host "Helper bundle ready:" -ForegroundColor Green
Write-Host "  $bundlePath"
