# Build a portable Windows folder: double-click Mimo Studio.exe (no shell required).
# Requires: Rust 1.88+, MSVC build tools.

param(
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $Root

if (-not $SkipBuild) {
    Write-Host "Building release binary..."
    cargo build --release -p mimo-studio-native
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$Out = Join-Path $Root "dist\Mimo Studio"
if (Test-Path $Out) { Remove-Item -Recurse -Force $Out }
New-Item -ItemType Directory -Path $Out | Out-Null

$ExeSrc = Join-Path $Root "target\release\mimo-studio-native.exe"
$ExeDst = Join-Path $Out "Mimo Studio.exe"
Copy-Item $ExeSrc $ExeDst

$AssetsSrc = Join-Path $Root "assets"
$AssetsDst = Join-Path $Out "assets"
Copy-Item -Recurse $AssetsSrc $AssetsDst

@"
Mimo Studio — desktop schematic studio. Describe the board; AI drafts; you refine.

1. Double-click Mimo Studio.exe (keep the assets folder beside it)
2. Mimo Studio's AI and catalog services are configured by the product.
3. First launch may prepare the local database. AI/catalog features need internet access.

Your designs: %LOCALAPPDATA%\mimo-studio\
See docs/SETTINGS.md in the source repo for editor/export preferences.
"@ | Set-Content -Encoding UTF8 (Join-Path $Out "README.txt")

Write-Host ""
Write-Host "Ready: $Out"
Write-Host "Run: $ExeDst"
