# Install Cost Projection for the current user and register it in the Start Menu.
# Usage: powershell -ExecutionPolicy Bypass -File packaging\install.ps1 [-Uninstall]
param([switch]$Uninstall)
$ErrorActionPreference = 'Stop'

$AppId = 'cost_projection'
$Root = Split-Path -Parent $PSScriptRoot
$CargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $HOME '.cargo' }
$Bin = Join-Path $CargoHome "bin\$AppId.exe"
$Shortcut = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Cost Projection.lnk'

if ($Uninstall) {
    Remove-Item -LiteralPath $Shortcut -Force -ErrorAction SilentlyContinue
    try { cargo uninstall $AppId } catch { }
    Write-Host "Uninstalled $AppId."
    exit 0
}

cargo install --path $Root --locked
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($Shortcut)
$link.TargetPath = $Bin
$link.WorkingDirectory = Split-Path -Parent $Bin
$link.Description = 'Project recurring costs and upcoming expenses'
$link.Save()

Write-Host "Installed $Bin"
Write-Host "Start Menu entry: $Shortcut"
