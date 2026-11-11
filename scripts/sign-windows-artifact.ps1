param(
  [Parameter(Mandatory = $true)]
  [string] $Path
)

if (-not (Test-Path $Path)) {
  Write-Error "missing artifact: $Path"
  exit 1
}

if (-not $env:WINDOWS_CERTIFICATE_BASE64) {
  Write-Host "[sign-win] skip — WINDOWS_CERTIFICATE_BASE64 not set"
  exit 0
}

if (-not $env:WINDOWS_CERTIFICATE_PASSWORD) {
  Write-Error "[sign-win] WINDOWS_CERTIFICATE_PASSWORD required with certificate"
  exit 1
}

$bytes = [Convert]::FromBase64String($env:WINDOWS_CERTIFICATE_BASE64)
[System.IO.File]::WriteAllBytes("cert.pfx", $bytes)

signtool sign `
  /f cert.pfx `
  /p $env:WINDOWS_CERTIFICATE_PASSWORD `
  /fd sha256 `
  /tr http://timestamp.digicert.com `
  /td sha256 `
  $Path

Remove-Item -Force cert.pfx
Write-Host "[sign-win] signed $Path"
