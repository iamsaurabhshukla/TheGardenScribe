$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot

function Invoke-Checked([string]$Program, [string[]]$Arguments) {
  & $Program @Arguments
  if ($LASTEXITCODE -ne 0) {
    throw "$Program failed with exit code $LASTEXITCODE"
  }
}

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  throw 'Install Rust with rustup first: https://rust-lang.org/tools/install/'
}

Invoke-Checked 'cargo' @('fmt', '--check', '--manifest-path', 'app/Cargo.toml')
Invoke-Checked 'cargo' @('test', '--release', '--manifest-path', 'app/Cargo.toml')
Invoke-Checked 'cargo' @('build', '--release', '--manifest-path', 'app/Cargo.toml')

if (-not (Get-Command cargo-about -ErrorAction SilentlyContinue)) {
  Invoke-Checked 'cargo' @('install', '--locked', '--features', 'cli', 'cargo-about')
}
Push-Location app
try {
  Invoke-Checked 'cargo' @('about', 'generate', 'about.hbs', '-o', 'licenses.html')
} finally {
  Pop-Location
}

$makensis = Get-Command makensis.exe -ErrorAction SilentlyContinue
if ($makensis) {
  $makensisPath = $makensis.Source
} else {
  $makensisPath = Join-Path ${env:ProgramFiles(x86)} 'NSIS\makensis.exe'
}
if (-not (Test-Path $makensisPath)) {
  throw 'NSIS is missing. Install it with: winget install --exact --id NSIS.NSIS'
}
Invoke-Checked $makensisPath @('installer.nsi')

Write-Host "Executable: $PSScriptRoot\app\target\release\garden-scribe.exe"
Write-Host "Installer:  $PSScriptRoot\TheGardenScribe-Windows-x64-Setup.exe"
