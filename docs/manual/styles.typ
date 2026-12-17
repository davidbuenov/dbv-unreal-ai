// =============================================================================
// DBV Unreal AI — Estilos y componentes del Manual de usuario (Typst)
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// Todo el aspecto del manual vive aquí. Los capítulos solo invocan estas
// funciones semánticas para facilitar la traducción a ES / EN / ZH-CN.
//
// Modos de compilación (`--input version=...`):
//   - "usuario"    : el manual de la aplicación (por defecto).
//   - "formador"   : todo lo anterior + notas para quien imparte un taller o una clase, y su anexo.
//   - "produccion" : todo lo anterior + notas internas de autoría/capturas.
//
// Idiomas soportados por los componentes (`--input lang=...`):
//   - "es" (por defecto), "en", "zh-CN"

// ---------- Configuración por defecto (para previsualizar en DBV Typst Editor) ----------
// Cambia `version-previa` entre "usuario" | "formador" | "produccion" para previsualizar.
#let version-previa = "usuario"
#let lang-previo = "es"

#let version-doc = sys.inputs.at("version", default: version-previa)
#let lang-doc = sys.inputs.at("lang", default: lang-previo)
#let es-formador = version-doc == "formador" or version-doc == "produccion"
#let es-produccion = version-doc == "produccion"

// ---------- Paleta editorial (DBV Unreal AI) ----------
#let azul = rgb("#163A5F")        // Azul pizarra Unreal/DBV (títulos, estructura)
#let acento = rgb("#2563EB")      // Azul eléctrico (enlaces, botones, etiquetas)
#let teal = rgb("#0F766E")        // Verde azulado (consejos, flujos)
#let verde = rgb("#15803D")       // Verde (verificación, éxito, seguro)
#let naranja = rgb("#C2410C")     // Naranja (prácticas)
#let morado = rgb("#6D28D9")      // Morado (prompts de IA, recetas, generación)
#let rojo = rgb("#B91C1C")        // Rojo (alertas críticas y notas para formadores)
#let gris = rgb("#475569")        // Gris pizarra (subtítulos, metadatos)
#let gris-claro = rgb("#CBD5E1")  // Bordes sutiles
#let superficie = rgb("#F8FAFC")  // Fondo de tarjetas limpias

// ---------- Diccionario de textos de componentes (ES / EN / ZH-CN) ----------
#let ui-strings = (
  es: (
    theme-prefix: "Tema",
    objective: "En este tema",
    concept: "Concepto clave",
    prompt: "Prompt de ejemplo (copia y prueba)",
    activity: "Pruébalo",
    tip: "Recomendación práctica",
    warning: "Presta atención",
    tools: "Requisitos y herramientas",
    evidence: "Cómo saber que ha ido bien",
    deepen: "Para profundizar",
    since: "Posterior a la v0.10.0",
    teacher: "Nota para formadores",
    teacher-short: "Edición para formadores",
    production: "Nota de producción (interna)",
    figure: "Figura",
    screenshot: "Captura",
    edition-user: "MANUAL DE USUARIO",
    edition-teacher: "MANUAL DE USUARIO · EDICIÓN PARA FORMADORES",
    edition-prod: "EDICIÓN DE PRODUCCIÓN (INTERNA)",
    toc-title: "Índice de contenidos",
    footer-brand: "DBV Unreal AI · Manual de usuario",
    version-label: "Versión de la app",
    license-line: "Software libre y gratuito (Licencia MIT) · Comunidad Unreal Dev Málaga",
  ),
  en: (
    theme-prefix: "Chapter",
    objective: "In this chapter",
    concept: "Key concept",
    prompt: "Example prompt (copy & try)",
    activity: "Try it",
    tip: "Practical tip",
    warning: "Watch out",
    tools: "Requirements & tools",
    evidence: "How to know it worked",
    deepen: "Go deeper",
    since: "After v0.10.0",
    teacher: "Note for trainers",
    teacher-short: "Trainer edition",
    production: "Production note (internal)",
    figure: "Figure",
    screenshot: "Screenshot",
    edition-user: "USER MANUAL",
    edition-teacher: "USER MANUAL · TRAINER EDITION",
    edition-prod: "PRODUCTION EDITION (INTERNAL)",
    toc-title: "Table of contents",
    footer-brand: "DBV Unreal AI · User Manual",
    version-label: "App version",
    license-line: "Free and open source (MIT License) · Unreal Dev Community Málaga",
  ),
  "zh-CN": (
    theme-prefix: "第",
    objective: "本章目标",
    concept: "核心概念",
    prompt: "示例提示词（复制并尝试）",
    activity: "动手练习",
    tip: "实用建议",
    warning: "注意事项",
    tools: "前置条件与工具",
    evidence: "预期结果",
    deepen: "延伸阅读",
    since: "v0.10.0 之后新增",
    teacher: "讲师备注",
    teacher-short: "讲师版",
    production: "制作备注（内部）",
    figure: "图",
    screenshot: "截图",
    edition-user: "用户手册",
    edition-teacher: "用户手册 · 讲师版",
    edition-prod: "内部制作版",
    toc-title: "目录",
    footer-brand: "DBV Unreal AI · 用户手册",
    version-label: "应用版本",
    license-line: "免费开源（MIT 许可证）· Unreal Dev Community Málaga",
  ),
)

#let tr(key) = ui-strings.at(lang-doc, default: ui-strings.es).at(key, default: key)

// ---------- Etiquetas y elementos en línea ----------
#let etiqueta(texto, color) = box(
  fill: color.lighten(86%),
  stroke: 0.6pt + color.lighten(25%),
  inset: (x: 5pt, y: 2.2pt),
  radius: 3pt,
  baseline: 2pt,
)[#text(size: 7.5pt, fill: color.darken(22%), weight: "bold")[#texto]]

#let etiqueta-nivel(n) = {
  let c = if n == "Básico" or n == "Basic" { verde } else if n == "Intermedio" or n == "Intermediate" { acento } else { morado }
  etiqueta(n, c)
}

// Función que llega en la versión siguiente a la v0.10.0: todavía no está en la versión publicada.
#let nuevo = etiqueta(tr("since"), morado)

#let etiqueta-ue(v) = etiqueta(v, azul)
#let etiqueta-vista(v) = etiqueta(v, teal)

// Tecla de atajo (estilo keycap)
#let kbd(tecla) = box(
  fill: rgb("#F1F5F9"),
  stroke: (top: 0.6pt + rgb("#94A3B8"), left: 0.6pt + rgb("#94A3B8"), right: 0.6pt + rgb("#94A3B8"), bottom: 1.5pt + rgb("#64748B")),
  inset: (x: 4.5pt, y: 1.8pt),
  radius: 3pt,
  baseline: 1.5pt,
)[#text(font: ("Cascadia Code", "Consolas"), size: 8.2pt, weight: "bold", fill: rgb("#1E293B"))[#tecla]]

// Botón o control de la interfaz
#let boton(texto) = box(
  fill: rgb("#EFF6FF"),
  stroke: 0.6pt + rgb("#93C5FD"),
  inset: (x: 4.5pt, y: 1.8pt),
  radius: 3pt,
  baseline: 1.5pt,
)[#text(size: 8.5pt, weight: "semibold", fill: azul)[#texto]]

// Ruta de menú (ej. Edit → Plugins)
#let menu(..pasos) = {
  let items = pasos.pos()
  for (i, p) in items.enumerate() {
    if i > 0 [ #text(fill: gris)[▸] ]
    text(weight: "semibold", fill: rgb("#1E293B"))[#p]
  }
}

// ---------- Cajas semánticas ----------
#let caja(titulo, color, cuerpo, insignia: none, breakable: true) = block(
  width: 100%,
  breakable: breakable,
  inset: (x: 11pt, y: 9pt),
  radius: 4pt,
  fill: color.lighten(92%),
  stroke: (left: 3.5pt + color, top: 0.4pt + color.lighten(70%), right: 0.4pt + color.lighten(70%), bottom: 0.4pt + color.lighten(70%)),
  above: 0.9em,
  below: 0.9em,
)[
  #block(sticky: true, below: 0.35em)[
    #grid(
      columns: (1fr, auto),
      align: horizon,
      text(weight: "bold", fill: color.darken(18%), size: 8.8pt, tracking: 0.3pt)[#upper(titulo)],
      if insignia != none { etiqueta(insignia, color) } else { none },
    )
  ]
  #cuerpo
]

#let objetivo(cuerpo) = caja(tr("objective"), azul, cuerpo, breakable: false)
#let concepto(titulo, cuerpo) = caja(tr("concept") + ": " + titulo, azul, cuerpo)
#let consejo(cuerpo) = caja(tr("tip"), teal, cuerpo, breakable: false)
#let atencion(cuerpo) = caja(tr("warning"), rojo, cuerpo, breakable: false)
#let herramientas(cuerpo) = caja(tr("tools"), gris, cuerpo)
#let evidencia(cuerpo) = caja(tr("evidence"), verde, cuerpo, breakable: false)
#let profundiza(cuerpo) = caja(tr("deepen"), gris, cuerpo)

#let actividad(titulo, cuerpo) = caja(tr("activity") + ": " + titulo, naranja, cuerpo)

// Tarjeta específica de Prompt de IA
#let prompt(titulo: none, cuerpo) = block(
  width: 100%,
  breakable: false,
  inset: (x: 12pt, y: 9pt),
  radius: 5pt,
  fill: rgb("#F5F3FF"),
  stroke: (left: 3.5pt + morado, top: 0.5pt + rgb("#DDD6FE"), right: 0.5pt + rgb("#DDD6FE"), bottom: 0.5pt + rgb("#DDD6FE")),
  above: 0.85em,
  below: 0.85em,
)[
  #text(weight: "bold", fill: morado, size: 8.5pt, tracking: 0.3pt)[
    ✦ #upper(if titulo != none { titulo } else { tr("prompt") })
  ]
  #v(0.35em)
  #set text(size: 9.8pt, fill: rgb("#1E1B4B"))
  #set par(justify: false)
  #cuerpo
]

// Notas para formadores (visibles solo en las versiones formador y produccion)
#let guia-formador(titulo: none, cuerpo) = if es-formador {
  let heading-text = if titulo != none { tr("teacher") + " · " + titulo } else { tr("teacher") }
  block(
    width: 100%,
    breakable: true,
    inset: (x: 11pt, y: 9pt),
    radius: 4pt,
    fill: rgb("#FEF2F2"),
    stroke: (left: 4pt + rojo, top: 0.6pt + rgb("#FECACA"), right: 0.6pt + rgb("#FECACA"), bottom: 0.6pt + rgb("#FECACA")),
    above: 1em,
    below: 1em,
  )[
    #block(sticky: true, below: 0.35em)[
      #text(weight: "bold", fill: rojo, size: 8.8pt, tracking: 0.3pt)[▸ #upper(heading-text)]
    ]
    #set text(size: 9.6pt)
    #cuerpo
  ]
} else {
  none
}

// Notas internas de producción
#let produccion(cuerpo) = if es-produccion {
  caja(tr("production"), teal, cuerpo)
} else {
  none
}

// ---------- Tarjetas de resumen en rejilla ----------
#let tarjeta(titulo, color: azul, cuerpo) = block(
  width: 100%,
  breakable: false,
  inset: 9pt,
  radius: 5pt,
  fill: superficie,
  stroke: (top: 2.5pt + color, left: 0.5pt + gris-claro, right: 0.5pt + gris-claro, bottom: 0.5pt + gris-claro),
)[
  #text(weight: "bold", fill: color, size: 9.8pt)[#titulo]
  #v(0.25em)
  #set text(size: 9.2pt)
  #cuerpo
]

// ---------- Tablas estilizadas ----------
#let tabla(cols, ..celdas) = block(above: 0.7em, below: 0.9em)[
  #set text(size: 9.1pt)
  #set par(justify: false)
  #table(
    columns: cols,
    inset: (x: 7pt, y: 6pt),
    stroke: 0.5pt + gris-claro,
    fill: (x, y) => if y == 0 { azul.lighten(86%) } else if calc.odd(y) { white } else { rgb("#F8FAFC") },
    align: left + horizon,
    table.header(..celdas.pos().slice(0, cols.len())),
    ..celdas.pos().slice(cols.len()),
  )
]

// ---------- Imágenes: esquemas SVG y capturas ----------
#let figura(ruta, pie, ancho: 96%) = figure(
  block(
    inset: 6pt,
    radius: 5pt,
    fill: white,
    stroke: 0.5pt + gris-claro,
    image("images/" + ruta, width: ancho),
  ),
  caption: text(size: 8.8pt, fill: gris)[#pie],
  supplement: [#tr("figure")],
)

#let captura(ruta, pie, ancho: 92%) = figure(
  block(
    stroke: 0.8pt + rgb("#94A3B8"),
    radius: 5pt,
    clip: true,
    image("images/" + ruta, width: ancho),
  ),
  caption: text(size: 8.8pt, fill: gris)[#pie],
  supplement: [#tr("screenshot")],
)

// ---------- Cabecera de cada tema ----------
#let tema(numero, titulo, nivel: none, vistas: (), version-ue: none) = {
  pagebreak(weak: true)
  let marca = if numero == none {
    titulo
  } else if lang-doc == "zh-CN" {
    "第 " + str(numero) + " 章 · " + titulo
  } else {
    tr("theme-prefix") + " " + str(numero) + " · " + titulo
  }
  heading(level: 1)[#marca]
  let meta-items = ()
  if nivel != none { meta-items.push(etiqueta-nivel(nivel)) }
  if version-ue != none { meta-items.push(etiqueta-ue(version-ue)) }
  for v in vistas { meta-items.push(etiqueta-vista(v)) }
  if meta-items.len() > 0 {
    block(above: 0pt, below: 0.7em)[
      #for (i, item) in meta-items.enumerate() {
        if i > 0 { h(4pt) }
        item
      }
    ]
  }
}

// ---------- Portada moderna ----------
#let portada(titulo, subtitulo, app-version, fecha, autores) = {
  set page(margin: (x: 2.0cm, top: 1.4cm, bottom: 1.5cm), header: none, footer: none)
  // Franja superior de identidad
  rect(width: 100%, height: 6pt, fill: azul, radius: 3pt)
  v(0.7cm)

  grid(
    columns: (auto, 1fr),
    column-gutter: 14pt,
    align: horizon,
    image("images/logo.png", width: 2.2cm),
    [
      #etiqueta(tr("version-label") + " " + app-version + " · " + fecha, acento)
      #v(0.18cm)
      #text(size: 30pt, weight: "bold", fill: azul, tracking: -0.5pt)[#titulo]
    ],
  )

  v(0.4cm)
  text(size: 13pt, fill: gris, weight: "regular")[#subtitulo]

  v(0.55cm)
  // Insignia de edición
  if es-produccion {
    block(fill: teal.lighten(88%), stroke: 1pt + teal, inset: (x: 10pt, y: 5pt), radius: 4pt)[
      #text(size: 9.2pt, weight: "bold", fill: teal.darken(20%))[#tr("edition-prod")]
    ]
  } else if es-formador {
    block(fill: rgb("#FEF2F2"), stroke: 1.2pt + rojo, inset: (x: 10pt, y: 5pt), radius: 4pt)[
      #text(size: 9.2pt, weight: "bold", fill: rojo)[#tr("edition-teacher")]
    ]
  } else {
    block(fill: azul.lighten(90%), stroke: 1pt + azul, inset: (x: 10pt, y: 5pt), radius: 4pt)[
      #text(size: 9.2pt, weight: "bold", fill: azul)[#tr("edition-user")]
    ]
  }

  v(0.65cm)
  // Mosaico visual de capacidades cubiertas en el manual
  grid(
    columns: (1fr, 1fr),
    gutter: 8pt,
    tarjeta("Unreal Engine 5.8 / 5.9 y UEFN", color: azul)[
      Conexión nativa MCP, preparación reversible en 1 clic, más de 280 herramientas, edición C++/Python, bucle de compilación de Verse y publicación de islas.
    ],
    tarjeta("Cualquier IA, bajo tu control", color: acento)[
      Modelos locales (Ollama, LM Studio, llama.cpp), suscripciones (Claude Code, Antigravity, Codex, Copilot, Gemini) o claves de API.
    ],
    tarjeta("Generación 3D, Mundos, Audio y Animación", color: morado)[
      Tripo 3D, Gaussian Splats fotorrealistas con World Labs Marble, catálogo Fab, efectos SFX y animaciones por texto con Kimodo.
    ],
    tarjeta("MetaHumans, Convai y Caja Negra", color: teal)[
      Vestimenta procedural con Chaos Cloth, personajes conversacionales por voz, memoria del proyecto y telemetría de depuración en vivo.
    ],
  )

  v(0.65cm)
  // Captura destacada en portada
  align(center)[
    #block(
      stroke: 0.8pt + rgb("#94A3B8"),
      radius: 6pt,
      clip: true,
      image("images/01-conversacion-agente.png", width: 76%),
    )
  ]

  v(1fr)
  line(length: 100%, stroke: 0.6pt + gris-claro)
  v(0.25cm)
  grid(
    columns: (1fr, auto),
    align: bottom,
    [
      #text(size: 10pt, weight: "bold", fill: azul)[#autores]
      #linebreak()
      #text(size: 8.6pt, fill: gris)[#tr("license-line")]
    ],
    align(right)[
      #text(size: 8.6pt, fill: acento)[#link("https://davidbuenov.github.io/dbv-unreal-ai/")[davidbuenov.github.io/dbv-unreal-ai]]
      #linebreak()
      #text(size: 8.4pt, fill: gris)[#link("https://github.com/davidbuenov/dbv-unreal-ai")[github.com/davidbuenov/dbv-unreal-ai]]
    ],
  )
}

// ---------- Regla global del documento ----------
#let manual(titulo: "", autor: "", app-version: "", doc) = {
  set document(title: titulo, author: autor)
  set page(
    paper: "a4",
    margin: (x: 2.1cm, top: 2.4cm, bottom: 2.2cm),
    header: context {
      if counter(page).get().first() > 1 [
        #grid(
          columns: (1fr, auto),
          align: horizon,
          text(size: 8.2pt, fill: gris, weight: "semibold")[#titulo],
          text(size: 8.0pt, fill: if es-formador { rojo } else { gris })[
            #if es-formador [#tr("teacher-short") · ] #app-version
          ],
        )
        #v(-0.4em)
        #line(length: 100%, stroke: 0.4pt + gris-claro)
      ]
    },
    footer: context {
      if counter(page).get().first() > 1 [
        #line(length: 100%, stroke: 0.4pt + gris-claro)
        #v(-0.4em)
        #grid(
          columns: (1fr, auto),
          align: horizon,
          text(size: 8.0pt, fill: gris)[#tr("footer-brand") · Licencia MIT],
          text(size: 8.5pt, weight: "bold", fill: azul)[#counter(page).display("1 / 1", both: true)],
        )
      ]
    },
  )

  set text(
    font: ("Segoe UI", "Arial", "Noto Sans SC"),
    size: 10pt,
    lang: if lang-doc == "zh-CN" { "zh" } else { lang-doc },
    fill: rgb("#1E293B"),
  )
  set par(justify: false, leading: 0.66em, spacing: 0.85em)
  set heading(numbering: none)

  show heading.where(level: 1): it => block(above: 0pt, below: 0.7em, sticky: true)[
    #text(size: 19pt, weight: "bold", fill: azul)[#it.body]
    #v(2pt)
    #line(length: 100%, stroke: 1.6pt + azul)
  ]
  show heading.where(level: 2): it => block(above: 1.25em, below: 0.55em, sticky: true)[
    #text(size: 13pt, weight: "bold", fill: azul)[#it.body]
  ]
  show heading.where(level: 3): it => block(above: 0.95em, below: 0.4em, sticky: true)[
    #text(size: 10.8pt, weight: "bold", fill: teal)[#it.body]
  ]

  show raw.where(block: false): it => box(
    fill: rgb("#F1F5F9"),
    stroke: 0.4pt + rgb("#E2E8F0"),
    inset: (x: 3.5pt, y: 1.2pt),
    radius: 2.5pt,
    baseline: 1pt,
  )[#text(font: ("Cascadia Code", "Consolas"), size: 8.7pt, fill: rgb("#0F172A"))[#it]]

  show raw.where(block: true): it => block(
    width: 100%,
    breakable: true,
    fill: rgb("#0F172A"),
    inset: (x: 10pt, y: 8pt),
    radius: 4pt,
    above: 0.65em,
    below: 0.8em,
  )[#text(font: ("Cascadia Code", "Consolas"), size: 8.4pt, fill: rgb("#E2E8F0"))[#it]]

  set list(indent: 0.7em, body-indent: 0.5em, marker: text(fill: acento, weight: "bold")[▪])
  set enum(indent: 0.7em, body-indent: 0.5em)
  show link: set text(fill: acento)

  doc
}
