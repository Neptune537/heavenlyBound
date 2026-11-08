# HeavenlyBound Desktop Launcher Script
param(
    [switch]$Native
)

if ($Native) {
    Write-Host "[Lemuria V2] Launching Pure-Rust egui+wgpu Desktop Native App..." -ForegroundColor Cyan
    Set-Location "c:\Users\blue-\projects\lite"
    cargo run --bin hblite
} else {
    Write-Host "[Lemuria V2] Launching 3D WebAssembly Desktop Window..." -ForegroundColor Cyan
    Start-Process chrome.exe -ArgumentList "--app=https://heavenlysent-680ac.web.app --window-size=1400,900"
}
