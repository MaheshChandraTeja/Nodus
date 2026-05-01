$ErrorActionPreference = "Stop"

$Root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$ReleaseDir = Join-Path $Root "release"
$BundleDir = Join-Path $Root "src-tauri\target\release\bundle\msi"

function Invoke-Checked {
  param(
    [string] $Command,
    [Parameter(ValueFromRemainingArguments = $true)]
    [string[]] $Arguments
  )

  & $Command @Arguments
  if ($LASTEXITCODE -ne 0) {
    throw "Command failed with exit code ${LASTEXITCODE}: $Command $($Arguments -join ' ')"
  }
}

New-Item -ItemType Directory -Force -Path $ReleaseDir | Out-Null

Push-Location $Root
try {
  Invoke-Checked pnpm exec tauri build --bundles msi

  $msi = Get-ChildItem -Path $BundleDir -Filter "*.msi" -File |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1

  if (-not $msi) {
    throw "No MSI artifact was produced in $BundleDir"
  }

  $destination = Join-Path $ReleaseDir $msi.Name
  Copy-Item -LiteralPath $msi.FullName -Destination $destination -Force
  Write-Host "MSI copied to $destination"
}
finally {
  Pop-Location
}
