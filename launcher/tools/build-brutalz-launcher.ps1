# Builds brutalz's larp-launcher.exe (the native launcher from larp-more-better v0.6.3) for a given
# bin\larp.exe. The launcher only runs the larp.exe whose SHA-256 it was built with, so rebuild it
# whenever larp.exe changes:
#   powershell -File launcher\tools\build-brutalz-launcher.ps1 -LarpExe <package>\bin\larp.exe
# Output: launcher\target\x86_64-pc-windows-msvc\release\larp-launcher.exe (or $env:CARGO_TARGET_DIR).
# Clone with LF line endings (git config core.autocrlf false); .gitattributes keeps launcher\compat
# byte for byte, which the launcher checks against its signed digest list.
param([Parameter(Mandatory)][string]$LarpExe)
$ErrorActionPreference = 'Stop'
$env:LARP_V06_V3_SHA256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $LarpExe).Hash.ToLower()
Write-Host "pinning bin\larp.exe $env:LARP_V06_V3_SHA256"
Push-Location (Split-Path $PSScriptRoot)
try {
    cargo build --release --locked -p larp-launcher --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw "cargo failed ($LASTEXITCODE)" }
} finally { Pop-Location; Remove-Item Env:LARP_V06_V3_SHA256 }
