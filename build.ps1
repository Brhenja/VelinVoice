# build.ps1 - compila voz en release y deja el .exe en .\dist
$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "No encuentro cargo. Instala Rust desde https://rustup.rs"
}

cargo build --release
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

New-Item -ItemType Directory -Force -Path dist | Out-Null
Copy-Item "target\release\voz.exe" "dist\voz.exe" -Force
Write-Host "Listo: dist\voz.exe"
