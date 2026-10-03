<#
.SYNOPSIS
    Convenience wrapper delegating all parameters to scripts/build.ps1.
#>
param()

$ScriptPath = Join-Path $PSScriptRoot "scripts\build.ps1"
if (-not (Test-Path $ScriptPath)) {
    Write-Error "Build script not found at '$ScriptPath'."
    exit 1
}

& $ScriptPath @args
exit $LASTEXITCODE
