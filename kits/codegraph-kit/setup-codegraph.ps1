# Pakai di project BARU:  powershell -ExecutionPolicy Bypass -File setup-codegraph.ps1 [-Path C:\path\project]
param([string]$Path = (Get-Location).Path)
$bin = "$env:LOCALAPPDATA\codegraph\current\bin"
if (-not (Get-Command codegraph -ErrorAction SilentlyContinue) -and -not (Test-Path "$bin\codegraph.cmd")) {
  Write-Host "Memasang CodeGraph (sekali saja)..."
  & "$PSScriptRoot\install.ps1"
}
$env:PATH = "$bin;$env:PATH"
codegraph install -t antigravity -l global -y   # sambungkan ke Antigravity (global, sekali saja)
Set-Location $Path
codegraph init .                                # indeks project ini
if (Test-Path .gitignore) { if (-not (Select-String -Path .gitignore -Pattern '^\.codegraph/' -Quiet)) { Add-Content .gitignore "`n.codegraph/" } }
Write-Host "Selesai. Restart Antigravity agar CodeGraph aktif."
