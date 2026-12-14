<#
.SYNOPSIS
    Non-destructive Uninstaller for Leonida: Another Life (Free Public Edition) from a VODKA directory.
.DESCRIPTION
    Removes `mods\another_life.dll`, `data\another_life\catalog_public.json`, and `xinput1_4.dll`
    (restoring `xinput1_4.dll.bak_pre_another_life` if present). Preserves user sidecar saves by default
    unless `-RemoveSaves` is passed. Defaults to `-DryRun` safe preview unless `-VodkaDir` is provided without `-DryRun`.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $false)]
    [string]$VodkaDir = "",

    [Parameter(Mandatory = $false)]
    [switch]$DryRun,

    [Parameter(Mandatory = $false)]
    [switch]$RemoveSaves
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$EffectiveDryRun = $DryRun.IsPresent -or [string]::IsNullOrWhiteSpace($VodkaDir)
$TargetRoot = if ([string]::IsNullOrWhiteSpace($VodkaDir)) { "<VODKA_DIR>" } else { $VodkaDir }

Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host " Leonida: Another Life (Free Public Edition) - VODKA Clean Uninstaller" -ForegroundColor Cyan
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host (" Mode         : " + $(if ($EffectiveDryRun) { "DRY-RUN (Safe Preview - Zero Files Removed)" } else { "LIVE UNINSTALL" }))
Write-Host (" Target Dir   : " + $TargetRoot)
Write-Host (" Remove Saves : " + $RemoveSaves.IsPresent)
Write-Host ""

$PluginTarget  = Join-Path $TargetRoot "mods\another_life.dll"
$CatalogTarget = Join-Path $TargetRoot "data\another_life\catalog_public.json"
$ProxyTarget   = Join-Path $TargetRoot "xinput1_4.dll"
$ProxyBackup   = Join-Path $TargetRoot "xinput1_4.dll.bak_pre_another_life"
$SaveDir       = Join-Path $TargetRoot "data\another_life"

Write-Host "Planned Actions:"
Write-Host "  - Remove $PluginTarget"
Write-Host "  - Remove $CatalogTarget"
Write-Host "  - Remove $ProxyTarget (and restore $ProxyBackup if present)"
if ($RemoveSaves.IsPresent) {
    Write-Host "  - Remove sidecar save directory $SaveDir"
} else {
    Write-Host "  - Preserve user sidecar save JSON files in $SaveDir"
}

if ($EffectiveDryRun) {
    Write-Host ""
    Write-Host "[DRY-RUN OK] Uninstall preview complete. Pass -VodkaDir <path> without -DryRun to apply." -ForegroundColor Green
    exit 0
}

if (-not (Test-Path -LiteralPath $VodkaDir)) {
    throw "Target VodkaDir does not exist: $VodkaDir"
}

foreach ($file in @($PluginTarget, $CatalogTarget)) {
    if (Test-Path -LiteralPath $file) {
        Remove-Item -LiteralPath $file -Force
        Write-Host "  [REMOVED] $file" -ForegroundColor Yellow
    }
}

if (Test-Path -LiteralPath $ProxyTarget) {
    Remove-Item -LiteralPath $ProxyTarget -Force
    Write-Host "  [REMOVED] $ProxyTarget" -ForegroundColor Yellow
}
if (Test-Path -LiteralPath $ProxyBackup) {
    Move-Item -LiteralPath $ProxyBackup -Destination $ProxyTarget -Force
    Write-Host "  [RESTORED] $ProxyBackup -> $ProxyTarget" -ForegroundColor Green
}

if ($RemoveSaves.IsPresent -and (Test-Path -LiteralPath $SaveDir)) {
    Remove-Item -LiteralPath $SaveDir -Recurse -Force
    Write-Host "  [REMOVED] $SaveDir" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "[UNINSTALL COMPLETE] VODKA directory restored cleanly." -ForegroundColor Green
