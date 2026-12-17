// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Anexo técnico (edición de producción)
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-159
//
// Solo se incluye con `--input version=produccion`. La lista de herramientas NO se escribe a mano: sale de
// `data/herramientas-mcp.json`, que genera y comprueba el test de Rust `el_catalogo_del_manual_esta_al_dia`
// (`UPDATE_FIXTURES=1 cargo test --lib el_catalogo_del_manual` lo regenera).
#import "../styles.typ": *

#let catalogo = json("../data/herramientas-mcp.json")

#tema(none, "Anexo técnico · Cómo está hecha la app")

Este anexo es para quien desarrolla DBV Unreal AI o quiere entenderla por dentro. Explica por qué la app es *AI-native*: todo lo que hace la ventana lo puede hacer también la IA, con las mismas funciones y los mismos permisos.

== AI-native: una sola implementación, dos puertas

Cada capacidad de la app (importar a Unreal, generar un modelo, grabar una partida, revisar una isla…) está escrita *una vez*, en Rust, y se ofrece por dos puertas:

- *La ventana*, con sus botones, llama a esas funciones con comandos de Tauri.
- *La IA* las llama como *herramientas MCP*, con un nombre, una descripción para el modelo y un esquema de argumentos (`tool_specs`).

La IA integrada en la conversación usa las herramientas directamente; un agente externo (Claude Code, Cursor, Gemini CLI o un agente ACP lanzado por la app) arranca la misma aplicación con `--mcp` y las recibe por stdio, sin abrir ningún puerto de red. Por eso lo que añade una versión aparece a la vez en la ventana, en la conversación y en los agentes.

#figure(
  block(inset: 8pt, radius: 5pt, fill: white, stroke: 0.5pt + gris-claro, width: 100%)[
    #set text(size: 8.6pt)
    #let nodo(titulo, detalle, color: azul) = box(width: 100%, inset: 6pt, radius: 4pt, fill: color.lighten(88%), stroke: 0.8pt + color)[
      #align(center)[#text(weight: "bold", fill: color)[#titulo] \ #text(fill: gris)[#detalle]]
    ]
    #let flecha = align(center + horizon)[#text(size: 14pt, fill: gris)[→]]
    #grid(
      columns: (1fr, 0.25fr, 1fr, 0.25fr, 1fr, 0.25fr, 1fr),
      row-gutter: 6pt,
      nodo("IA integrada", "conversación de la app"), flecha, nodo("Herramientas de la app", "Rust: comandos y tool_specs", color: morado), flecha, nodo("MCP del editor", "Unreal 127.0.0.1:puerto · UEFN", color: teal), flecha, nodo("Editor y plugin", "toolsets de Epic · DBVUnrealAI", color: verde),
      nodo("Agente externo", "Claude Code, Cursor, ACP…"), flecha, nodo("dbv-unreal-ai --mcp", "el mismo código, por stdio", color: morado), [], [], [], [],
    )
    #v(4pt)
    #text(fill: gris)[Fuera del editor, las mismas herramientas llegan a la Biblioteca, Tripo, World Labs, Fab, Kimodo, la memoria del proyecto y la caja negra.]
  ],
  caption: text(size: 8.8pt, fill: gris)[Camino de una petición de la IA hasta el editor.],
  supplement: [#tr("figure")],
)

Reglas que valen en las dos puertas:

- *Solo lectura o con permiso.* Las herramientas que solo leen se ejecutan sin preguntar; las demás piden aprobación en la ventana (o en el cliente MCP del agente), enseñando qué van a hacer.
- *Validar antes de ejecutar.* El Python se comprueba contra la API del motor en marcha antes de correr; lo que no existe vuelve al modelo para que lo corrija.
- *Las descripciones son para el modelo.* Por eso están en inglés y dicen lo que la IA *no* debe afirmar (por ejemplo, que una isla está lista para publicar).
- *Con UEFN, solo lo que funciona allí.* El servidor ofrece las herramientas que no necesitan el plugin de Unreal y añade las de Verse, sesiones, recetas y publicación.

== Servicios MCP de la app

#let total = catalogo.total
#let lectura = catalogo.tools.filter(t => t.readOnly).len()
La app expone hoy *#total herramientas*: #lectura solo leen y #(total - lectura) piden aprobación. La lista sale del código; el resumen es la primera frase de la descripción que lee el modelo.

#let areas = ()
#for t in catalogo.tools { if not areas.contains(t.area) { areas.push(t.area) } }
#for area in areas {
  let propias = catalogo.tools.filter(t => t.area == area)
  heading(level: 3)[#area (#propias.len())]
  tabla(
    (1.75fr, 0.7fr, 0.55fr, 3fr),
    [*Herramienta*], [*Editor*], [*Permiso*], [*Qué hace*],
    ..propias.map(t => (
      // Un espacio de anchura cero tras cada «_» deja partir los nombres largos.
      text(size: 7.8pt, raw(t.name.replace("_", "_\u{200B}"))),
      text(size: 8.2pt, t.editor),
      if t.readOnly { text(size: 8.2pt, fill: verde)[Lee] } else { text(size: 8.2pt, fill: rojo)[Pide] },
      text(size: 8.2pt, lang: "en", t.summary),
    )).flatten(),
  )
}

== Dónde vive cada cosa

#tabla(
  (1.7fr, 3.3fr),
  [*Ruta*], [*Qué hay*],
  [`src-tauri/src/mcp_server.rs`], [El servidor `--mcp`: `tool_specs`, las herramientas de solo lectura y el reparto de cada llamada.],
  [`src-tauri/src/unreal/`], [Cliente MCP del editor (`mcp_client.rs`), preparación del proyecto, compilación, control de versiones, Kimodo y animación.],
  [`src-tauri/src/unreal/uefn/`], [UEFN: Verse, sesiones, recetas y publicación (`publish.rs`, `measure.rs`, `profiler.rs`, `publish_images.rs`); `fake_mcp.rs` simula UEFN en los tests.],
  [`src-tauri/src/sessions/`], [La caja negra: grabación, consultas y análisis.],
  [`src-tauri/src/fab/`, `library/`, `generation/`], [Fab, la Biblioteca y la generación con Tripo y World Labs.],
  [`src/ai/`], [El subsistema de IA genérico: bucle del agente (`agentLoop.js`), prompt (`context.js`), conversación y proveedores.],
  [`src/unreal/`], [Las herramientas tal como las ve la IA integrada (`unrealTools.js`, `uefn.js`, `fabTools.js`…) y las vistas de UEFN.],
  [`scripts/eval/`], [Evals con un modelo real y el editor simulado: Unreal, Verse, Fab, animación y publicación.],
  [`tests/fixtures/`], [Respuestas grabadas de Unreal y UEFN, anonimizadas, y las definiciones que comparten Rust y las evals.],
)

== Cómo probarlo

#tabla(
  (1.9fr, 3.1fr),
  [*Orden*], [*Qué comprueba*],
  [`npx vitest run`], [La interfaz y las herramientas de la IA, con jsdom (la suite entera; con un filtro a veces falla el runner).],
  [`cargo test --lib`], [El backend, contra los servidores simulados y los fixtures grabados.],
  [`cargo test --lib -- --ignored --nocapture`], [Las pruebas en vivo, con el editor abierto: solo leen salvo que el test diga lo contrario.],
  [`UPDATE_FIXTURES=1 cargo test --lib`], [Regenera las definiciones compartidas y este catálogo cuando cambian las herramientas.],
  [`node scripts/eval/publish-eval.mjs -- --model qwen3:8b`], [Una eval con Ollama: el mismo bucle, el mismo prompt y las mismas herramientas que la app.],
  [`typst compile main.typ --input version=produccion`], [Este manual con el anexo; las ediciones «usuario» y «formador» no lo incluyen.],
)

#consejo[
  *Al añadir una herramienta:* defínela en `tool_specs` de su módulo, decide si solo lee, añade su área en `manual_area` (el test falla si falta) y regenera los fixtures. La ventana, la conversación, los agentes y este anexo la verán a la vez.
]
