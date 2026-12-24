# Escribe en -Salida las notas de la versión indicada, tomadas de CHANGELOG.md.
param([Parameter(Mandatory)][string]$Version, [Parameter(Mandatory)][string]$Salida, [string]$Sha256)
$ErrorActionPreference = "Stop"
$texto = Get-Content CHANGELOG.md -Raw -Encoding utf8
$numero = [regex]::Escape($Version)
$notas = [regex]::Match($texto, "(?ms)^## \[$numero\][^\n]*\n(.*?)(?=^## \[|^\[|\z)").Groups[1].Value.Trim()
if (-not $notas) { throw "CHANGELOG.md no tiene un apartado con contenido para $Version" }
if ($Sha256) { $notas += "`n`n**SHA-256 de AClicker.exe:** ``$Sha256``" }
$notas | Set-Content -Encoding utf8 $Salida
$notas | Write-Host
