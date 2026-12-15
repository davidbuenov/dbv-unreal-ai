# =============================================================================
# DBV Unreal AI — Compila el manual de usuario (Typst)
# Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
# Licensed under the MIT License. See LICENSE for details.
# Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
# =============================================================================

param(
    # Genera tambien la edicion con notas para impartir un taller
    [switch]$Formador
)

$ErrorActionPreference = "Stop"
$ManualDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$OutDir = Join-Path $ManualDir "dist"
$MainFile = Join-Path $ManualDir "main.typ"

function Build-Edition([string]$Version, [string]$Out) {
    Write-Host "Compilando $Out..." -ForegroundColor Cyan
    typst compile $MainFile $Out --input version=$Version
    if ($LASTEXITCODE -ne 0) { throw "typst no pudo compilar $Out" }
}

# El manual se sube al repositorio: lo enlazan el README y la web
Build-Edition "usuario" (Join-Path $ManualDir "DBV-Unreal-AI-Manual-ES.pdf")
if ($Formador) {
    New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
    Build-Edition "formador" (Join-Path $OutDir "DBV-Unreal-AI-Manual-ES-Formador.pdf")
}
