<#
.SYNOPSIS
    Non-destructive Plug-and-Play Drop-In Installer for Leonida: Another Life (Free Public Edition) on VODKA.
.DESCRIPTION
    Deploys `xinput1_4.dll` (dynamic System32 XInput forwarder + bbc_mods.dll chain-loader),
    `mods\another_life.dll`, `data\another_life\catalog_public.json`, and `[another_life]` settings in `mods.ini`.
    NEVER modifies `vodka.exe`, `vodka-launcher.exe`, or any GTA VI game archive/executable files.
    Defaults to safe `-DryRun` verification mode unless `-VodkaDir` is explicitly passed without `-DryRun`.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $false)]
    [string]$VodkaDir = "",

    [Parameter(Mandatory = $false)]
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$RepoRoot   = Split-Path -Parent $PSScriptRoot
$ProxyDll   = Join-Path $RepoRoot "target\release\xinput1_4.dll"
$PluginDll  = Join-Path $RepoRoot "target\release\another_life.dll"
$CatalogSrc = Join-Path $RepoRoot "data\catalog_public.json"
$ConfigSrc  = Join-Path $RepoRoot "config\mods.ini"

$EffectiveDryRun = $DryRun.IsPresent -or [string]::IsNullOrWhiteSpace($VodkaDir)
$TargetRoot = if ([string]::IsNullOrWhiteSpace($VodkaDir)) { "<VODKA_DIR>" } else { $VodkaDir }

Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host " Leonida: Another Life (Free Public Edition) - VODKA Drop-In Installer" -ForegroundColor Cyan
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host (" Mode       : " + $(if ($EffectiveDryRun) { "DRY-RUN (Safe Verification - Zero Files Written)" } else { "LIVE DROP-IN INSTALL" }))
Write-Host (" Repo Root  : " + $RepoRoot)
Write-Host (" Target Dir : " + $TargetRoot)
Write-Host ""

$Artifacts = @(
    @{ Label = "XInput 1.4 Dynamic Proxy"; Path = $ProxyDll;   Dest = (Join-Path $TargetRoot "xinput1_4.dll") },
    @{ Label = "Another Life Public DLL "; Path = $PluginDll;  Dest = (Join-Path $TargetRoot "mods\another_life.dll") },
    @{ Label = "Public Edition Catalog  "; Path = $CatalogSrc; Dest = (Join-Path $TargetRoot "data\another_life\catalog_public.json") },
    @{ Label = "mods.ini Config Template"; Path = $ConfigSrc;  Dest = (Join-Path $TargetRoot "mods.ini") }
)

$MissingRequired = $false
foreach ($item in $Artifacts) {
    $exists = Test-Path -LiteralPath $item.Path
    $status = if ($exists) { "[FOUND]" } else { "[MISSING - run 'cargo build --release']" }
    if (-not $exists) {
        $MissingRequired = $true
    }
    Write-Host ("  {0} {1} : {2}" -f $status, $item.Label, $item.Path)
    Write-Host ("          -> {0}" -f $item.Dest)
}

Write-Host ""
Write-Host "Safety Guarantees:" -ForegroundColor Green
Write-Host "  - Zero modification to vodka.exe, vodka-launcher.exe, or GTA6.Xbox.v1.0.2.1 files."
Write-Host "  - Chain-loads bbc_mods.dll automatically if present beside vodka.exe."
Write-Host "  - Non-invasive JSON sidecar save at data\another_life\another_life_public_save.json."

if ($EffectiveDryRun) {
    Write-Host ""
    if ($MissingRequired) {
        Write-Warning "Dry-run noticed release DLLs are not built yet. Run 'cargo build --release' first."
    } else {
        Write-Host "[DRY-RUN OK] All release artifacts verified and ready for drop-in deployment." -ForegroundColor Green
    }
    exit 0
}

if ($MissingRequired) {
    throw "Cannot install: one or more build artifacts are missing. Run 'cargo build --release' first."
}

if (-not (Test-Path -LiteralPath $VodkaDir)) {
    throw "Target VodkaDir does not exist: $VodkaDir"
}

$VodkaExe = Join-Path $VodkaDir "vodka.exe"
if (-not (Test-Path -LiteralPath $VodkaExe)) {
    throw "vodka.exe not found in '$VodkaDir'. Refusing to install into an unverified directory."
}

$ModsDir = Join-Path $VodkaDir "mods"
$DataDir = Join-Path $VodkaDir "data\another_life"
New-Item -ItemType Directory -Force -Path $ModsDir | Out-Null
New-Item -ItemType Directory -Force -Path $DataDir | Out-Null

$DestProxy = Join-Path $VodkaDir "xinput1_4.dll"
$BackupProxy = Join-Path $VodkaDir "xinput1_4.dll.bak_pre_another_life"
if ((Test-Path -LiteralPath $DestProxy) -and (-not (Test-Path -LiteralPath $BackupProxy))) {
    Copy-Item -LiteralPath $DestProxy -Destination $BackupProxy -Force
    Write-Host "  [BACKUP] Preserved existing xinput1_4.dll -> xinput1_4.dll.bak_pre_another_life" -ForegroundColor Yellow
}

Copy-Item -LiteralPath $ProxyDll   -Destination $DestProxy -Force
Copy-Item -LiteralPath $PluginDll  -Destination (Join-Path $ModsDir "another_life.dll") -Force
Copy-Item -LiteralPath $CatalogSrc -Destination (Join-Path $DataDir "catalog_public.json") -Force

$DestIni = Join-Path $VodkaDir "mods.ini"
if (-not (Test-Path -LiteralPath $DestIni)) {
    Copy-Item -LiteralPath $ConfigSrc -Destination $DestIni -Force
    Write-Host "  [CONFIG] Created mods.ini with [another_life] configuration." -ForegroundColor Green
} else {
    $existingIni = Get-Content -LiteralPath $DestIni -Raw
    if ($existingIni -notmatch "\[another_life\]") {
        $templateIni = Get-Content -LiteralPath $ConfigSrc -Raw
        Add-Content -LiteralPath $DestIni -Value ("`r`n" + $templateIni)
        Write-Host "  [CONFIG] Appended [another_life] section to existing mods.ini." -ForegroundColor Green
    } else {
        Write-Host "  [CONFIG] Existing [another_life] section in mods.ini preserved." -ForegroundColor Green
    }
}

Write-Host ""
Write-Host "[INSTALL COMPLETE] Leonida: Another Life (Free Public Edition) deployed cleanly!" -ForegroundColor Green
