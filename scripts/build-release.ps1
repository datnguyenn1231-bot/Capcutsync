param(
    [string]$PythonExe = "python",
    [string]$NpmCmd = "npm"
)

$ErrorActionPreference = "Stop"

$repoRoot = [System.IO.Path]::GetFullPath((Join-Path $PSScriptRoot ".."))
$helperScript = Join-Path $PSScriptRoot "build-helper.ps1"

if (-not (Test-Path -LiteralPath $helperScript)) {
    throw "Missing helper build script: $helperScript"
}

& $helperScript -PythonExe $PythonExe

Push-Location $repoRoot
try {
    & $NpmCmd "run" "tauri" "--" "build"
    if ($LASTEXITCODE -ne 0) {
        throw "tauri build exited with code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}
