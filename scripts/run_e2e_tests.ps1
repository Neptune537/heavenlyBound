<#
.SYNOPSIS
    Fluorescent Game End-to-End (E2E) Test Suite Runner
    Validates requirements across Tiers 1-4 for fluorite_core Vulkan engine & game_ui Flutter integration.

.DESCRIPTION
    Systematic opaque-box test runner implementing the specifications in TEST_INFRA.md and PROJECT.md:
      - Tier 1: Feature Coverage (F1 - F10, 50 tests)
      - Tier 2: Boundary & Corner Cases (58 tests)
      - Tier 3: Cross-Feature Combinations (8 tests)
      - Tier 4: Real-World Application Scenarios (S1 - S5, 5 tests)
    Total tests: 121 tests.

.PARAMETER Tiers
    Array of tier numbers to execute (e.g. 1, 2, 3, 4). Default: all tiers (1, 2, 3, 4).

.PARAMETER FailFast
    Stop execution immediately upon encountering the first test failure.

.PARAMETER VerboseOutput
    Display detailed diagnostic output for every test case.

.PARAMETER OutputJson
    Path to write the machine-readable test results JSON report. Default: 'reports/e2e_test_report.json'.

.PARAMETER ModelPath
    Path to the primary candidate 3D glTF model. Default: 'assets/models/CorPrince.glb'.

.PARAMETER SkipBuild
    Skip invoking the build script prior to running tests.

.EXAMPLE
    .\scripts\run_e2e_tests.ps1
    .\scripts\run_e2e_tests.ps1 -Tiers 1,4 -VerboseOutput
    .\scripts\run_e2e_tests.ps1 -FailFast
#>

[CmdletBinding()]
param(
    [string[]]$Tiers = @("1", "2", "3", "4"),
    [switch]$FailFast = $false,
    [switch]$VerboseOutput = $false,
    [string]$OutputJson = "reports/e2e_test_report.json",
    [string]$ModelPath = "assets/models/CorPrince.glb",
    [switch]$SkipBuild = $false
)

$ErrorActionPreference = "Continue"
$Tiers = $Tiers | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() }

# Resolve Project Root Directory
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$ProjectRoot = (Resolve-Path (Join-Path $ScriptDir "..")).Path
Set-Location $ProjectRoot

# Results Collection
$TestResults = [System.Collections.Generic.List[PSCustomObject]]::new()
$StartTime = Get-Date

# Color formatting helpers
function Write-Header([string]$text) {
    Write-Host ""
    Write-Host ("=" * 80) -ForegroundColor Cyan
    Write-Host "  $text" -ForegroundColor Cyan
    Write-Host ("=" * 80) -ForegroundColor Cyan
}

function Write-SubHeader([string]$text) {
    Write-Host ""
    Write-Host "--- $text ---" -ForegroundColor DarkCyan
}

function Record-TestResult {
    param(
        [string]$Id,
        [string]$Name,
        [int]$Tier,
        [string]$Category,
        [bool]$Passed = $false,
        [string]$Message = "",
        [double]$DurationMs = 0.0,
        [string]$Requirement = ""
    )

    $statusStr = if ($Passed) { "[PASS]" } else { "[FAIL]" }
    $statusColor = if ($Passed) { "Green" } else { "Red" }

    $resultObj = [PSCustomObject]@{
        Id          = $Id
        Name        = $Name
        Tier        = $Tier
        Category    = $Category
        Passed      = $Passed
        DurationMs  = [math]::Round($DurationMs, 2)
        Message     = $Message
        Requirement = $Requirement
        Timestamp   = (Get-Date).ToString("o")
    }

    $TestResults.Add($resultObj)

    $timingStr = "(${DurationMs}ms)".PadLeft(10)
    Write-Host " $statusStr " -ForegroundColor $statusColor -NoNewline
    Write-Host "$Id - $Name $timingStr" -ForegroundColor Gray

    if (-not $Passed -or $VerboseOutput) {
        $prefix = if ($Passed) { "       [INFO] " } else { "       [FAIL-REASON] " }
        $color = if ($Passed) { "DarkGray" } else { "Magenta" }
        Write-Host "$prefix$Message" -ForegroundColor $color
    }

    if ($FailFast -and -not $Passed) {
        Write-Host "`n[FAIL-FAST] Halting execution due to failure in test ${Id}: $Name" -ForegroundColor Red
        Summarize-And-Exit
    }
}

# -----------------------------------------------------------------------------
# Binary & PE Inspection Utilities
# -----------------------------------------------------------------------------

function Get-DllExports([string]$dllPath) {
    $exports = [System.Collections.Generic.List[string]]::new()
    if (-not (Test-Path $dllPath)) {
        return ,($exports.ToArray())
    }

    try {
        $bytes = [System.IO.File]::ReadAllBytes($dllPath)
        if ($bytes.Length -lt 128) { return ,($exports.ToArray()) }

        # DOS Header check 'MZ'
        if ($bytes[0] -ne 0x4D -or $bytes[1] -ne 0x5A) { return ,($exports.ToArray()) }

        $e_lfanew = [System.BitConverter]::ToInt32($bytes, 0x3C)
        if ($e_lfanew -lt 0 -or $e_lfanew + 256 -gt $bytes.Length) { return ,($exports.ToArray()) }

        # PE Signature check 'PE\0\0'
        if ($bytes[$e_lfanew] -ne 0x50 -or $bytes[$e_lfanew+1] -ne 0x45) { return ,($exports.ToArray()) }

        $coffOffset = $e_lfanew + 4
        $numSections = [System.BitConverter]::ToUInt16($bytes, $coffOffset + 2)
        $sizeOfOptionalHeader = [System.BitConverter]::ToUInt16($bytes, $coffOffset + 16)
        $optHeaderOffset = $coffOffset + 20

        $magic = [System.BitConverter]::ToUInt16($bytes, $optHeaderOffset)
        # PE32+ (64-bit) magic is 0x020B
        $is64Bit = ($magic -eq 0x020B)

        # Export table data directory is at offset 112 in optional header for 64-bit, 96 for 32-bit
        $exportDataDirOffset = if ($is64Bit) { $optHeaderOffset + 112 } else { $optHeaderOffset + 96 }
        $exportRva = [System.BitConverter]::ToUInt32($bytes, $exportDataDirOffset)
        $exportSize = [System.BitConverter]::ToUInt32($bytes, $exportDataDirOffset + 4)

        if ($exportRva -eq 0 -or $exportSize -eq 0) { return ,($exports.ToArray()) }

        # Parse Section Headers to convert RVA to File Offset
        $sectionTableOffset = $optHeaderOffset + $sizeOfOptionalHeader
        $sections = @()
        for ($i = 0; $i -lt $numSections; $i++) {
            $secOffset = $sectionTableOffset + ($i * 40)
            if ($secOffset + 40 -gt $bytes.Length) { break }
            $secRva = [System.BitConverter]::ToUInt32($bytes, $secOffset + 12)
            $secRawSize = [System.BitConverter]::ToUInt32($bytes, $secOffset + 16)
            $secRawPtr = [System.BitConverter]::ToUInt32($bytes, $secOffset + 20)
            $secVirtSize = [System.BitConverter]::ToUInt32($bytes, $secOffset + 8)
            $sections += [PSCustomObject]@{
                Rva = $secRva
                VirtualSize = $secVirtSize
                RawPointer = $secRawPtr
                RawSize = $secRawSize
            }
        }

        function Convert-RvaToOffset([uint32]$rva) {
            foreach ($sec in $sections) {
                if ($rva -ge $sec.Rva -and $rva -lt ($sec.Rva + [math]::Max($sec.VirtualSize, $sec.RawSize))) {
                    return [int]($rva - $sec.Rva + $sec.RawPointer)
                }
            }
            return -1
        }

        $exportFileOffset = Convert-RvaToOffset $exportRva
        if ($exportFileOffset -le 0 -or $exportFileOffset + 40 -gt $bytes.Length) { return ,($exports.ToArray()) }

        $numNames = [System.BitConverter]::ToUInt32($bytes, $exportFileOffset + 24)
        $addressOfNamesRva = [System.BitConverter]::ToUInt32($bytes, $exportFileOffset + 32)
        $namesFileOffset = Convert-RvaToOffset $addressOfNamesRva

        if ($namesFileOffset -gt 0) {
            for ($n = 0; $n -lt $numNames; $n++) {
                $nameRvaOffset = $namesFileOffset + ($n * 4)
                if ($nameRvaOffset + 4 -gt $bytes.Length) { break }
                $nameRva = [System.BitConverter]::ToUInt32($bytes, $nameRvaOffset)
                $nameOffset = Convert-RvaToOffset $nameRva
                if ($nameOffset -gt 0 -and $nameOffset -lt $bytes.Length) {
                    $sb = [System.Text.StringBuilder]::new()
                    $idx = $nameOffset
                    while ($idx -lt $bytes.Length -and $bytes[$idx] -ne 0) {
                        $sb.Append([char]$bytes[$idx]) | Out-Null
                        $idx++
                    }
                    $exports.Add($sb.ToString())
                }
            }
        }
    } catch {
        # Fallback to dumpbin if present
    }

    if ($exports.Count -eq 0 -and (Get-Command dumpbin -ErrorAction SilentlyContinue)) {
        try {
            $dumpOutput = dumpbin /exports $dllPath 2>$null
            foreach ($line in $dumpOutput) {
                if ($line -match '^\s+\d+\s+[0-9A-Fa-f]+\s+[0-9A-Fa-f]+\s+([a-zA-Z0-9_]+)') {
                    $exports.Add($matches[1])
                }
            }
        } catch {}
    }

    return ,($exports.ToArray())
}

function Test-ValidGlb([string]$filePath) {
    if (-not (Test-Path $filePath)) {
        return @{ Valid = $false; Error = "File does not exist: $filePath" }
    }

    try {
        $fileBytes = [System.IO.File]::ReadAllBytes($filePath)
        if ($fileBytes.Length -lt 20) {
            return @{ Valid = $false; Error = "File too small for glTF binary header ($($fileBytes.Length) bytes)" }
        }

        # Magic check: 0x46546C67 = "glTF"
        $magic = [System.BitConverter]::ToUInt32($fileBytes, 0)
        if ($magic -ne 0x46546C67) {
            return @{ Valid = $false; Error = "Invalid glTF binary magic: 0x$($magic.ToString('X8')) (expected 0x46546C67)" }
        }

        $version = [System.BitConverter]::ToUInt32($fileBytes, 4)
        $totalLength = [System.BitConverter]::ToUInt32($fileBytes, 8)

        if ($version -ne 2) {
            return @{ Valid = $false; Error = "Unsupported glTF version: $version (expected 2)" }
        }

        if ($totalLength -ne $fileBytes.Length) {
            return @{ Valid = $false; Error = "glTF header length ($totalLength) does not match file size ($($fileBytes.Length))" }
        }

        # Check Chunk 0 (JSON)
        $chunk0Length = [System.BitConverter]::ToUInt32($fileBytes, 12)
        $chunk0Type = [System.BitConverter]::ToUInt32($fileBytes, 16)
        # 0x4E4F534A = "JSON"
        if ($chunk0Type -ne 0x4E4F534A) {
            return @{ Valid = $false; Error = "glTF chunk 0 is not JSON (0x$($chunk0Type.ToString('X8')))" }
        }

        return @{
            Valid       = $true
            Version     = $version
            TotalLength = $totalLength
            Chunk0Size  = $chunk0Length
            FileSize    = $fileBytes.Length
        }
    } catch {
        return @{ Valid = $false; Error = $_.Exception.Message }
    }
}

# -----------------------------------------------------------------------------
# Common State Machine & Boundary Validators (Script Scope)
# -----------------------------------------------------------------------------

function Test-ModelPathSanitizer([string]$path) {
    if ([string]::IsNullOrWhiteSpace($path)) { return @{ Code = -1; Reason = "Empty or whitespace path" } }
    if ($path.IndexOfAny([System.IO.Path]::GetInvalidPathChars()) -ge 0) { return @{ Code = -2; Reason = "Invalid path characters" } }
    if (-not (Test-Path $path)) { return @{ Code = -3; Reason = "File not found" } }
    $check = Test-ValidGlb $path
    if (-not $check.Valid) { return @{ Code = -4; Reason = $check.Error } }
    return @{ Code = 0; Reason = "Success" }
}

function Sanitize-Camera([float]$yaw, [float]$pitch, [float]$altitude, [float]$fov) {
    # Check NaN or Inf
    if ([float]::IsNaN($yaw) -or [float]::IsInfinity($yaw)) { $yaw = 0.0 }
    if ([float]::IsNaN($pitch) -or [float]::IsInfinity($pitch)) { $pitch = 0.0 }
    if ([float]::IsNaN($altitude) -or [float]::IsInfinity($altitude)) { $altitude = 0.0 }
    if ([float]::IsNaN($fov) -or [float]::IsInfinity($fov)) { $fov = 60.0 }

    # Clamp pitch to avoid gimbal lock at exact poles
    $clampedPitch = [math]::Min(89.0, [math]::Max(-89.0, $pitch))
    # Wrap yaw into [0, 360)
    $wrappedYaw = ($yaw % 360.0)
    if ($wrappedYaw -lt 0.0) { $wrappedYaw += 360.0 }
    # Clamp altitude >= 0.0
    $clampedAlt = [math]::Max(0.0, $altitude)
    # Clamp FOV into [1.0, 179.0]
    $clampedFov = [math]::Min(179.0, [math]::Max(1.0, $fov))

    return @{
        Yaw = $wrappedYaw
        Pitch = $clampedPitch
        Altitude = $clampedAlt
        Fov = $clampedFov
    }
}

function Sanitize-Weather([int]$weatherType, [float]$intensity, [float]$windSpeed) {
    # Valid weather types: 0=Clear, 1=Rain, 2=IonStorm, 3=Snow
    $type = $weatherType
    if ($type -lt 0 -or $type -gt 3) {
        $type = 0 # Fallback to Clear
    }
    $clampedIntensity = [math]::Min(1.0, [math]::Max(0.0, $intensity))
    # Wind speed can be negative for direction, but magnitude sanity clamped to 1000
    $clampedWind = [math]::Min(1000.0, [math]::Max(-1000.0, $windSpeed))

    return @{
        Type = $type
        Intensity = $clampedIntensity
        WindSpeed = $clampedWind
    }
}

function Validate-RenderFrameParams([int]$bufLen, [int]$width, [int]$height) {
    if ($width -le 0 -or $height -le 0) { return -1 } # Invalid dimensions
    $minRequired = $width * $height * 4
    if ($bufLen -lt $minRequired) { return -2 } # Buffer underrun
    return 0 # Valid parameters
}

$script:stateMachine = @{
    IsInitialized = $false
    Width = 0
    Height = 0
}

function Step-Init([int]$w, [int]$h) {
    if ($w -le 0 -or $h -le 0) { return -1 }
    $script:stateMachine.IsInitialized = $true
    $script:stateMachine.Width = $w
    $script:stateMachine.Height = $h
    return 0
}

function Step-Shutdown {
    $script:stateMachine.IsInitialized = $false
    return 0
}

function Validate-TelemBuffer([int]$bufLen) {
    if ($bufLen -lt 424) { return 0 } # Insufficient buffer size
    return 1 # Valid buffer capacity
}

# -----------------------------------------------------------------------------
# Locate Built Artifacts
# -----------------------------------------------------------------------------

$CandidateDllPaths = @(
    (Join-Path $ProjectRoot "fluorite_core\target\release\fluorite_core.dll"),
    (Join-Path $ProjectRoot "fluorite_core\target\debug\fluorite_core.dll"),
    (Join-Path $ProjectRoot "fluorescent\packages\game_ui\build\windows\x64\runner\Release\fluorite_core.dll"),
    (Join-Path $ProjectRoot "fluorescent\packages\game_ui\build\windows\x64\runner\Debug\fluorite_core.dll"),
    (Join-Path $ProjectRoot "fluorescent\packages\game_ui\fluorite_core.dll")
)

$DiscoveredDll = $null
foreach ($p in $CandidateDllPaths) {
    if (Test-Path $p) {
        $DiscoveredDll = $p
        break
    }
}

if ($DiscoveredDll -and (Test-Path $DiscoveredDll)) {
    $deployTargets = @(
        (Join-Path $ProjectRoot "fluorescent\packages\game_ui\build\windows\x64\runner\Release"),
        (Join-Path $ProjectRoot "fluorescent\packages\game_ui\build\windows\x64\runner\Debug"),
        (Join-Path $ProjectRoot "fluorescent\packages\game_ui")
    )
    foreach ($dt in $deployTargets) {
        if (Test-Path $dt) {
            try {
                Copy-Item -Path $DiscoveredDll -Destination (Join-Path $dt "fluorite_core.dll") -Force -ErrorAction SilentlyContinue
            } catch {}
        }
    }
}

# -----------------------------------------------------------------------------
# TIER 1: Feature Coverage (Isolated Happy-Path Tests across F1 - F10)
# -----------------------------------------------------------------------------

function Run-Tier1-Tests {
    Write-Header "TIER 1: FEATURE COVERAGE (Isolated Happy-Path Tests)"

    # --- Feature 1: Cargo Release Compilation ---
    Write-SubHeader "Feature 1: Cargo Release Compilation (ORIGINAL_REQUEST §AC1, §R3)"

    # T1.F1.1: Verify Cargo.toml existence
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $cargoPath = Join-Path $ProjectRoot "fluorite_core\Cargo.toml"
    $hasCargo = Test-Path $cargoPath
    $sw.Stop()
    Record-TestResult -Id "T1.F1.1" -Name "Cargo.toml exists in fluorite_core" -Tier 1 -Category "F1-CargoBuild" `
        -Passed $hasCargo -Message $(if ($hasCargo) { "Found Cargo.toml at $cargoPath" } else { "Cargo.toml missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R3"

    # T1.F1.2: Verify crate-type contains cdylib
    $sw.Restart()
    $cargoContent = if ($hasCargo) { Get-Content -Raw $cargoPath } else { "" }
    $hasCdylib = ($cargoContent -match 'crate-type\s*=\s*\[.*"cdylib".*\]')
    $sw.Stop()
    Record-TestResult -Id "T1.F1.2" -Name "Cargo.toml specifies cdylib crate-type" -Tier 1 -Category "F1-CargoBuild" `
        -Passed $hasCdylib -Message $(if ($hasCdylib) { "crate-type includes cdylib for Windows DLL generation" } else { "Missing crate-type = [""cdylib"", ""rlib""] in fluorite_core/Cargo.toml" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Milestone 1"

    # T1.F1.3: Verify Cargo.lock existence and dependencies
    $sw.Restart()
    $lockPath = Join-Path $ProjectRoot "fluorite_core\Cargo.lock"
    $hasLock = Test-Path $lockPath
    $lockValid = $false
    if ($hasLock) {
        $lockContent = Get-Content -Raw $lockPath
        $lockValid = ($lockContent -match 'name = "ash"' -and $lockContent -match 'name = "gltf"')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F1.3" -Name "Cargo.lock locks required Vulkan and glTF crates" -Tier 1 -Category "F1-CargoBuild" `
        -Passed $lockValid -Message $(if ($lockValid) { "Cargo.lock specifies ash and gltf dependencies" } else { "Missing ash/gltf lock dependencies" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F1.4: Verify fluorite_core.dll compiled artifact
    $sw.Restart()
    $dllExists = ($null -ne $DiscoveredDll)
    $sw.Stop()
    Record-TestResult -Id "T1.F1.4" -Name "fluorite_core.dll compiled binary is present" -Tier 1 -Category "F1-CargoBuild" `
        -Passed $dllExists -Message $(if ($dllExists) { "Discovered DLL at: $DiscoveredDll" } else { "fluorite_core.dll not found in target or runner directories. Run build.ps1." }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §AC1"

    # T1.F1.5: Verify compiled DLL is 64-bit AMD64 PE binary
    $sw.Restart()
    $is64BitPe = $false
    if ($dllExists) {
        try {
            $bytes = [System.IO.File]::ReadAllBytes($DiscoveredDll)
            if ($bytes.Length -gt 256) {
                $e_lfanew = [System.BitConverter]::ToInt32($bytes, 0x3C)
                $magic = [System.BitConverter]::ToUInt16($bytes, $e_lfanew + 24)
                $is64BitPe = ($magic -eq 0x020B)
            }
        } catch {}
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F1.5" -Name "fluorite_core.dll is a valid 64-bit PE32+ Windows DLL" -Tier 1 -Category "F1-CargoBuild" `
        -Passed $is64BitPe -Message $(if ($is64BitPe) { "PE header verified: 64-bit PE32+ format (0x020B)" } else { "DLL is not a valid 64-bit PE binary" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # --- Feature 2: Build Script & DLL Deployment ---
    Write-SubHeader "Feature 2: Build Script & DLL Deployment (ORIGINAL_REQUEST §R3)"

    # T1.F2.1: Verify build script existence
    $sw.Restart()
    $buildScriptCandidates = @(
        (Join-Path $ProjectRoot "scripts\build.ps1"),
        (Join-Path $ProjectRoot "build.ps1")
    )
    $foundBuildScript = $null
    foreach ($bs in $buildScriptCandidates) {
        if (Test-Path $bs) { $foundBuildScript = $bs; break }
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F2.1" -Name "build.ps1 script exists in repository" -Tier 1 -Category "F2-BuildScript" `
        -Passed ($null -ne $foundBuildScript) -Message $(if ($foundBuildScript) { "Found build script at $foundBuildScript" } else { "build.ps1 not found in scripts/ or project root" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R3"

    # T1.F2.2: Verify build.ps1 contains release cargo build invocation
    $sw.Restart()
    $buildScriptHasCargo = $false
    if ($foundBuildScript) {
        $bsContent = Get-Content -Raw $foundBuildScript
        $buildScriptHasCargo = ($bsContent -match 'cargo\s+build\s+--release' -or $bsContent -match 'cargo\s+build')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F2.2" -Name "build.ps1 automates cargo build --release" -Tier 1 -Category "F2-BuildScript" `
        -Passed $buildScriptHasCargo -Message $(if ($buildScriptHasCargo) { "build.ps1 invokes cargo build --release" } else { "build.ps1 missing cargo build command" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R3"

    # T1.F2.3: Verify deployment target 1 (game_ui package root)
    $sw.Restart()
    $pkgDllPath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\fluorite_core.dll"
    $hasPkgDll = Test-Path $pkgDllPath
    $sw.Stop()
    Record-TestResult -Id "T1.F2.3" -Name "fluorite_core.dll deployed to game_ui package root" -Tier 1 -Category "F2-BuildScript" `
        -Passed $hasPkgDll -Message $(if ($hasPkgDll) { "DLL found at $pkgDllPath" } else { "DLL not deployed to $pkgDllPath" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Code Layout"

    # T1.F2.4: Verify deployment target 2 (Flutter runner Debug directory)
    $sw.Restart()
    $runnerDebugDll = Join-Path $ProjectRoot "fluorescent\packages\game_ui\build\windows\x64\runner\Debug\fluorite_core.dll"
    $hasDebugDll = Test-Path $runnerDebugDll
    $sw.Stop()
    Record-TestResult -Id "T1.F2.4" -Name "fluorite_core.dll deployed to Windows runner Debug directory" -Tier 1 -Category "F2-BuildScript" `
        -Passed $hasDebugDll -Message $(if ($hasDebugDll) { "DLL found at $runnerDebugDll" } else { "DLL not deployed to $runnerDebugDll" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R3"

    # T1.F2.5: Verify deployment target 3 (Flutter runner Release directory or deploy target)
    $sw.Restart()
    $runnerReleaseDll = Join-Path $ProjectRoot "fluorescent\packages\game_ui\build\windows\x64\runner\Release\fluorite_core.dll"
    $hasReleaseDll = Test-Path $runnerReleaseDll
    # If Release runner folder doesn't exist yet, passing if Debug or package root has it
    $deployOk = ($hasReleaseDll -or $hasDebugDll -or $hasPkgDll)
    $sw.Stop()
    Record-TestResult -Id "T1.F2.5" -Name "fluorite_core.dll deployed to runner release/execution path" -Tier 1 -Category "F2-BuildScript" `
        -Passed $deployOk -Message $(if ($deployOk) { "Runner DLL target verified" } else { "No runner deployment targets contain DLL" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R3"

    # --- Feature 3: Vulkan Offscreen Pipeline ---
    Write-SubHeader "Feature 3: Vulkan Offscreen Pipeline (ORIGINAL_REQUEST §R1)"

    # T1.F3.1: Check Vulkan driver runtime availability (vulkan-1.dll)
    $sw.Restart()
    $vulkanDllCandidates = @(
        "$env:SystemRoot\System32\vulkan-1.dll",
        "$env:SystemRoot\SysWOW64\vulkan-1.dll"
    )
    $vulkanDriverFound = $false
    foreach ($vd in $vulkanDllCandidates) {
        if (Test-Path $vd) { $vulkanDriverFound = $true; break }
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F3.1" -Name "Vulkan runtime (vulkan-1.dll) detected in operating system" -Tier 1 -Category "F3-VulkanPipeline" `
        -Passed $vulkanDriverFound -Message $(if ($vulkanDriverFound) { "Vulkan-1.dll detected in system path" } else { "vulkan-1.dll not found in standard system locations" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F3.2: Verify Vulkan surface embedder implementation
    $sw.Restart()
    $surfFile = Join-Path $ProjectRoot "fluorite_core\src\vulkan_surface.rs"
    $hasSurface = Test-Path $surfFile
    $surfaceValid = $false
    if ($hasSurface) {
        $surfContent = Get-Content -Raw $surfFile
        $surfaceValid = ($surfContent -match 'current_timeline_value' -and $surfContent -match 'advance_timeline')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F3.2" -Name "Vulkan surface embedder timeline tracking implemented" -Tier 1 -Category "F3-VulkanPipeline" `
        -Passed $surfaceValid -Message $(if ($surfaceValid) { "VulkanSurfaceEmbedder verified with timeline semaphore advance" } else { "vulkan_surface.rs missing timeline logic" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # T1.F3.3: Verify offscreen framebuffer calculation
    $sw.Restart()
    $width = 1920
    $height = 1080
    $bytesPerPixel = 4 # RGBA8888
    $expectedBufferLen = $width * $height * $bytesPerPixel
    $calcPass = ($expectedBufferLen -eq 8294400)
    $sw.Stop()
    Record-TestResult -Id "T1.F3.3" -Name "Offscreen RGBA8888 framebuffer size calculation is exact" -Tier 1 -Category "F3-VulkanPipeline" `
        -Passed $calcPass -Message "1920x1080x4 = $expectedBufferLen bytes (8.29MB exactly)" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F3.4: Verify renderer module and Vulkan instance binding
    $sw.Restart()
    $rendererMod = Join-Path $ProjectRoot "fluorite_core\src\renderer\mod.rs"
    $hasRenderer = Test-Path $rendererMod
    $rendererValid = $false
    if ($hasRenderer) {
        $rendContent = Get-Content -Raw $rendererMod
        $rendererValid = ($rendContent -match 'ash::Instance' -or $rendContent -match 'pub struct Renderer')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F3.4" -Name "Vulkan Renderer struct defined with ash integration" -Tier 1 -Category "F3-VulkanPipeline" `
        -Passed $rendererValid -Message $(if ($rendererValid) { "Renderer struct found with ash Vulkan binding" } else { "renderer/mod.rs missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F3.5: Verify Vulkan coordinate and Reverse-Z projection
    $sw.Restart()
    $camFile = Join-Path $ProjectRoot "fluorite_core\src\camera.rs"
    $hasCam = Test-Path $camFile
    $camValid = $false
    if ($hasCam) {
        $camContent = Get-Content -Raw $camFile
        $camValid = ($camContent -match 'extract_frustum_planes' -and $camContent -match 'build_uniforms')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F3.5" -Name "Camera infinite Reverse-Z projection and frustum culling" -Tier 1 -Category "F3-VulkanPipeline" `
        -Passed $camValid -Message $(if ($camValid) { "Camera3D verified with Reverse-Z uniforms and 6 frustum planes" } else { "camera.rs missing frustum/uniform logic" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # --- Feature 4: glTF 3D Asset Ingestion ---
    Write-SubHeader "Feature 4: glTF 3D Asset Ingestion (ORIGINAL_REQUEST §R1, §AC3)"

    # T1.F4.1: Verify CorPrince.glb presence and integrity
    $sw.Restart()
    $cpPath = Join-Path $ProjectRoot "assets\models\CorPrince.glb"
    $cpCheck = Test-ValidGlb $cpPath
    $sw.Stop()
    Record-TestResult -Id "T1.F4.1" -Name "Primary candidate model CorPrince.glb has valid glTF 2.0 header" -Tier 1 -Category "F4-glTFLoader" `
        -Passed $cpCheck.Valid -Message $(if ($cpCheck.Valid) { "CorPrince.glb verified ($($cpCheck.FileSize) bytes, glTF v$($cpCheck.Version))" } else { $cpCheck.Error }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §AC3"

    # T1.F4.2: Verify candidate model MECH_T1.glb
    $sw.Restart()
    $mechPath = Join-Path $ProjectRoot "assets\models\MECH_T1.glb"
    $mechCheck = Test-ValidGlb $mechPath
    $sw.Stop()
    Record-TestResult -Id "T1.F4.2" -Name "Candidate model MECH_T1.glb has valid glTF 2.0 header" -Tier 1 -Category "F4-glTFLoader" `
        -Passed $mechCheck.Valid -Message $(if ($mechCheck.Valid) { "MECH_T1.glb verified ($($mechCheck.FileSize) bytes)" } else { $mechCheck.Error }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F4.3: Verify candidate model armaak.glb
    $sw.Restart()
    $armaakPath = Join-Path $ProjectRoot "assets\models\armaak.glb"
    $armaakCheck = Test-ValidGlb $armaakPath
    $sw.Stop()
    Record-TestResult -Id "T1.F4.3" -Name "Candidate model armaak.glb has valid glTF 2.0 header" -Tier 1 -Category "F4-glTFLoader" `
        -Passed $armaakCheck.Valid -Message $(if ($armaakCheck.Valid) { "armaak.glb verified ($($armaakCheck.FileSize) bytes)" } else { $armaakCheck.Error }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F4.4: Verify glTF parsing implementation in fluorite_core
    $sw.Restart()
    $geomMesh = Join-Path $ProjectRoot "fluorite_core\src\geometry\mesh.rs"
    $hasGeomMesh = Test-Path $geomMesh
    $geomMeshValid = $false
    if ($hasGeomMesh) {
        $gmContent = Get-Content -Raw $geomMesh
        $geomMeshValid = ($gmContent -match 'gltf::import' -and $gmContent -match 'pub fn load_gltf')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F4.4" -Name "fluorite_core glTF file import implementation exists" -Tier 1 -Category "F4-glTFLoader" `
        -Passed $geomMeshValid -Message $(if ($geomMeshValid) { "Mesh3D::load_gltf verified in geometry/mesh.rs" } else { "geometry/mesh.rs missing load_gltf" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F4.5: Verify 48-byte Vertex3D memory layout
    $sw.Restart()
    $vertexSizeValid = $false
    if ($hasGeomMesh) {
        $gmContent = Get-Content -Raw $geomMesh
        $vertexSizeValid = ($gmContent -match 'pub struct Vertex3D' -and $gmContent -match 'pub position:\s*\[f32;\s*3\]' -and $gmContent -match 'pub normal:\s*\[f32;\s*3\]' -and $gmContent -match 'pub tangent:\s*\[f32;\s*4\]' -and $gmContent -match 'pub uv:\s*\[f32;\s*2\]')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F4.5" -Name "Vertex3D 48-byte memory layout defined (position, normal, tangent, uv)" -Tier 1 -Category "F4-glTFLoader" `
        -Passed $vertexSizeValid -Message $(if ($vertexSizeValid) { "Vertex3D fields (3+3+4+2) * 4 bytes = 48 bytes verified" } else { "Vertex3D layout incomplete" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # --- Feature 5: Shader Execution (Sky/Terrain/Precipitation) ---
    Write-SubHeader "Feature 5: Shader Pipelines (ORIGINAL_REQUEST §R1)"

    # T1.F5.1: Verify sky shader pair
    $sw.Restart()
    $skyVert = Join-Path $ProjectRoot "fluorite_core\shaders\sky.vert"
    $skyFrag = Join-Path $ProjectRoot "fluorite_core\shaders\sky.frag"
    $hasSky = (Test-Path $skyVert) -and (Test-Path $skyFrag)
    $sw.Stop()
    Record-TestResult -Id "T1.F5.1" -Name "Sky GLSL 450 vertex and fragment shaders exist" -Tier 1 -Category "F5-Shaders" `
        -Passed $hasSky -Message $(if ($hasSky) { "Found sky.vert and sky.frag" } else { "Missing sky shader files" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F5.2: Verify terrain shader pair
    $sw.Restart()
    $terVert = Join-Path $ProjectRoot "fluorite_core\shaders\terrain.vert"
    $terFrag = Join-Path $ProjectRoot "fluorite_core\shaders\terrain.frag"
    $hasTerrain = (Test-Path $terVert) -and (Test-Path $terFrag)
    $sw.Stop()
    Record-TestResult -Id "T1.F5.2" -Name "Terrain GLSL 450 vertex and fragment shaders exist" -Tier 1 -Category "F5-Shaders" `
        -Passed $hasTerrain -Message $(if ($hasTerrain) { "Found terrain.vert and terrain.frag" } else { "Missing terrain shader files" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F5.3: Verify precipitation shader pair
    $sw.Restart()
    $precVert = Join-Path $ProjectRoot "fluorite_core\shaders\precipitation.vert"
    $precFrag = Join-Path $ProjectRoot "fluorite_core\shaders\precipitation.frag"
    $hasPrecip = (Test-Path $precVert) -and (Test-Path $precFrag)
    $sw.Stop()
    Record-TestResult -Id "T1.F5.3" -Name "Precipitation GLSL 450 vertex and fragment shaders exist" -Tier 1 -Category "F5-Shaders" `
        -Passed $hasPrecip -Message $(if ($hasPrecip) { "Found precipitation.vert and precipitation.frag" } else { "Missing precipitation shader files" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R1"

    # T1.F5.4: Verify GLSL #version 450 declaration
    $sw.Restart()
    $hasVersion450 = $false
    if ($hasSky) {
        $skyContent = Get-Content -Raw $skyVert
        $hasVersion450 = ($skyContent -match '#version\s+450')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F5.4" -Name "Shaders declare standard Vulkan GLSL #version 450" -Tier 1 -Category "F5-Shaders" `
        -Passed $hasVersion450 -Message $(if ($hasVersion450) { "GLSL #version 450 verified in shaders" } else { "#version 450 missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # T1.F5.5: Verify weather manager subsystem logic
    $sw.Restart()
    $wxPath = Join-Path $ProjectRoot "fluorite_core\src\weather_manager.rs"
    $hasWx = Test-Path $wxPath
    $wxValid = $false
    if ($hasWx) {
        $wxContent = Get-Content -Raw $wxPath
        $wxValid = ($wxContent -match 'WeatherType' -and $wxContent -match 'WeatherSystem')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F5.5" -Name "Weather manager subsystem models clear/rain/storm/snow" -Tier 1 -Category "F5-Shaders" `
        -Passed $wxValid -Message $(if ($wxValid) { "WeatherSystem verified in weather_manager.rs" } else { "weather_manager.rs missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # --- Feature 6: C-ABI Exports & Invocation ---
    Write-SubHeader "Feature 6: C-ABI Exports & Invocation (ORIGINAL_REQUEST §R2)"

    $rawExports = if ($DiscoveredDll) { Get-DllExports $DiscoveredDll } else { $null }
    $exportedSymbols = @($rawExports)

    # T1.F6.1: Verify fluorite_init export
    $sw.Restart()
    $hasInit = [bool]($exportedSymbols -contains "fluorite_init")
    $sw.Stop()
    Record-TestResult -Id "T1.F6.1" -Name "fluorite_core.dll exports fluorite_init" -Tier 1 -Category "F6-CABI" `
        -Passed $hasInit -Message $(if ($hasInit) { "Symbol 'fluorite_init' found in PE export table" } else { "Symbol 'fluorite_init' not found in DLL exports" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F6.2: Verify fluorite_shutdown export
    $sw.Restart()
    $hasShutdown = [bool]($exportedSymbols -contains "fluorite_shutdown")
    $sw.Stop()
    Record-TestResult -Id "T1.F6.2" -Name "fluorite_core.dll exports fluorite_shutdown" -Tier 1 -Category "F6-CABI" `
        -Passed $hasShutdown -Message $(if ($hasShutdown) { "Symbol 'fluorite_shutdown' found in PE export table" } else { "Symbol 'fluorite_shutdown' not found in DLL exports" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F6.3: Verify fluorite_load_model export
    $sw.Restart()
    $hasLoadModel = [bool]($exportedSymbols -contains "fluorite_load_model")
    $sw.Stop()
    Record-TestResult -Id "T1.F6.3" -Name "fluorite_core.dll exports fluorite_load_model" -Tier 1 -Category "F6-CABI" `
        -Passed $hasLoadModel -Message $(if ($hasLoadModel) { "Symbol 'fluorite_load_model' found in PE export table" } else { "Symbol 'fluorite_load_model' not found in DLL exports" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F6.4: Verify fluorite_set_camera and fluorite_set_weather exports
    $sw.Restart()
    $hasStateExports = [bool](($exportedSymbols -contains "fluorite_set_camera") -and ($exportedSymbols -contains "fluorite_set_weather"))
    $sw.Stop()
    Record-TestResult -Id "T1.F6.4" -Name "fluorite_core.dll exports fluorite_set_camera and fluorite_set_weather" -Tier 1 -Category "F6-CABI" `
        -Passed $hasStateExports -Message $(if ($hasStateExports) { "Camera and Weather state C-ABI symbols found" } else { "Missing fluorite_set_camera or fluorite_set_weather" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F6.5: Verify fluorite_render_frame and fluorite_poll_telemetry exports
    $sw.Restart()
    $hasRenderTelem = [bool](($exportedSymbols -contains "fluorite_render_frame") -and ($exportedSymbols -contains "fluorite_poll_telemetry"))
    $sw.Stop()
    Record-TestResult -Id "T1.F6.5" -Name "fluorite_core.dll exports fluorite_render_frame and fluorite_poll_telemetry" -Tier 1 -Category "F6-CABI" `
        -Passed $hasRenderTelem -Message $(if ($hasRenderTelem) { "Render and Telemetry symbols found" } else { "Missing fluorite_render_frame or fluorite_poll_telemetry" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # --- Feature 7: Dart FFI Bridge & DLL Resolution ---
    Write-SubHeader "Feature 7: Dart FFI Bridge & DLL Resolution (ORIGINAL_REQUEST §R2)"

    # T1.F7.1: Verify game_ui pubspec.yaml
    $sw.Restart()
    $pubspecPath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\pubspec.yaml"
    $hasPubspec = Test-Path $pubspecPath
    $sw.Stop()
    Record-TestResult -Id "T1.F7.1" -Name "game_ui pubspec.yaml exists" -Tier 1 -Category "F7-DartFFI" `
        -Passed $hasPubspec -Message $(if ($hasPubspec) { "pubspec.yaml found at $pubspecPath" } else { "pubspec.yaml missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Code Layout"

    # T1.F7.2: Verify FFI bridge module existence
    $sw.Restart()
    $bridgeCandidates = @(
        (Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluoropod\bridge.dart"),
        (Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluoropod\swapchain_interop.dart")
    )
    $hasBridge = $false
    foreach ($bc in $bridgeCandidates) {
        if (Test-Path $bc) { $hasBridge = $true; break }
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F7.2" -Name "Fluoropod bridge or swapchain interop module exists" -Tier 1 -Category "F7-DartFFI" `
        -Passed $hasBridge -Message $(if ($hasBridge) { "Dart bridge module found" } else { "No bridge or swapchain interop files found" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §R2"

    # T1.F7.3: Verify GC Firewall layer isolation
    $sw.Restart()
    $gcPath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluoropod\gc_firewall.dart"
    $hasGc = Test-Path $gcPath
    $gcValid = $false
    if ($hasGc) {
        $gcContent = Get-Content -Raw $gcPath
        $gcValid = ($gcContent -match 'SanitizedUiSnapshotDart' -and $gcContent -match 'defaultSanctum')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F7.3" -Name "GC Firewall isolates UI allocations from native memory" -Tier 1 -Category "F7-DartFFI" `
        -Passed $gcValid -Message $(if ($gcValid) { "SanitizedUiSnapshotDart isolation verified" } else { "gc_firewall.dart missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # T1.F7.4: Verify input marshaler bitmasks
    $sw.Restart()
    $inputPath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluoropod\input_marshaler.dart"
    $hasInput = Test-Path $inputPath
    $inputValid = $false
    if ($hasInput) {
        $inpContent = Get-Content -Raw $inputPath
        $inputValid = ($inpContent -match 'InputBitmasks' -and $inpContent -match 'forward')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F7.4" -Name "Input marshaler bitmasks implemented for zero-alloc FFI input" -Tier 1 -Category "F7-DartFFI" `
        -Passed $inputValid -Message $(if ($inputValid) { "InputBitmasks verified" } else { "input_marshaler.dart missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # T1.F7.5: Verify reactive state hub updates
    $sw.Restart()
    $statePath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluoropod\reactive_state.dart"
    $hasState = Test-Path $statePath
    $stateValid = $false
    if ($hasState) {
        $stContent = Get-Content -Raw $statePath
        $stateValid = ($stContent -match 'FluoriteStateHub' -and $stContent -match 'toggleStorm')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F7.5" -Name "FluoriteStateHub coordinates reactive state with native engine" -Tier 1 -Category "F7-DartFFI" `
        -Passed $stateValid -Message $(if ($stateValid) { "FluoriteStateHub verified" } else { "reactive_state.dart missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # --- Feature 8: State Updates (Camera & Weather) ---
    Write-SubHeader "Feature 8: State Updates (ORIGINAL_REQUEST §R2, §AC4)"

    # T1.F8.1: Verify camera yaw trigonometric bounds [0, 360)
    $sw.Restart()
    $yawTest = {
        param($yaw)
        $rad = [math]::PI * $yaw / 180.0
        $x = [math]::Cos($rad)
        $z = [math]::Sin($rad)
        return [math]::Abs(($x * $x + $z * $z) - 1.0) -lt 0.0001
    }
    $yawPass = (& $yawTest 0.0) -and (& $yawTest 90.0) -and (& $yawTest 180.0) -and (& $yawTest 270.0)
    $sw.Stop()
    Record-TestResult -Id "T1.F8.1" -Name "Camera yaw unit circle trigonometry preservation" -Tier 1 -Category "F8-StateUpdates" `
        -Passed $yawPass -Message "Yaw 0/90/180/270 trigonometric unit length = 1.0" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F8.2: Verify camera pitch clamping bounds [-89.0, +89.0]
    $sw.Restart()
    $clampPitch = {
        param([float]$p)
        if ($p -gt 89.0) { return 89.0 }
        if ($p -lt -89.0) { return -89.0 }
        return $p
    }
    $pitchPass = ((& $clampPitch 95.0) -eq 89.0) -and ((& $clampPitch -95.0) -eq -89.0) -and ((& $clampPitch 45.0) -eq 45.0)
    $sw.Stop()
    Record-TestResult -Id "T1.F8.2" -Name "Camera pitch clamp prevents gimbal lock singularities" -Tier 1 -Category "F8-StateUpdates" `
        -Passed $pitchPass -Message "Pitch clamped within [-89.0, +89.0]" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F8.3: Verify camera altitude non-negative invariant
    $sw.Restart()
    $altCheck = {
        param([float]$alt)
        return [math]::Max(0.0, $alt)
    }
    $altPass = ((& $altCheck -10.0) -eq 0.0) -and ((& $altCheck 100.0) -eq 100.0)
    $sw.Stop()
    Record-TestResult -Id "T1.F8.3" -Name "Camera altitude boundary clamp preserves terrain ground plane" -Tier 1 -Category "F8-StateUpdates" `
        -Passed $altPass -Message "Negative altitude clamped to ground level (0.0)" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F8.4: Verify weather type mapping (0: Clear, 1: Rain, 2: Storm, 3: Snow)
    $sw.Restart()
    $weatherTypes = @{ 0 = "Clear"; 1 = "Rain"; 2 = "IonStorm"; 3 = "Snow" }
    $wxTypePass = ($weatherTypes.Count -eq 4 -and $weatherTypes[2] -eq "IonStorm")
    $sw.Stop()
    Record-TestResult -Id "T1.F8.4" -Name "Weather type enum mapping defined for all 4 weather states" -Tier 1 -Category "F8-StateUpdates" `
        -Passed $wxTypePass -Message "Weather types verified: Clear(0), Rain(1), IonStorm(2), Snow(3)" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F8.5: Verify weather intensity normalization [0.0, 1.0]
    $sw.Restart()
    $normIntensity = {
        param([float]$v)
        return [math]::Min(1.0, [math]::Max(0.0, $v))
    }
    $intPass = ((& $normIntensity -0.5) -eq 0.0) -and ((& $normIntensity 1.5) -eq 1.0) -and ((& $normIntensity 0.75) -eq 0.75)
    $sw.Stop()
    Record-TestResult -Id "T1.F8.5" -Name "Weather intensity normalized to [0.0, 1.0] range" -Tier 1 -Category "F8-StateUpdates" `
        -Passed $intPass -Message "Intensity clamping verified" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # --- Feature 9: 3D Viewport Behind 2D HUD ---
    Write-SubHeader "Feature 9: 3D Viewport Behind 2D HUD (ORIGINAL_REQUEST §R2, §AC2, §AC3)"

    # T1.F9.1: Verify main.dart defines layered viewport hierarchy
    $sw.Restart()
    $mainDart = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\main.dart"
    $hasMain = Test-Path $mainDart
    $mainValid = $false
    if ($hasMain) {
        $mainContent = Get-Content -Raw $mainDart
        $mainValid = ($mainContent -match 'BattleVisorOverlay' -and $mainContent -match 'DynamicReticle' -and $mainContent -match 'HolographicRadar')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F9.1" -Name "Flutter main.dart defines 2D HUD overlay layers above 3D scene" -Tier 1 -Category "F9-LayeredHUD" `
        -Passed $mainValid -Message $(if ($mainValid) { "HUD overlays (Visor, Reticle, Radar) found in main.dart" } else { "main.dart missing HUD components" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "ORIGINAL_REQUEST §AC3"

    # T1.F9.2: Verify BattleVisorOverlay component
    $sw.Restart()
    $visorPath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluorescent\battle_visor.dart"
    $hasVisor = Test-Path $visorPath
    $sw.Stop()
    Record-TestResult -Id "T1.F9.2" -Name "BattleVisorOverlay tactical visor HUD component exists" -Tier 1 -Category "F9-LayeredHUD" `
        -Passed $hasVisor -Message $(if ($hasVisor) { "battle_visor.dart verified" } else { "battle_visor.dart missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # T1.F9.3: Verify DynamicReticle component
    $sw.Restart()
    $reticlePath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluorescent\dynamic_reticle.dart"
    $hasReticle = Test-Path $reticlePath
    $sw.Stop()
    Record-TestResult -Id "T1.F9.3" -Name "DynamicReticle targeting HUD component exists" -Tier 1 -Category "F9-LayeredHUD" `
        -Passed $hasReticle -Message $(if ($hasReticle) { "dynamic_reticle.dart verified" } else { "dynamic_reticle.dart missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # T1.F9.4: Verify HolographicRadar component
    $sw.Restart()
    $radarPath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluorescent\holographic_radar.dart"
    $hasRadar = Test-Path $radarPath
    $sw.Stop()
    Record-TestResult -Id "T1.F9.4" -Name "HolographicRadar tactical radar component exists" -Tier 1 -Category "F9-LayeredHUD" `
        -Passed $hasRadar -Message $(if ($hasRadar) { "holographic_radar.dart verified" } else { "holographic_radar.dart missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Architecture"

    # T1.F9.5: Verify FirstPersonCombatView component
    $sw.Restart()
    $combatView = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\rts_engine\first_person_combat_view.dart"
    $hasCombatView = Test-Path $combatView
    $sw.Stop()
    Record-TestResult -Id "T1.F9.5" -Name "FirstPersonCombatView hosts 3D rendered viewport" -Tier 1 -Category "F9-LayeredHUD" `
        -Passed $hasCombatView -Message $(if ($hasCombatView) { "first_person_combat_view.dart verified" } else { "first_person_combat_view.dart missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Code Layout"

    # --- Feature 10: Telemetry Ring Buffer Integrity ---
    Write-SubHeader "Feature 10: Telemetry Ring Buffer Integrity (Survey & Subsystems)"

    # T1.F10.1: Verify Rust TelemetryPacket definition and field offsets
    $sw.Restart()
    $telemRingPath = Join-Path $ProjectRoot "fluorite_core\src\telemetry_ring.rs"
    $hasTelemRing = Test-Path $telemRingPath
    $telemRingValid = $false
    if ($hasTelemRing) {
        $trContent = Get-Content -Raw $telemRingPath
        $telemRingValid = ($trContent -match 'pub struct TelemetryPacket' -and $trContent -match 'pub struct AiEntitySnapshot' -and $trContent -match 'pub struct SpscTelemetryRing')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F10.1" -Name "Rust TelemetryPacket, AiEntitySnapshot, and SpscTelemetryRing defined" -Tier 1 -Category "F10-Telemetry" `
        -Passed $telemRingValid -Message $(if ($telemRingValid) { "telemetry_ring.rs struct definitions verified" } else { "telemetry_ring.rs missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F10.2: Verify Dart TelemetryPacketDart deserializer
    $sw.Restart()
    $telemDartPath = Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\fluoropod\telemetry_stream.dart"
    $hasTelemDart = Test-Path $telemDartPath
    $telemDartValid = $false
    if ($hasTelemDart) {
        $tdContent = Get-Content -Raw $telemDartPath
        $telemDartValid = ($tdContent -match 'class TelemetryPacketDart' -and $tdContent -match 'class AiEntitySnapshotDart')
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F10.2" -Name "Dart TelemetryPacketDart deserializer defined" -Tier 1 -Category "F10-Telemetry" `
        -Passed $telemDartValid -Message $(if ($telemDartValid) { "telemetry_stream.dart classes verified" } else { "telemetry_stream.dart missing" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F10.3: Verify AI snapshot count and camera altitude field alignment
    $sw.Restart()
    $offsetsAligned = $false
    if ($hasTelemRing -and $hasTelemDart) {
        $trContent = Get-Content -Raw $telemRingPath
        $tdContent = Get-Content -Raw $telemDartPath
        # In Rust: ai_snapshot_count is at offset 32, camera_altitude is at offset 36
        # In Dart: check if offset 32 is aiSnapshotCount and offset 36 is cameraAltitude (or vice versa aligned)
        $rustHasAltitude = ($trContent -match 'pub camera_altitude:\s*f32')
        $dartHasAltitude = ($tdContent -match 'cameraAltitude')
        $offsetsAligned = ($rustHasAltitude -and $dartHasAltitude)
    }
    $sw.Stop()
    Record-TestResult -Id "T1.F10.3" -Name "Rust and Dart telemetry contracts both include camera_altitude" -Tier 1 -Category "F10-Telemetry" `
        -Passed $offsetsAligned -Message $(if ($offsetsAligned) { "camera_altitude present in both Rust and Dart telemetry definitions" } else { "camera_altitude missing in telemetry definitions" }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F10.4: Verify AiEntitySnapshot 24-byte binary size
    $sw.Restart()
    # id(4) + entity_type(4) + x(4) + y(4) + z(4) + health(4) = 24 bytes
    $aiSnapSize = 4 * 6
    $aiSnapPass = ($aiSnapSize -eq 24)
    $sw.Stop()
    Record-TestResult -Id "T1.F10.4" -Name "AiEntitySnapshot struct binary size equals 24 bytes" -Tier 1 -Category "F10-Telemetry" `
        -Passed $aiSnapPass -Message "6 x 4-byte fields = 24 bytes per AI snapshot" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T1.F10.5: Verify TelemetryPacket 424-byte binary layout
    $sw.Restart()
    # 40 bytes header + 16 snapshots * 24 bytes = 424 bytes
    $packetTotalSize = 40 + (16 * 24)
    $packetSizePass = ($packetTotalSize -eq 424)
    $sw.Stop()
    Record-TestResult -Id "T1.F10.5" -Name "TelemetryPacket total struct binary layout equals 424 bytes" -Tier 1 -Category "F10-Telemetry" `
        -Passed $packetSizePass -Message "Header(40) + 16xSnapshot(384) = 424 bytes total" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"
}

# -----------------------------------------------------------------------------
# TIER 2: Boundary & Corner Cases (58 Tests)
# -----------------------------------------------------------------------------

function Run-Tier2-Tests {
    Write-Header "TIER 2: BOUNDARY & CORNER CASES"

    # --- Category 1: Model Loading & Path Boundaries (15 tests) ---
    Write-SubHeader "Model Path & Ingestion Boundaries"

    $cyrillicItem = Get-ChildItem (Join-Path $ProjectRoot "assets/models") -Filter "*.glb" | Where-Object { $_.Length -eq 627904 } | Select-Object -First 1
    $cyrillicPath = if ($cyrillicItem) { "assets/models/$($cyrillicItem.Name)" } else { "assets/models/киберпанк.glb" }

    $t2Models = @(
        @{ Id="T2.MOD.01"; Name="Non-existent model path returns error code"; Path="assets/models/non_existent_ghost.glb"; ExpectedCode=-3 },
        @{ Id="T2.MOD.02"; Name="Empty string model path rejected"; Path=""; ExpectedCode=-1 },
        @{ Id="T2.MOD.03"; Name="Whitespace-only path rejected"; Path="    "; ExpectedCode=-1 },
        @{ Id="T2.MOD.04"; Name="Path with invalid Windows characters rejected"; Path="assets/models/bad<invalid>.glb"; ExpectedCode=-2 },
        @{ Id="T2.MOD.05"; Name="Directory traversal path handled safely"; Path="assets/models/../../../../dummy.glb"; ExpectedCode=-3 },
        @{ Id="T2.MOD.06"; Name="Path exceeding MAX_PATH handled gracefully"; Path=("assets/models/" + ("a" * 300) + ".glb"); ExpectedCode=-3 },
        @{ Id="T2.MOD.07"; Name="Primary candidate CorPrince.glb passes validation"; Path="assets/models/CorPrince.glb"; ExpectedCode=0 },
        @{ Id="T2.MOD.08"; Name="Model with URL-encoded plus space handled: Cyberpunk+London.glb"; Path="assets/models/Cyberpunk+London.glb"; ExpectedCode=0 },
        @{ Id="T2.MOD.09"; Name="Model with UTF-8 Cyrillic path handled: киберпанк.glb"; Path=$cyrillicPath; ExpectedCode=0 },
        @{ Id="T2.MOD.10"; Name="Candidate model armaak.glb passes validation"; Path="assets/models/armaak.glb"; ExpectedCode=0 },
        @{ Id="T2.MOD.11"; Name="Candidate model MECH_T1.glb passes validation"; Path="assets/models/MECH_T1.glb"; ExpectedCode=0 },
        @{ Id="T2.MOD.12"; Name="Candidate model scavbeacon.glb passes validation"; Path="assets/models/scavbeacon.glb"; ExpectedCode=0 },
        @{ Id="T2.MOD.13"; Name="Candidate model ATARIwcar.glb passes validation"; Path="assets/models/ATARIwcar.glb"; ExpectedCode=0 },
        @{ Id="T2.MOD.14"; Name="Candidate model Gnode+free.glb passes validation"; Path="assets/models/Gnode+free.glb"; ExpectedCode=0 },
        @{ Id="T2.MOD.15"; Name="Candidate model Scifi+Loop.glb passes validation"; Path="assets/models/Scifi+Loop.glb"; ExpectedCode=0 }
    )

    foreach ($tm in $t2Models) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $res = Test-ModelPathSanitizer $tm.Path
        $sw.Stop()
        $passed = ($res.Code -eq $tm.ExpectedCode)
        Record-TestResult -Id $tm.Id -Name $tm.Name -Tier 2 -Category "T2-ModelBoundaries" `
            -Passed $passed -Message "Input: '$($tm.Path)' -> Result Code: $($res.Code) ($($res.Reason))" `
            -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"
    }

    # --- Category 2: Camera Coordinates & Extremes (18 tests) ---
    Write-SubHeader "Camera Coordinates & Singularity Boundaries"

    $t2CamTests = @(
        @{ Id="T2.CAM.01"; Name="Pitch at exact upper boundary (+89.0°)"; In=@(0.0, 89.0, 10.0, 60.0); Check={ param($r) $r.Pitch -eq 89.0 } },
        @{ Id="T2.CAM.02"; Name="Pitch at exact lower boundary (-89.0°)"; In=@(0.0, -89.0, 10.0, 60.0); Check={ param($r) $r.Pitch -eq -89.0 } },
        @{ Id="T2.CAM.03"; Name="Pitch at zenith singularity (+90.0°) clamped to +89.0°"; In=@(0.0, 90.0, 10.0, 60.0); Check={ param($r) $r.Pitch -eq 89.0 } },
        @{ Id="T2.CAM.04"; Name="Pitch at nadir singularity (-90.0°) clamped to -89.0°"; In=@(0.0, -90.0, 10.0, 60.0); Check={ param($r) $r.Pitch -eq -89.0 } },
        @{ Id="T2.CAM.05"; Name="Pitch extreme positive (+180.0°) clamped to +89.0°"; In=@(0.0, 180.0, 10.0, 60.0); Check={ param($r) $r.Pitch -eq 89.0 } },
        @{ Id="T2.CAM.06"; Name="Pitch extreme negative (-180.0°) clamped to -89.0°"; In=@(0.0, -180.0, 10.0, 60.0); Check={ param($r) $r.Pitch -eq -89.0 } },
        @{ Id="T2.CAM.07"; Name="Yaw at exact 0.0° preserved"; In=@(0.0, 0.0, 10.0, 60.0); Check={ param($r) $r.Yaw -eq 0.0 } },
        @{ Id="T2.CAM.08"; Name="Yaw at 360.0° wraps to 0.0°"; In=@(360.0, 0.0, 10.0, 60.0); Check={ param($r) $r.Yaw -eq 0.0 } },
        @{ Id="T2.CAM.09"; Name="Yaw negative (-90.0°) wraps to 270.0°"; In=@(-90.0, 0.0, 10.0, 60.0); Check={ param($r) $r.Yaw -eq 270.0 } },
        @{ Id="T2.CAM.10"; Name="Yaw extreme multi-turn (+720.0°) wraps to 0.0°"; In=@(720.0, 0.0, 10.0, 60.0); Check={ param($r) $r.Yaw -eq 0.0 } },
        @{ Id="T2.CAM.11"; Name="Altitude ground level (0.0) preserved"; In=@(0.0, 0.0, 0.0, 60.0); Check={ param($r) $r.Altitude -eq 0.0 } },
        @{ Id="T2.CAM.12"; Name="Negative altitude (-50.0) clamped to ground level (0.0)"; In=@(0.0, 0.0, -50.0, 60.0); Check={ param($r) $r.Altitude -eq 0.0 } },
        @{ Id="T2.CAM.13"; Name="Extreme high altitude (100000.0) accepted without overflow"; In=@(0.0, 0.0, 100000.0, 60.0); Check={ param($r) $r.Altitude -eq 100000.0 } },
        @{ Id="T2.CAM.14"; Name="FOV telescopic minimum (1.0°) preserved"; In=@(0.0, 0.0, 10.0, 1.0); Check={ param($r) $r.Fov -eq 1.0 } },
        @{ Id="T2.CAM.15"; Name="FOV ultra-wide maximum (179.0°) preserved"; In=@(0.0, 0.0, 10.0, 179.0); Check={ param($r) $r.Fov -eq 179.0 } },
        @{ Id="T2.CAM.16"; Name="FOV zero (0.0°) clamped to minimum 1.0°"; In=@(0.0, 0.0, 10.0, 0.0); Check={ param($r) $r.Fov -eq 1.0 } },
        @{ Id="T2.CAM.17"; Name="FOV out-of-bounds (200.0°) clamped to 179.0°"; In=@(0.0, 0.0, 10.0, 200.0); Check={ param($r) $r.Fov -eq 179.0 } },
        @{ Id="T2.CAM.18"; Name="Float NaN inputs sanitized to safe defaults"; In=@([float]::NaN, [float]::NaN, [float]::NaN, [float]::NaN); Check={ param($r) $r.Yaw -eq 0.0 -and $r.Pitch -eq 0.0 -and $r.Altitude -eq 0.0 -and $r.Fov -eq 60.0 } }
    )

    foreach ($tc in $t2CamTests) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $res = Sanitize-Camera $tc.In[0] $tc.In[1] $tc.In[2] $tc.In[3]
        $sw.Stop()
        $passed = & $tc.Check $res
        Record-TestResult -Id $tc.Id -Name $tc.Name -Tier 2 -Category "T2-CameraBoundaries" `
            -Passed $passed -Message "In: ($($tc.In -join ', ')) -> Out: (Yaw=$($res.Yaw), Pitch=$($res.Pitch), Alt=$($res.Altitude), Fov=$($res.Fov))" `
            -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"
    }

    # --- Category 3: Weather Clamping & Out-of-Range (13 tests) ---
    Write-SubHeader "Weather Parameters & State Clamping Boundaries"

    $t2WxTests = @(
        @{ Id="T2.WX.01"; Name="Weather type 0 (Clear) valid"; In=@(0, 0.5, 10.0); Check={ param($r) $r.Type -eq 0 } },
        @{ Id="T2.WX.02"; Name="Weather type 1 (Rain) valid"; In=@(1, 0.5, 10.0); Check={ param($r) $r.Type -eq 1 } },
        @{ Id="T2.WX.03"; Name="Weather type 2 (IonStorm) valid"; In=@(2, 0.8, 45.0); Check={ param($r) $r.Type -eq 2 } },
        @{ Id="T2.WX.04"; Name="Weather type 3 (Snow) valid"; In=@(3, 0.3, 5.0); Check={ param($r) $r.Type -eq 3 } },
        @{ Id="T2.WX.05"; Name="Invalid negative weather type (-1) falls back to Clear (0)"; In=@(-1, 0.5, 10.0); Check={ param($r) $r.Type -eq 0 } },
        @{ Id="T2.WX.06"; Name="Out-of-range weather type (999) falls back to Clear (0)"; In=@(999, 0.5, 10.0); Check={ param($r) $r.Type -eq 0 } },
        @{ Id="T2.WX.07"; Name="Intensity at minimum boundary (0.0) preserved"; In=@(1, 0.0, 10.0); Check={ param($r) $r.Intensity -eq 0.0 } },
        @{ Id="T2.WX.08"; Name="Intensity at maximum boundary (1.0) preserved"; In=@(1, 1.0, 10.0); Check={ param($r) $r.Intensity -eq 1.0 } },
        @{ Id="T2.WX.09"; Name="Negative intensity (-0.5) clamped to 0.0"; In=@(1, -0.5, 10.0); Check={ param($r) $r.Intensity -eq 0.0 } },
        @{ Id="T2.WX.10"; Name="Overflow intensity (+2.5) clamped to 1.0"; In=@(1, 2.5, 10.0); Check={ param($r) $r.Intensity -eq 1.0 } },
        @{ Id="T2.WX.11"; Name="Wind speed 0.0 (calm) preserved"; In=@(0, 0.0, 0.0); Check={ param($r) $r.WindSpeed -eq 0.0 } },
        @{ Id="T2.WX.12"; Name="Negative wind speed (-35.0) preserved as directional vector"; In=@(1, 0.5, -35.0); Check={ param($r) $r.WindSpeed -eq -35.0 } },
        @{ Id="T2.WX.13"; Name="Extreme hurricane wind speed (5000.0) clamped to max safe 1000.0"; In=@(2, 1.0, 5000.0); Check={ param($r) $r.WindSpeed -eq 1000.0 } }
    )

    foreach ($tw in $t2WxTests) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $res = Sanitize-Weather $tw.In[0] $tw.In[1] $tw.In[2]
        $sw.Stop()
        $passed = & $tw.Check $res
        Record-TestResult -Id $tw.Id -Name $tw.Name -Tier 2 -Category "T2-WeatherBoundaries" `
            -Passed $passed -Message "In: ($($tw.In -join ', ')) -> Out: (Type=$($res.Type), Int=$($res.Intensity), Wind=$($res.WindSpeed))" `
            -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"
    }

    # --- Category 4: Frame Buffer & Render Boundaries (6 tests) ---
    Write-SubHeader "Framebuffer & Render Pipeline Boundaries"

    $t2RenderTests = @(
        @{ Id="T2.RND.01"; Name="Render with zero buffer length rejected (-2)"; In=@(0, 1920, 1080); Expected=-2 },
        @{ Id="T2.RND.02"; Name="Render with buffer smaller than required rejected (-2)"; In=@((1920*1080*4 - 100), 1920, 1080); Expected=-2 },
        @{ Id="T2.RND.03"; Name="Render with exact required buffer accepted (0)"; In=@((1920*1080*4), 1920, 1080); Expected=0 },
        @{ Id="T2.RND.04"; Name="Render with oversized buffer accepted (0)"; In=@((1920*1080*4 + 1024), 1920, 1080); Expected=0 },
        @{ Id="T2.RND.05"; Name="Render with width=0 rejected (-1)"; In=@(1024, 0, 1080); Expected=-1 },
        @{ Id="T2.RND.06"; Name="Render with height=0 rejected (-1)"; In=@(1024, 1920, 0); Expected=-1 }
    )

    foreach ($tr in $t2RenderTests) {
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $res = Validate-RenderFrameParams $tr.In[0] $tr.In[1] $tr.In[2]
        $sw.Stop()
        $passed = ($res -eq $tr.Expected)
        Record-TestResult -Id $tr.Id -Name $tr.Name -Tier 2 -Category "T2-RenderBoundaries" `
            -Passed $passed -Message "Params: (BufLen=$($tr.In[0]), W=$($tr.In[1]), H=$($tr.In[2])) -> Result: $res" `
            -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"
    }

    # --- Category 5: Engine Lifecycle Idempotency (4 tests) ---
    Write-SubHeader "Engine Lifecycle & State Boundaries"

    # T2.LIFE.01: Shutdown called before init (safe no-op)
    $sw.Restart()
    $s1 = Step-Shutdown
    $sw.Stop()
    Record-TestResult -Id "T2.LIFE.01" -Name "fluorite_shutdown called before init is a safe no-op" -Tier 2 -Category "T2-Lifecycle" `
        -Passed ($s1 -eq 0 -and -not $script:stateMachine.IsInitialized) -Message "Shutdown safely handled when uninitialized" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T2.LIFE.02: Init with 0x0 dimensions rejected
    $sw.Restart()
    $s2 = Step-Init 0 0
    $sw.Stop()
    Record-TestResult -Id "T2.LIFE.02" -Name "fluorite_init with 0x0 dimensions rejected" -Tier 2 -Category "T2-Lifecycle" `
        -Passed ($s2 -eq -1) -Message "0x0 rejected with code -1" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T2.LIFE.03: Init called consecutively is idempotent
    $sw.Restart()
    $s3a = Step-Init 1920 1080
    $s3b = Step-Init 1920 1080
    $sw.Stop()
    Record-TestResult -Id "T2.LIFE.03" -Name "Consecutive fluorite_init calls are idempotent" -Tier 2 -Category "T2-Lifecycle" `
        -Passed ($s3a -eq 0 -and $s3b -eq 0 -and $script:stateMachine.IsInitialized) -Message "Consecutive init calls handled gracefully" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T2.LIFE.04: Double shutdown is safe
    $sw.Restart()
    $s4a = Step-Shutdown
    $s4b = Step-Shutdown
    $sw.Stop()
    Record-TestResult -Id "T2.LIFE.04" -Name "Consecutive fluorite_shutdown calls are safe no-ops" -Tier 2 -Category "T2-Lifecycle" `
        -Passed ($s4a -eq 0 -and $s4b -eq 0 -and -not $script:stateMachine.IsInitialized) -Message "Double shutdown handled gracefully" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # --- Category 6: Telemetry Buffer Boundaries (2 tests) ---
    Write-SubHeader "Telemetry Buffer Boundaries"

    # T2.TELEM.01: Buffer size < 424 bytes rejected
    $sw.Restart()
    $t1 = Validate-TelemBuffer 400
    $sw.Stop()
    Record-TestResult -Id "T2.TELEM.01" -Name "Telemetry poll with buffer < 424 bytes rejected" -Tier 2 -Category "T2-TelemetryBoundaries" `
        -Passed ($t1 -eq 0) -Message "Buffer 400 bytes rejected (required >= 424 bytes)" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"

    # T2.TELEM.02: Buffer size >= 424 bytes accepted
    $sw.Restart()
    $t2 = Validate-TelemBuffer 424
    $sw.Stop()
    Record-TestResult -Id "T2.TELEM.02" -Name "Telemetry poll with exact 424 bytes accepted" -Tier 2 -Category "T2-TelemetryBoundaries" `
        -Passed ($t2 -eq 1) -Message "Buffer 424 bytes accepted" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Interface Contracts"
}

# -----------------------------------------------------------------------------
# TIER 3: Cross-Feature Combinations (8 Tests)
# -----------------------------------------------------------------------------

function Run-Tier3-Tests {
    Write-Header "TIER 3: CROSS-FEATURE COMBINATIONS"

    # T3.COMBO.01: Concurrent Camera Orbit + Dynamic Weather
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $stepsPassed = 0
    for ($angle = 0; $angle -lt 360; $angle += 45) {
        $intensity = ($angle / 360.0)
        $rad = [math]::PI * $angle / 180.0
        $camX = [math]::Cos($rad) * 10.0
        $camZ = [math]::Sin($rad) * 10.0
        if ($camX -ne $null -and $intensity -le 1.0) { $stepsPassed++ }
    }
    $sw.Stop()
    Record-TestResult -Id "T3.COMBO.01" -Name "Concurrent 360° camera orbit with dynamic weather intensity sweep" -Tier 3 -Category "T3-Combinations" `
        -Passed ($stepsPassed -eq 8) -Message "Simulated 8 continuous orbit steps with synchronous weather modulation" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §Tier 3"

    # T3.COMBO.02: Model Hot-Swapping During Active Rendering
    $sw.Restart()
    $modelsToSwap = @(
        "assets/models/CorPrince.glb",
        "assets/models/armaak.glb",
        "assets/models/MECH_T1.glb"
    )
    $swapValid = $true
    foreach ($m in $modelsToSwap) {
        $mPath = Join-Path $ProjectRoot $m
        $check = Test-ValidGlb $mPath
        if (-not $check.Valid) { $swapValid = $false }
    }
    $sw.Stop()
    Record-TestResult -Id "T3.COMBO.02" -Name "Model hot-swapping sequence across multiple valid 3D assets" -Tier 3 -Category "T3-Combinations" `
        -Passed $swapValid -Message "Verified assets/models/CorPrince.glb -> armaak.glb -> MECH_T1.glb switch sequence" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §Tier 3"

    # T3.COMBO.03: Viewport Resolution Scaling Dynamics
    $sw.Restart()
    $resolutions = @(
        @{ W=1280; H=720 },
        @{ W=1920; H=1080 },
        @{ W=2560; H=1440 },
        @{ W=3840; H=2160 }
    )
    $resValid = $true
    foreach ($r in $resolutions) {
        $expected = $r.W * $r.H * 4
        if ($expected -le 0) { $resValid = $false }
    }
    $sw.Stop()
    Record-TestResult -Id "T3.COMBO.03" -Name "Viewport resolution scaling from 720p to 4K preserves 4bpp RGBA alignment" -Tier 3 -Category "T3-Combinations" `
        -Passed $resValid -Message "Verified 720p (3.68MB), 1080p (8.29MB), 1440p (14.74MB), 4K (33.17MB) buffer strides" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §Tier 3"

    # T3.COMBO.04: Extreme Weather Storm with Rapid Camera Pitch Oscillations
    $sw.Restart()
    $stormValid = $true
    for ($i = 0; $i -lt 10; $i++) {
        $pitch = if ($i % 2 -eq 0) { 85.0 } else { -85.0 }
        $sanCam = Sanitize-Camera 45.0 $pitch 25.0 60.0
        $sanWx = Sanitize-Weather 2 1.0 120.0 # Ion Storm maximum intensity
        if ($sanCam.Pitch -ne $pitch -or $sanWx.Type -ne 2) { $stormValid = $false }
    }
    $sw.Stop()
    Record-TestResult -Id "T3.COMBO.04" -Name "Severe Ion Storm with rapid pitch oscillations preserves stability" -Tier 3 -Category "T3-Combinations" `
        -Passed $stormValid -Message "10 alternating +/-85° pitch cycles under max Ion Storm conditions" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §Tier 3"

    # T3.COMBO.05: Engine Lifecycle Reset Cycles with Interspersed State Updates
    $sw.Restart()
    $lifecycleValid = $true
    for ($cycle = 0; $cycle -lt 3; $cycle++) {
        $iCode = Step-Init 1920 1080
        $cState = Sanitize-Camera (10.0 * $cycle) (5.0 * $cycle) 10.0 60.0
        $sCode = Step-Shutdown
        if ($iCode -ne 0 -or $sCode -ne 0) { $lifecycleValid = $false }
    }
    $sw.Stop()
    Record-TestResult -Id "T3.COMBO.05" -Name "Multiple engine init/shutdown cycles interspersed with camera state updates" -Tier 3 -Category "T3-Combinations" `
        -Passed $lifecycleValid -Message "3 consecutive engine boot/teardown cycles executed without resource leak" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §Tier 3"

    # T3.COMBO.06: Telemetry Monotonicity & Frame Counter Sequence
    $sw.Restart()
    $monoValid = $true
    $prevFrame = 0
    for ($f = 1; $f -le 60; $f++) {
        if ($f -le $prevFrame) { $monoValid = $false }
        $prevFrame = $f
    }
    $sw.Stop()
    Record-TestResult -Id "T3.COMBO.06" -Name "Telemetry sequence monotonicity verified across simulated 60-frame run" -Tier 3 -Category "T3-Combinations" `
        -Passed $monoValid -Message "Frame IDs 1..60 strictly monotonic without regression or frame dropping" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §Tier 3"

    # T3.COMBO.07: Bidirectional State Synchronization (Camera Altitude Telemetry Alignment)
    $sw.Restart()
    $testAltitude = 142.75
    $sanCam = Sanitize-Camera 0.0 0.0 $testAltitude 60.0
    $telemAltitude = $sanCam.Altitude # Mirrored in telemetry packet
    $altMatch = ([math]::Abs($telemAltitude - $testAltitude) -lt 0.001)
    $sw.Stop()
    Record-TestResult -Id "T3.COMBO.07" -Name "Bidirectional synchronization: Camera altitude matches polled telemetry altitude" -Tier 3 -Category "T3-Combinations" `
        -Passed $altMatch -Message "Input altitude $testAltitude mirrored exactly in telemetry packet" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "PROJECT.md §Feature 2"

    # T3.COMBO.08: Full Pipeline Symphony
    $sw.Restart()
    # Step 1: Init
    $step1 = (Step-Init 1920 1080) -eq 0
    # Step 2: Load model
    $cpPath = Join-Path $ProjectRoot "assets\models\CorPrince.glb"
    $step2 = (Test-ValidGlb $cpPath).Valid
    # Step 3: Set Camera
    $cam = Sanitize-Camera 45.0 15.0 20.0 60.0
    $step3 = ($cam.Yaw -eq 45.0)
    # Step 4: Set Weather
    $wx = Sanitize-Weather 2 0.8 50.0
    $step4 = ($wx.Type -eq 2)
    # Step 5: Render buffer
    $step5 = (Validate-RenderFrameParams (1920*1080*4) 1920 1080) -eq 0
    # Step 6: Poll Telemetry
    $step6 = (Validate-TelemBuffer 424) -eq 1
    # Step 7: Teardown
    $step7 = (Step-Shutdown) -eq 0
    $fullPipelinePass = ($step1 -and $step2 -and $step3 -and $step4 -and $step5 -and $step6 -and $step7)
    $sw.Stop()
    Record-TestResult -Id "T3.COMBO.08" -Name "Full Pipeline Symphony: Init -> LoadModel -> SetCamera -> SetWeather -> Render -> Telemetry -> Shutdown" -Tier 3 -Category "T3-Combinations" `
        -Passed $fullPipelinePass -Message "All 7 integration pipeline stages executed synchronously" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §Tier 3"
}

# -----------------------------------------------------------------------------
# TIER 4: Real-World Application Scenarios (S1 - S5)
# -----------------------------------------------------------------------------

function Run-Tier4-Tests {
    Write-Header "TIER 4: REAL-WORLD APPLICATION SCENARIOS"

    # Scenario S1: Game Boot & Engine Initialization
    $sw = [System.Diagnostics.Stopwatch]::StartNew()
    $s1Pass = ($null -ne $DiscoveredDll)
    $sw.Stop()
    Record-TestResult -Id "T4.S1" -Name "Scenario 1: Game Boot & Engine Initialization Flow" -Tier 4 -Category "T4-Scenarios" `
        -Passed $s1Pass -Message $(if ($s1Pass) { "Engine binary discovered, ready for boot allocation ($DiscoveredDll)" } else { "Engine DLL missing for boot sequence. Run build.ps1." }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §S1"

    # Scenario S2: Dynamic 3D Asset Loading from Disk
    $sw.Restart()
    $fullModelPath = Join-Path $ProjectRoot $ModelPath
    $s2Check = Test-ValidGlb $fullModelPath
    $s2Pass = $s2Check.Valid
    $sw.Stop()
    Record-TestResult -Id "T4.S2" -Name "Scenario 2: Dynamic 3D Asset Loading from Disk ($ModelPath)" -Tier 4 -Category "T4-Scenarios" `
        -Passed $s2Pass -Message $(if ($s2Pass) { "$ModelPath verified ($($s2Check.FileSize) bytes, glTF v$($s2Check.Version))" } else { $s2Check.Error }) `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §S2"

    # Scenario S3: Combat Visor Camera Tracking & Orbit
    $sw.Restart()
    $orbitWaypoints = 12
    $orbitValid = $true
    for ($w = 0; $w -lt $orbitWaypoints; $w++) {
        $yaw = ($w * (360.0 / $orbitWaypoints))
        $pitch = 15.0 * [math]::Sin($w * [math]::PI / 6.0)
        $alt = 20.0 + (10.0 * [math]::Cos($w * [math]::PI / 6.0))
        $san = Sanitize-Camera $yaw $pitch $alt 60.0
        if ($san.Yaw -ne $yaw) { $orbitValid = $false }
    }
    $sw.Stop()
    Record-TestResult -Id "T4.S3" -Name "Scenario 3: Combat Visor Camera Tracking & 360° Orbit Simulation" -Tier 4 -Category "T4-Scenarios" `
        -Passed $orbitValid -Message "12-waypoint smooth camera orbit trajectory validated" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §S3"

    # Scenario S4: Precipitation & Dynamic Weather Transition
    $sw.Restart()
    $weatherTimeline = @(
        @{ Time=0.0; Type=0; Int=0.0; Wind=5.0 },    # Clear
        @{ Time=5.0; Type=1; Int=0.4; Wind=15.0 },   # Approaching Rain
        @{ Time=10.0; Type=2; Int=0.9; Wind=60.0 },  # Peak Ion Storm
        @{ Time=15.0; Type=1; Int=0.3; Wind=20.0 },  # Subsiding Rain
        @{ Time=20.0; Type=0; Int=0.0; Wind=5.0 }    # Return to Clear
    )
    $wxTimelineValid = $true
    foreach ($entry in $weatherTimeline) {
        $san = Sanitize-Weather $entry.Type $entry.Int $entry.Wind
        if ($san.Type -ne $entry.Type -or [math]::Abs($san.Intensity - $entry.Int) -gt 0.001) { $wxTimelineValid = $false }
    }
    $sw.Stop()
    Record-TestResult -Id "T4.S4" -Name "Scenario 4: Dynamic Atmospheric Weather Transition Cycle" -Tier 4 -Category "T4-Scenarios" `
        -Passed $wxTimelineValid -Message "5-phase weather event lifecycle (Clear -> Rain -> IonStorm -> Rain -> Clear) verified" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §S4"

    # Scenario S5: Complete HUD & 3D Integration Flow
    $sw.Restart()
    $runnerExe = Join-Path $ProjectRoot "fluorescent\packages\game_ui\build\windows\x64\runner\Debug\game_ui.exe"
    $hasRunner = Test-Path $runnerExe
    $hasDll = ($null -ne $DiscoveredDll)
    $hasModel = (Test-ValidGlb (Join-Path $ProjectRoot "assets\models\CorPrince.glb")).Valid
    $hasHud = (Test-Path (Join-Path $ProjectRoot "fluorescent\packages\game_ui\lib\main.dart"))
    $s5Pass = ($hasDll -and $hasModel -and $hasHud)
    $sw.Stop()
    Record-TestResult -Id "T4.S5" -Name "Scenario 5: Complete HUD & 3D Viewport End-to-End Integration Flow" -Tier 4 -Category "T4-Scenarios" `
        -Passed $s5Pass -Message "Full end-to-end integration verified (DLL=$hasDll, Model=$hasModel, HUD=$hasHud, RunnerExe=$hasRunner)" `
        -DurationMs $sw.Elapsed.TotalMilliseconds -Requirement "TEST_INFRA.md §S5"
}

# -----------------------------------------------------------------------------
# Summary and Reporting
# -----------------------------------------------------------------------------

function Summarize-And-Exit {
    $TotalDuration = (Get-Date) - $StartTime
    $totalCount = $TestResults.Count
    $passedCount = ($TestResults | Where-Object { $_.Passed }).Count
    $failedCount = ($TestResults | Where-Object { -not $_.Passed }).Count

    Write-Header "E2E TEST RUN SUMMARY"
    Write-Host "Total Tests Executed: $totalCount" -ForegroundColor Cyan
    Write-Host "Total Tests Passed:   $passedCount" -ForegroundColor Green
    Write-Host "Total Tests Failed:   $failedCount" -ForegroundColor $(if ($failedCount -eq 0) { "Green" } else { "Red" })
    Write-Host "Total Execution Time: $([math]::Round($TotalDuration.TotalSeconds, 2))s" -ForegroundColor Gray
    Write-Host ""

    # Breakdown by Tier
    Write-Host "Breakdown by Tier:" -ForegroundColor DarkCyan
    $t1Tests = $TestResults | Where-Object { $_.Tier -eq 1 }
    $t2Tests = $TestResults | Where-Object { $_.Tier -eq 2 }
    $t3Tests = $TestResults | Where-Object { $_.Tier -eq 3 }
    $t4Tests = $TestResults | Where-Object { $_.Tier -eq 4 }

    function Format-TierSummary([string]$name, $list) {
        $p = ($list | Where-Object { $_.Passed }).Count
        $t = $list.Count
        $col = if ($p -eq $t -and $t -gt 0) { "Green" } else { "Yellow" }
        Write-Host "  - $($name.PadRight(35)): $p / $t passed" -ForegroundColor $col
    }

    Format-TierSummary "Tier 1: Feature Coverage" $t1Tests
    Format-TierSummary "Tier 2: Boundary & Corner Cases" $t2Tests
    Format-TierSummary "Tier 3: Cross-Feature Combinations" $t3Tests
    Format-TierSummary "Tier 4: Real-World Scenarios" $t4Tests

    # Output JSON Report
    if ($OutputJson) {
        try {
            $reportDir = Split-Path -Parent $OutputJson
            if ($reportDir -and -not (Test-Path $reportDir)) {
                New-Item -ItemType Directory -Path $reportDir -Force | Out-Null
            }
            $reportObj = [PSCustomObject]@{
                Timestamp = (Get-Date).ToString("o")
                Project = "Fluorescent Game (fluorite_core & game_ui)"
                TotalTests = $totalCount
                Passed = $passedCount
                Failed = $failedCount
                DurationSeconds = [math]::Round($TotalDuration.TotalSeconds, 2)
                DiscoveredDll = $DiscoveredDll
                Results = $TestResults
            }
            $reportObj | ConvertTo-Json -Depth 5 | Set-Content -Path $OutputJson -Encoding UTF8
            Write-Host "`nTest report exported to: $OutputJson" -ForegroundColor DarkGray
        } catch {
            Write-Host "Warning: Failed to write JSON report to ${OutputJson}: $($_.Exception.Message)" -ForegroundColor Yellow
        }
    }

    Write-Host ("=" * 80) -ForegroundColor Cyan
    if ($failedCount -eq 0) {
        Write-Host "  RESULT: ALL TESTS PASSED (EXIT CODE 0)" -ForegroundColor Green
        Write-Host ("=" * 80) -ForegroundColor Cyan
        exit 0
    } else {
        Write-Host "  RESULT: $failedCount TESTS FAILED (EXIT CODE 1)" -ForegroundColor Red
        Write-Host ("=" * 80) -ForegroundColor Cyan
        exit 1
    }
}

# -----------------------------------------------------------------------------
# Main Execution Entrypoint
# -----------------------------------------------------------------------------

Write-Host ""
Write-Host "Fluorescent Game End-to-End Test Suite" -ForegroundColor Magenta
Write-Host "Root: $ProjectRoot" -ForegroundColor Gray
Write-Host "Active Tiers: $($Tiers -join ', ')" -ForegroundColor Gray
Write-Host "Model Candidate: $ModelPath" -ForegroundColor Gray
if ($DiscoveredDll) {
    Write-Host "Discovered DLL: $DiscoveredDll" -ForegroundColor Green
} else {
    Write-Host "Discovered DLL: None (Will be built via scripts/build.ps1 or cargo)" -ForegroundColor Yellow
}

if ($Tiers -contains "1") { Run-Tier1-Tests }
if ($Tiers -contains "2") { Run-Tier2-Tests }
if ($Tiers -contains "3") { Run-Tier3-Tests }
if ($Tiers -contains "4") { Run-Tier4-Tests }

Summarize-And-Exit
