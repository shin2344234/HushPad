# Builds the release exe and the installer. The installer lands in
# installer\Output\hushpad-setup-<version>.exe.
#
#   powershell -ExecutionPolicy Bypass -File tools\build-installer.ps1
#
# Needs Inno Setup 6: winget install JRSoftware.InnoSetup
# Signs both files with tools\sign.ps1, which needs `az login`. -NoSign skips it.
param([switch] $NoSign)
$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..")

$iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) { throw "Inno Setup 6 isn't installed. Run: winget install JRSoftware.InnoSetup" }

# The first version line in Cargo.toml is the package's.
$version = (Select-String (Join-Path $root "Cargo.toml") -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value

Push-Location $root
try {
    cargo build --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    # D-013: sign the exe before the installer packs it, then the installer.
    if (-not $NoSign) { & (Join-Path $PSScriptRoot "sign.ps1") "target\release\hushpad.exe" }
    & $iscc "/DAppVersion=$version" "installer\hushpad.iss"
    if ($LASTEXITCODE -ne 0) { throw "ISCC failed" }
    if (-not $NoSign) { & (Join-Path $PSScriptRoot "sign.ps1") "installer\Output\hushpad-setup-$version.exe" }
} finally {
    Pop-Location
}
