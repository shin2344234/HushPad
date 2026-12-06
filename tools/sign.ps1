# Signs a file with Azure Trusted Signing, then verifies it (D-013).
#
#   powershell -ExecutionPolicy Bypass -File tools\sign.ps1 <file>
#   powershell -ExecutionPolicy Bypass -File tools\sign.ps1 <file> -VerifyOnly
#
# Copied from release-kit's sign.ps1 in C:\working\cd mods. private\signing.json
# holds the endpoint, account and certificate profile, with no secrets, and must
# have no BOM. private\tools is the mods' copy of vpk's signing folder: use the
# signtool there, since the Windows SDK's signtool ignores the dlib. The
# credential is the Azure CLI login, so run `az login` first.
param(
    [Parameter(Mandatory)] [string] $Path,
    [switch] $VerifyOnly
)
$ErrorActionPreference = "Stop"
$root = Resolve-Path (Join-Path $PSScriptRoot "..")
$Path = (Resolve-Path $Path).Path
$metadata = Join-Path $root "private\signing.json"
$dlib = Join-Path $root "private\tools\Azure.CodeSigning.Dlib.dll"
$signtool = Join-Path $root "private\tools\signtool.exe"
foreach ($f in @($metadata, $dlib, $signtool)) {
    if (-not (Test-Path -LiteralPath $f)) { throw "Missing $f. Copy private\signing.json and private\tools from a Crimson Desert mod." }
}
$bom = [IO.File]::ReadAllBytes($metadata) | Select-Object -First 3
if ($bom.Length -ge 3 -and $bom[0] -eq 0xEF -and $bom[1] -eq 0xBB -and $bom[2] -eq 0xBF) {
    throw "$metadata has a UTF-8 BOM and the dlib will refuse it."
}
if (-not $VerifyOnly) {
    Write-Host "Signing $Path"
    & $signtool sign /fd SHA256 /tr http://timestamp.acs.microsoft.com /td SHA256 /dlib $dlib /dmdf $metadata $Path
    if ($LASTEXITCODE -ne 0) { throw "signtool sign failed ($LASTEXITCODE). If it mentions credentials, run 'az login'." }
}
Write-Host "Verifying $Path"
$out = & $signtool verify /pa /v $Path 2>&1
if ($LASTEXITCODE -ne 0) { $out | Write-Host; throw "signtool verify failed ($LASTEXITCODE)." }
$out | Where-Object { $_ -match 'Issued to: Seth|Successfully verified|Timestamp' } | ForEach-Object { Write-Host "  $($_.ToString().Trim())" }
