<#
.SYNOPSIS
    Automated build and DLL deployment script for Fluorescent Game.
.DESCRIPTION
    Compiles the native Rust library (fluorite_core) into a Windows dynamic library (.dll),
    verifies compilation output, and deploys fluorite_core.dll to all required Flutter
    runner directories and package locations for seamless execution.
.PARAMETER Configuration
    Build configuration: "Release" (default) or "Debug".
.PARAMETER RunTests
    When specified, executes cargo unit and subsystem tests prior to building the DLL.
.PARAMETER Clean
    When specified, runs 'cargo clean' and removes stale DLL copies before building.
.PARAMETER SkipRust
    When specified, skips cargo compilation and only deploys/verifies the existing DLL.
.PARAMETER RunFlutter
    When specified, automatically launches the Flutter desktop application via 'flutter run -d windows'.
.PARAMETER VerifyOnly
    When specified, skips compilation and file copying, and validates existing deployed DLLs.
.EXAMPLE
    .\scripts\build.ps1
    Builds fluorite_core in Release configuration and deploys to Flutter targets.
.EXAMPLE
    .\scripts\build.ps1 -Configuration Debug -RunTests
    Runs cargo test, then builds and deploys Debug fluorite_core.dll.
.EXAMPLE
    .\scripts\build.ps1 -Clean -Configuration Release -RunFlutter
    Performs clean build in Release mode and immediately runs the Flutter desktop app.
#>

[CmdletBinding()]
param(
    [ValidateSet("Release", "Debug", "release", "debug")]
    [string]$Configuration = "Release",

    [switch]$RunTests,

    [switch]$Clean,

    [switch]$SkipRust,

    [switch]$RunFlutter,

    [switch]$VerifyOnly
)

$ErrorActionPreference = "Stop"

function Write-Step {
    param([string]$Message)
    Write-Host "`n=== $Message ===" -ForegroundColor Cyan
}

function Write-Success {
    param([string]$Message)
    Write-Host "  [OK] $Message" -ForegroundColor Green
}

function Write-WarningMsg {
    param([string]$Message)
    Write-Host "  [WARN] $Message" -ForegroundColor Yellow
}

function Write-Failure {
    param([string]$Message)
    Write-Host "  [FAIL] $Message" -ForegroundColor Red
}

try {
    # ---------------------------------------------------------
    # 1. Path Resolution
    # ---------------------------------------------------------
    $ScriptDir = if ($PSScriptRoot) { $PSScriptRoot } else { Split-Path -Parent $MyInvocation.MyCommand.Path }
    $ProjectRoot = (Resolve-Path (Join-Path $ScriptDir "..")).Path
    $RustDir = Join-Path $ProjectRoot "fluorite_core"
    $ManifestPath = Join-Path $RustDir "Cargo.toml"
    $FlutterDir = Join-Path $ProjectRoot "fluorescent\packages\game_ui"
    $AssetsDir = Join-Path $ProjectRoot "assets\models"

    $NormalizedConfig = if ($Configuration.ToLower() -eq "release") { "release" } else { "debug" }
    $TargetDir = Join-Path $RustDir "target\$NormalizedConfig"
    $DllSource = Join-Path $TargetDir "fluorite_core.dll"
    $PdbSource = Join-Path $TargetDir "fluorite_core.pdb"

    $Destinations = @(
        (Join-Path $FlutterDir "build\windows\x64\runner\Debug"),
        (Join-Path $FlutterDir "build\windows\x64\runner\Release"),
        $FlutterDir
    )

    Write-Host "Fluorescent Build Automation Pipeline" -ForegroundColor Magenta
    Write-Host "Project Root : $ProjectRoot"
    Write-Host "Configuration: $Configuration"

    # ---------------------------------------------------------
    # 2. Toolchain Preflight Verification
    # ---------------------------------------------------------
    Write-Step "1. Toolchain Preflight Checks"
    
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "Cargo is not found on PATH. Please ensure the Rust toolchain (stable-x86_64-pc-windows-msvc) is installed and available."
    }
    $cargoVersion = (& cargo --version) -join " "
    Write-Success "Found Rust Toolchain: $cargoVersion"

    if ($RunFlutter) {
        if (-not (Get-Command flutter -ErrorAction SilentlyContinue)) {
            throw "Flutter is not found on PATH. Required when -RunFlutter is specified."
        }
        $flutterVersion = (& flutter --version | Select-Object -First 1)
        Write-Success "Found Flutter SDK: $flutterVersion"
    }

    if (-not (Test-Path $ManifestPath)) {
        throw "Rust Cargo.toml manifest not found at: $ManifestPath"
    }

    # ---------------------------------------------------------
    # 3. Clean Step (Optional)
    # ---------------------------------------------------------
    if ($Clean) {
        Write-Step "2. Cleaning Target Directories (-Clean specified)"
        Write-Host "Executing 'cargo clean' on fluorite_core..." -ForegroundColor Gray
        & cargo clean --manifest-path $ManifestPath
        if ($LASTEXITCODE -ne 0) {
            throw "cargo clean failed with exit code $LASTEXITCODE."
        }
        Write-Success "Cleaned fluorite_core/target/"

        foreach ($dest in $Destinations) {
            $destDll = Join-Path $dest "fluorite_core.dll"
            if (Test-Path $destDll) {
                Remove-Item $destDll -Force -ErrorAction SilentlyContinue
                Write-Host "Removed stale DLL: $destDll" -ForegroundColor Gray
            }
        }
    }

    # ---------------------------------------------------------
    # 4. Pre-Build Tests (Optional)
    # ---------------------------------------------------------
    if ($RunTests) {
        Write-Step "3. Running Rust Unit & Subsystem Tests (-RunTests specified)"
        Write-Host "Executing: cargo test --manifest-path $ManifestPath" -ForegroundColor Gray
        & cargo test --manifest-path $ManifestPath
        if ($LASTEXITCODE -ne 0) {
            throw "cargo test failed with exit code $LASTEXITCODE. Fix test failures before building DLL."
        }
        Write-Success "All Rust tests passed successfully."
    }

    # ---------------------------------------------------------
    # 5. Rust Engine Compilation
    # ---------------------------------------------------------
    if (-not $SkipRust -and -not $VerifyOnly) {
        Write-Step "4. Compiling Rust Native Engine ($Configuration)"
        
        $cargoArgs = @("build", "--manifest-path", $ManifestPath)
        if ($NormalizedConfig -eq "release") {
            $cargoArgs += "--release"
        }

        Write-Host "Executing: cargo $($cargoArgs -join ' ')" -ForegroundColor Gray
        & cargo @cargoArgs
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE."
        }
        Write-Success "Cargo build completed successfully."
    } elseif ($SkipRust) {
        Write-Step "4. Skipping Rust Compilation (-SkipRust specified)"
    }

    # ---------------------------------------------------------
    # 6. Output Artifact Verification
    # ---------------------------------------------------------
    Write-Step "5. Verifying Native Library Artifact"
    if (-not (Test-Path $DllSource)) {
        Write-Failure "fluorite_core.dll was NOT found at: $DllSource"
        Write-Host ""
        Write-Host "TROUBLESHOOTING GUIDE:" -ForegroundColor Yellow
        Write-Host "1. Check '$ManifestPath' to ensure it contains a [lib] declaration with cdylib:" -ForegroundColor Yellow
        Write-Host "   [lib]" -ForegroundColor Yellow
        Write-Host "   name = `"fluorite_core`"" -ForegroundColor Yellow
        Write-Host "   crate-type = [`"cdylib`", `"rlib`"]" -ForegroundColor Yellow
        Write-Host "2. By default, Cargo only builds an rlib unless crate-type is set to cdylib." -ForegroundColor Yellow
        Write-Host "3. Check cargo compilation log above for unresolved symbols or linker failures." -ForegroundColor Yellow
        throw "Native DLL artifact not produced: $DllSource"
    }

    $srcFile = Get-Item $DllSource
    if ($srcFile.Length -eq 0) {
        throw "Produced DLL is empty (0 bytes): $DllSource"
    }
    $srcHash = (Get-FileHash -Path $DllSource -Algorithm SHA256).Hash
    $srcSizeKb = [math]::Round($srcFile.Length / 1KB, 2)
    Write-Success "Found valid DLL: $DllSource ($srcSizeKb KB, SHA256: $($srcHash.Substring(0, 16))...)"

    # ---------------------------------------------------------
    # 7. Deployment to Flutter Targets
    # ---------------------------------------------------------
    if (-not $VerifyOnly) {
        Write-Step "6. Deploying fluorite_core.dll to Flutter Targets"
        
        $hasPdb = Test-Path $PdbSource
        if ($hasPdb) {
            Write-Host "PDB symbols found: $PdbSource (will be deployed for debugging)" -ForegroundColor Gray
        }

        foreach ($dest in $Destinations) {
            if (-not (Test-Path $dest)) {
                Write-Host "Creating directory: $dest" -ForegroundColor Gray
                New-Item -ItemType Directory -Path $dest -Force | Out-Null
            }

            $targetDll = Join-Path $dest "fluorite_core.dll"
            try {
                Copy-Item -Path $DllSource -Destination $targetDll -Force -ErrorAction Stop
                Write-Success "Deployed DLL -> $targetDll"
            } catch [System.IO.IOException] {
                Write-Failure "File copy locked at: $targetDll"
                Write-Host "CAUSE: The file is currently locked by a running process (e.g. game_ui.exe or VS Code)." -ForegroundColor Yellow
                Write-Host "SOLUTION: Close running Flutter/game_ui processes and rerun this script." -ForegroundColor Yellow
                throw $_
            }

            # Optional companion PDB copy
            if ($hasPdb) {
                $targetPdb = Join-Path $dest "fluorite_core.pdb"
                try {
                    Copy-Item -Path $PdbSource -Destination $targetPdb -Force -ErrorAction SilentlyContinue
                } catch {
                    # Non-fatal
                }
            }
        }
    }

    # ---------------------------------------------------------
    # 8. Post-Deployment Integrity Verification
    # ---------------------------------------------------------
    Write-Step "7. Validating Deployment Integrity"
    $verificationResults = @()

    foreach ($dest in $Destinations) {
        $targetDll = Join-Path $dest "fluorite_core.dll"
        $exists = Test-Path $targetDll
        $status = "FAILED"
        $size = 0
        $hashPrefix = "N/A"

        if ($exists) {
            $destItem = Get-Item $targetDll
            $size = $destItem.Length
            $destHash = (Get-FileHash -Path $targetDll -Algorithm SHA256).Hash
            $hashPrefix = "$($destHash.Substring(0, 12))..."

            if ($size -eq $srcFile.Length -and $destHash -eq $srcHash) {
                $status = "VERIFIED"
            } else {
                $status = "HASH_MISMATCH"
            }
        }

        $verificationResults += [PSCustomObject]@{
            "Destination Directory" = $dest.Replace($ProjectRoot, ".")
            "File Exists"          = $exists
            "Size (KB)"            = [math]::Round($size / 1KB, 2)
            "SHA256"               = $hashPrefix
            "Status"               = $status
        }
    }

    $verificationResults | Format-Table -AutoSize | Out-String | Write-Host

    $failedCount = ($verificationResults | Where-Object { $_.Status -ne "VERIFIED" }).Count
    if ($failedCount -gt 0) {
        throw "Deployment verification failed: $failedCount destination(s) are invalid or out of sync."
    }
    Write-Success "All 3 target destinations verified identical to source DLL."

    # ---------------------------------------------------------
    # 9. 3D Model Asset Verification
    # ---------------------------------------------------------
    Write-Step "8. 3D glTF Model Assets Inspection"
    $sampleModel = Join-Path $AssetsDir "CorPrince.glb"
    if (Test-Path $sampleModel) {
        $modelItem = Get-Item $sampleModel
        $modelSizeKb = [math]::Round($modelItem.Length / 1KB, 2)
        Write-Success "Verified primary 3D model asset: CorPrince.glb ($modelSizeKb KB)"
    } else {
        Write-WarningMsg "Primary demo model 'CorPrince.glb' not found in $AssetsDir. Ensure 3D assets are converted."
    }

    # ---------------------------------------------------------
    # 10. Optional Flutter Windows Launch
    # ---------------------------------------------------------
    if ($RunFlutter) {
        Write-Step "9. Launching Flutter Application (-RunFlutter specified)"
        Write-Host "Navigating to: $FlutterDir" -ForegroundColor Gray
        Push-Location $FlutterDir
        try {
            Write-Host "Executing: flutter run -d windows" -ForegroundColor Yellow
            flutter run -d windows
        } finally {
            Pop-Location
        }
    } else {
        Write-Host "`nBuild and Deployment Completed Successfully!" -ForegroundColor Green
        Write-Host "To run the game:" -ForegroundColor White
        Write-Host "  cd fluorescent\packages\game_ui" -ForegroundColor Gray
        Write-Host "  flutter run -d windows" -ForegroundColor Gray
    }

    exit 0

} catch {
    Write-Host "`nPipeline Error: $_" -ForegroundColor Red
    exit 1
}
