// =============================================================================
// DBV Unreal AI — Manual de usuario (Documento principal Typst)
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// Compilar desde docs/manual/ (o abrir directamente en DBV Typst Editor):
//   Manual de usuario:
//     typst compile main.typ DBV-Unreal-AI-Manual-ES.pdf
//   Edición para formadores (añade notas para impartir un taller y su anexo):
//     typst compile main.typ DBV-Unreal-AI-Manual-ES-Formador.pdf --input version=formador
//
// Solo existe en español. Para traducirlo, ver README.md.

#import "styles.typ": *

#let app-version = "v0.10.0"
#let fecha-edicion = "Diciembre 2026"
#let autores = "David Bueno Vallejo y David Bueno Carmona"

#show: manual.with(
  titulo: "DBV Unreal AI — Manual de usuario",
  autor: autores,
  app-version: app-version,
)

#portada(
  "DBV Unreal AI",
  "La guía completa de la aplicación: conectar tu IA con Unreal Engine 5.9, 5.8.4 y UEFN, y crear modelos 3D, mundos, sonido y animaciones sin perder el control de tu proyecto",
  app-version,
  fecha-edicion,
  autores,
)

#pagebreak()

// Índice de contenidos
#block(below: 0.65em)[
  #text(size: 17pt, weight: "bold", fill: azul)[#tr("toc-title")]
  #v(2pt)
  #line(length: 100%, stroke: 1.5pt + azul)
]
#{
  set text(size: 8.7pt)
  set par(leading: 0.45em, spacing: 0.32em)
  show outline.entry.where(level: 1): it => {
    v(0.28em, weak: true)
    strong(text(fill: azul, it))
  }
  outline(title: none, depth: 2, indent: 1.1em)
}

// Capítulos en español (la carpeta `es/` sirve de plantilla para una traducción)
#include "es/00_bienvenida.typ"
#include "es/01_instalacion.typ"
#include "es/02_proyecto_conexion.typ"
#include "es/03_conectar_ia.typ"
#include "es/04_conversacion_control.typ"
#include "es/05_fab_biblioteca.typ"
#include "es/06_generacion_assets.typ"
#include "es/07_metahumans_convai.typ"
#include "es/08_animaciones_kimodo.typ"
#include "es/09_plan_memoria_cajanegra.typ"
#include "es/10_uefn_verse.typ"
#include "es/11_publicar_isla.typ"
#include "es/12_mcp_externo_ajustes.typ"
#include "es/13_referencia.typ"

// Anexo para quien imparte un taller: solo en la edición para formadores
#if es-formador { include "es/90_anexo_taller.typ" }

// Anexo técnico (REQ-159): solo en la edición de producción
#if es-produccion { include "es/95_anexo_tecnico.typ" }
