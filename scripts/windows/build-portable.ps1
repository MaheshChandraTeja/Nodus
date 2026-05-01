$ErrorActionPreference = "Stop"

$Root = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$ReleaseDir = Join-Path $Root "release"
$BundleDir = Join-Path $Root "src-tauri\target\release\bundle\nsis"
$AppExe = Join-Path $Root "src-tauri\target\release\nodus.exe"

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
  Invoke-Checked pnpm exec tauri build --bundles nsis

  $installer = Get-ChildItem -Path $BundleDir -Filter "*.exe" -File |
    Sort-Object LastWriteTime -Descending |
    Select-Object -First 1

  if (-not $installer) {
    throw "No NSIS EXE installer was produced in $BundleDir"
  }

  $installerDestination = Join-Path $ReleaseDir $installer.Name
  Copy-Item -LiteralPath $installer.FullName -Destination $installerDestination -Force

  if (Test-Path -LiteralPath $AppExe) {
    Copy-Item -LiteralPath $AppExe -Destination (Join-Path $ReleaseDir "Nodus-portable.exe") -Force
  }

  Write-Host "EXE copied to $installerDestination"
}
finally {
  Pop-Location
}
