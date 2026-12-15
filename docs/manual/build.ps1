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
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
$MainFile = Join-Path $ManualDir "main.typ"

function Build-Edition([string]$Version, [string]$Name) {
    Write-Host "Compilando $Name..." -ForegroundColor Cyan
    typst compile $MainFile (Join-Path $OutDir $Name) --input version=$Version
    if ($LASTEXITCODE -ne 0) { throw "typst no pudo compilar $Name" }
}

Build-Edition "usuario" "DBV-Unreal-AI-Manual-ES.pdf"
if ($Formador) { Build-Edition "formador" "DBV-Unreal-AI-Manual-ES-Formador.pdf" }

Get-ChildItem $OutDir -Filter "*.pdf" | Select-Object Name, Length, LastWriteTime
