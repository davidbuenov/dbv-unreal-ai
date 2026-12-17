---
# Frontmatter de la fase vigente: v0.9.0 (REQ-138..REQ-144, §23). El de la v0.7.0 está en el historial de git.
dependencies:
  - dbv-specs-ops 3.3.1 y dbv-tauri-starter template-v0.6.0, en carpetas hermanas
  - UE 5.9.0 final (CL 61469031) y Visual Studio para recompilar las DLL del plugin
  - UEFN 44.00 con DBVUnrealAITest abierto y el MCP encendido (S184 y S185)
  - Proyecto de pruebas PruebaUnreal59
risks:
  - "R-69..R-73 de SPECIFICATIONS.md, y además:"
  - "parse_build da 'sin errores' con la respuesta de UEFN 44 -> se corrige en la misma rebanada que is_uefn (S185)"
  - "La carpeta del Launcher nuevo contiene credenciales -> solo se abre installations.jsonl (S183)"
  - "Las firmas de Verse en UEFN 44 no se han visto -> prueba en vivo antes de escribir código (S184)"
rollback_strategy: >
  Un commit por rebanada (S180..S190). Se conservan las fuentes y los nombres antiguos (LauncherInstalled.dat,
  toolsets de la 43.10, DLL de la 5.8), así que revertir una rebanada no afecta a las demás.
---

# Plan de implementación — DBV Unreal AI v0.1 → v0.2

> **Modo:** Orquestador (nueva aplicación, decenas de ficheros).
> **Aprobación:** el usuario autorizó el 2026-10-24 encadenar `/plan` → `/build` → `/test` → `/code-simplify`
> sin preguntas intermedias; las decisiones tomadas sin él están en `memory.md` (ADR «sin el usuario»).

## 1. Decisiones de este plan

| # | Decisión | Motivo |
| --- | --- | --- |
| D1 | **P-05 Distribución:** v0.1 compila en GitHub Actions para Windows, macOS (universal) y Linux (AppImage/deb) en cada tag, y crea un **Release de GitHub en borrador**. Tiendas (Microsoft Store, Homebrew) y auto-actualización, en v0.2. | Gate de app nativa del MASTER_PROMPT; la firma y las tiendas necesitan cuentas del usuario. |
| D2 | **P-06 Base de conocimiento:** la **referencia sintáctica** se obtiene **del motor en marcha** con dos herramientas de solo lectura del toolset DBV (`describe_python_api`, `validate_python`), exactas para la versión y el proyecto del usuario y sin redistribuir nada de Epic. Las **guías conceptuales** se buscan en la base local de MCPCLiente si el usuario indica su carpeta (`index_guides.json`); la app no incluye documentación de Epic. | R-15; mejor que el stub `unreal.py` porque no exige activar el «Developer Mode» ni reiniciar. |
| D3 | **REQ-26 en el editor:** el análisis del Python (AST + resolución de `unreal.X.y` + detección de obsoletos por docstring) corre **dentro de Unreal** como herramienta de solo lectura que recibe el código como **dato** y nunca lo ejecuta. Si el proyecto aún no tiene el toolset DBV (p. ej. solo el C++ de DBVMCPFirst), el mismo validador se envía por `RunPython` (es código fijo de la app). | Exactitud de versión; sin parser de Python en Rust ni JS. |
| D4 | **Bucle de herramientas:** al modelo se le ofrecen las **meta-herramientas** de Epic (`unreal_list_toolsets`, `unreal_describe_toolset`, `unreal_call_tool`) más atajos propios (`unreal_run_python`, `unreal_scene_summary`, generación, biblioteca, guías), no las 282 herramientas aplanadas. | Contexto pequeño (R-08); nombres válidos para Gemini. El aplanado se usa solo en el MCP propio para clientes que no entienden toolsets. |
| D5 | **Clasificación lectura/modificación (REQ-12):** por **lista blanca** de prefijos de nombre de herramienta (`get`, `list`, `find`, `describe`, `exists`, `is_`, `can_`, `capture`, `search`, `count`, `validate`, `read_file`…); **todo lo demás es modificación**. El servidor de Epic no publica `annotations`. | Fallo seguro: lo desconocido pide permiso. |
| D6 | **MCP propio (REQ-20):** `dbv-unreal-ai --mcp [--project <.uproject>]` por stdio. Las herramientas con coste exigen `confirm_cost: true` y respetan el tope de gasto guardado en la app; la confirmación humana la pone el cliente MCP (Claude Code pide permiso por herramienta). | Sin canal con la app abierta en v0.1 (superficie de ataque menor). |
| D7 | **Procesos del editor:** crate `sysinfo` (MIT) para leer los procesos `UnrealEditor*` y su línea de comandos (ruta del `.uproject`). | Multiplataforma sin invocar shells. |
| D8 | **Variante C++ del toolset:** se entrega como plantilla (`unreal-plugin/DBVUnrealAICpp/`) con el registro en `OnPostEngineInit`, **sin compilar** en esta sesión. | Compilar exige UBT y cerrar el editor del usuario; queda como verificación pendiente. |

## 2. Slices (cada uno ≤ ~50 líneas por paso en `task.md`; un commit por slice)

1. **S1 · Andamiaje** — copiar el código de dbv-tauri-starter, renombrar identidad (DBV Unreal AI, `com.davidbuenov.dbv-unreal-ai`, crate `dbv_unreal_ai`), cabeceras con el copyright de los dos autores, retirar la demo de notas; `cargo test` y Vitest en verde.
2. **S2 · Descubrimiento (REQ-01, REQ-03)** — `src-tauri/src/unreal/discovery.rs`: `.uproject` (EngineAssociation, módulos, plugins), instalaciones de Epic (`LauncherInstalled.dat`), procesos del editor, puerto MCP del proyecto, proyectos recientes de la app.
3. **S3 · Cliente MCP (REQ-02)** — `unreal/mcp_client.rs`: `initialize` + `Mcp-Session-Id`, `notifications/initialized`, `tools/list`, `tools/call`; JSON o SSE; `list_toolsets` en texto; `describe_toolset` JSON-en-texto; desenvolver `returnValue`; tiempo límite; reconexión. Tests con servidor HTTP simulado y fixtures; test en vivo `#[ignore]`.
4. **S4 · Toolset DBV en Python (REQ-06, REQ-25, REQ-26)** — `unreal-plugin/DBVUnrealAI/` (plugin de solo contenido): `run_python` (transacción, stdout/stderr), `validate_python`, `describe_python_api`, `get_project_info`, `get_scene_summary`. Tests Python puros (fuera de UE, con un `unreal` simulado) + **spike en vivo** (registrar, llamar, desregistrar).
5. **S5 · Diagnóstico y preparación (REQ-04, REQ-05)** — `unreal/prepare.rs`: comprobaciones, plan de cambios con diff, copia de seguridad, aplicar, revertir. Tests sobre proyectos temporales.
6. **S6 · Herramientas de Unreal en el bucle y permisos (REQ-10, REQ-12, REQ-13, REQ-26)** — `src/unreal/unrealTools.js`, `src/unreal/permissions.js`, tarjeta de aprobación; integración en `aiApp.js` (herramientas extra y prompt de sistema de Unreal).
7. **S7 · Tripo v3 y biblioteca (REQ-15, REQ-17, RNF-04)** — `generation/tripo.rs` (tarea, sondeo, descarga inmediata, coste), `library/mod.rs` (catálogo JSON, ficheros, miniatura), clave en el llavero.
8. **S8 · Enviar a Unreal (REQ-19)** — importación con `StaticMeshTools.import_file` en `/Game/DBV/Generated/<nombre>`, colocación con `SceneTools.add_to_scene_from_asset` delante de la cámara y `set_actor_folder` en `DBV/Generated`.
9. **S9 · MCP propio (REQ-20, REQ-11)** — modo `--mcp` por stdio con puente aplanado a Unreal, biblioteca, generación y guías; paso de servidores MCP a los agentes ACP en `session/new`.
10. **S10 · Interfaz (REQ-08, REQ-14, REQ-24, DESIGN.md)** — barra lateral (Proyecto · Conversación · Generar · Biblioteca · Ajustes), píldora de conexión, lista de preparación, registro de acciones, ES/EN.
11. **S11 · CI y documentación (D1)** — `.github/workflows/build.yml`, README/CHANGELOG, `docs/IA.md`.

## 3. Verificación

- `cargo test` (Rust), `npm run test:ai` (Vitest), tests Python del toolset (`python -I -m unittest`), `dbv-lint.py --changed`.
- En vivo contra el editor del usuario **solo lectura** + registro temporal del toolset DBV (se desregistra).
- Lo que NO se verifica en esta sesión (queda anotado): compilar la variante C++, la preparación sobre un proyecto real con reinicio del editor, una generación real de Tripo (créditos), macOS y Linux.

## 4. Ampliación v0.1.x (REQ-27..REQ-33, tras la primera prueba del usuario, 2026-10-24)

> **Aprobación:** el usuario pidió estas mejoras el 2026-10-24 («tenemos que mejorar mucho el mcp de tripo…»); se construyen por slices con un commit cada una y revisión posterior.

### Architect Review (resumen)

- **Evidencia:** conversación de Claude Code («esta herramienta no lo expone»), `mcp_server.rs` (solo `generate_3d_model`), `generation/commands.rs` (el gasto y los trabajos viven en memoria del proceso de la ventana), jupiterBueno2 `DatosTecnicos.md` §13.1 (rig y retarget verificados, costes medidos).
- **Adversario:** «*dos procesos (ventana y `--mcp`) comparten la biblioteca pero NO el estado de los trabajos ni el gasto*: añadir una consola y un tope de gasto sin resolverlo mostraría datos falsos». → **D9.**
- **Riesgo 2:** las variantes multiplican el coste → la confirmación y el tope usan el total (n × coste); si el total no cabe, no se lanza ninguna.
- **Riesgo 3:** imagen → modelo, rig y retarget no se pueden verificar sin gastar créditos del usuario → proveedor simulado en tests y **marcado «sin verificar» en `task.md`** hasta una prueba real con su confirmación.
- **Confianza:** alta en S12–S14 y S16 (mecánica conocida), media en S15 (visor sin bundler) y baja-media en el envío a Unreal de esqueletos y animaciones (S17): requiere probar con un GLB riggeado real.

| # | Decisión | Motivo |
| --- | --- | --- |
| D9 | **Núcleo de trabajos compartido:** `generation/jobs.rs` escribe un fichero por trabajo en `<datos>/jobs/<id>.json` (escritura atómica) con la petición enviada (sin clave), estado, progreso, `task_id`, créditos, entrada resultante y registro de eventos. Lo usan la ventana y el subproceso `--mcp`; la ventana los lee cada ~1,5 s. El gasto de la sesión es la suma de los créditos de los trabajos iniciados desde `session.json` (lo escribe la ventana al arrancar). | Un solo camino para consola, tarjeta viva en la conversación y tope de gasto, sin canal entre procesos. |
| D10 | **Lógica en Rust, dos superficies:** las herramientas se definen una vez y se exponen por el MCP propio (`mcp_server.rs`) y, para el asistente integrado, por comandos Tauri que `generationTools.js` solo adapta. Las descripciones dicen qué no hacen y cuál usar. | Evita que la IA integrada y el agente vean herramientas distintas (lo que provocó el hallazgo). |
| D11 | **Biblioteca:** ubicación en `generation.json` (`libraryDir`), el mismo fichero que lee `--mcp`; el índice sigue siendo `library.json` (compartible con otras apps). Importar = copiar al interior de la biblioteca, nunca referenciar fuera. | Que mover o borrar el original no rompa la entrada. |
| D12 | **Visor 3D:** Three.js (MIT) copiado en `src/vendor/three/` (módulo + `GLTFLoader` + `OrbitControls`) con un mapa de importación; sin red; carga perezosa. | Offline-first (RNF-01) y sin bundler. |

### Slices

12. **S12 · Trabajos, consola y progreso (REQ-27, REQ-28, REQ-29)** — `generation/jobs.rs` (D9), consola en Generar, tarjeta viva en la conversación para trabajos de agentes, variantes 1–4 con coste total, nombres (parámetro obligatorio, propuesta con la IA conectada o heurística).
13. **S13 · Biblioteca: ubicación e importación (REQ-30)** — `libraryDir` en Ajustes (con copia opcional), `library_import` (ficheros y carpetas), `library_rename`, abrir carpeta.
14. **S14 · Superficie completa de Tripo en el MCP (REQ-33, REQ-16)** — imagen → modelo, `animations/rig`, `animations/retarget`; herramientas `image_to_3d_model`, `rig_model`, `animate_model`, `generation_jobs`. Proveedor simulado.
15. **S15 · Visor 3D (REQ-31)** — D12; en Biblioteca y en la conversación antes de enviar a Unreal; miniatura propia.
16. **S16 · Referencias adjuntas (REQ-32)** — adjuntar imágenes y documentos en la conversación (multimodal si el modelo lo admite) y en Generar (imagen → modelo).
17. **S17 · Esqueletos y animaciones en Unreal (REQ-16, REQ-19)** — importar el GLB riggeado como Skeletal Mesh y los clips como Animation Sequence con ese esqueleto; spike con un modelo real.

## 5. v0.2.0 (SPECIFICATIONS.md v1.4, 2026-10-26)

> **Modo:** Orquestador (siete requisitos nuevos o concretados, decenas de ficheros, datos sensibles: claves de World Labs y de MCPs de terceros, firma del actualizador).
> **Aprobación:** el usuario acordó el alcance (P-07) y autorizó encadenar `/plan` tras `/spec` en su ausencia. **`/build` necesita su aprobación explícita de este plan**; las decisiones tomadas sin él están en `memory.md` (ADR-V020-001).

### Architect Review

- **Builder:** REQ-34..REQ-38 sobre un núcleo en Rust (`project_memory/`) con una sola definición de herramientas para el asistente y el MCP propio (como D10); REQ-18 sobre el núcleo de trabajos de Tripo (D9); REQ-40 y REQ-13 como herramientas del toolset DBV; REQ-07 cambiando el estado central; REQ-21 con un cliente MCP genérico; REQ-39 con el plugin oficial de Tauri.
- **Adversario 1 — `memory.md` con dos escritores:** la ventana y el subproceso `--mcp` de un agente pueden proponer a la vez, y el usuario puede editar el fichero a mano o hacer `git pull` entre la propuesta y el «Guardar». Escribir la propuesta tal cual pisaría lo nuevo. → **D13:** toda edición lleva el hash del texto sobre el que se calculó; si no coincide al aplicar, falla y se recalcula. Escritura atómica (temporal + renombrado).
- **Adversario 2 — «Revertir preparación» y la carpeta `dbv-unreal-ai/`:** `revert` borra cualquier fichero que no existía al preparar (`prepare.rs:376`). Si la memoria se creara en «Preparar», revertir borraría meses de decisiones. → Fuera de «Preparar» (ya en REQ-34) y un test que prepara, escribe la memoria y revierte. REJECTED-03.
- **Adversario 3 — «Deshacer este turno» y el historial de deshacer:** la spec original pedía comparar títulos de transacción, pero Python no los ve. `unreal.ToolsetLibrary` solo da `get_active_undo_count()` y `undo_transaction()` (`ToolsetRegistry/ToolsetLibrary.h:129,144`). Además, `UTransBuffer` descarta del principio las transacciones viejas cuando llena su memoria (`TransBuffer.h:96-121`) y el agente ACP modifica el editor desde otro proceso, que la ventana no ve. → **D15:** contador al empezar y al terminar el turno (válido para los tres niveles); se deshace solo si al pulsar sigue igual; si el búfer se recortó, el contador no cuadra y se niega. R-18 corregido en la spec. REJECTED-02.
- **Adversario 4 — `spz_urls` de World Labs y el plugin de splats:** la documentación no define las claves de `spz_urls`, y ningún plugin de splats tiene verificada una importación por Python en 5.8 (XGrids LCC lista 5.8 y SPZ, pero solo describe C++, Blueprint y consola; NanoGS dice 5.6+ y PLY). → **D18:** se guardan todas las URL de `spz_urls` tal cual vengan; la importación automática de splats queda tras un spike (S18) y, si falla, los splats se quedan en la biblioteca con una guía. REQ-18 se cumple igualmente (escala y colisión).
- **Adversario 5 — Un MCP de terceros y el tope de Gemini:** nombres `<servidor>__<herramienta>` con caracteres no válidos, o 200 herramientas de un servidor, desbordan el contexto de un modelo local (R-08). → **D20:** se normalizan los nombres (`[A-Za-z0-9_]`, ≤ 64) y el usuario activa servidores por proyecto. Por encima de 40 herramientas, se ofrecen por *tool search* (`<servidor>__list` / `__call`) como con Unreal.
- **Evidencia:** `SPECIFICATIONS.md` §3.7 (REQ-34 «Fuera de Preparar»), REQ-40, R-18; `src-tauri/src/unreal/prepare.rs:363-388`; `UE_5.8/Engine/Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Public/ToolsetRegistry/ToolsetLibrary.h`; `EditorToolset/.../toolsets/programmatic.py:764-830` (Epic usa el mismo contador para deshacer); `docs.worldlabs.ai/api/reference/worlds/get.md` y `/api/pricing.md`; caché de MCPCLiente: `CaptureViewport` no publica `outputSchema`; `src-tauri/src/lib.rs:39` (el agente recibe `--mcp --port` pero no `--project`, imprescindible para REQ-38).
- **Resolución:** D13–D21 y los spikes en vivo de S18 antes de construir lo que depende del editor (captura, deshacer, importar un mundo).
- **Confianza:** `edge_cases="medium"` (splats y cielo con el panorama dependen de spikes), `security="medium"` (stdio de terceros y memoria versionada, mitigados), `concurrency="medium"` (dos escritores de memoria y dos editores a la vez, cubiertos con D13 y D17). Ningún eje en `low`.

### Decisiones

| # | Decisión | Motivo |
| --- | --- | --- |
| D13 | **Memoria en Rust (`src-tauri/src/project_memory/`):** lectura tolerante del formato (secciones por `## `, tareas por casilla), edición por búsqueda y sustitución o «añadir a la sección X» con **hash base**, escritura atómica, confinamiento a `<proyecto>/dbv-unreal-ai/{memory,task}.md` (ruta canónica, sin enlaces que salgan) y detector de secretos (`sk-`, `sk-ant-`, `tsk_`, `AIza`, `ghp_`, `Bearer `, `Authorization:`, bloques PEM). Resumen ≤ ~600 tokens calculado en Rust. Comandos IPC `memory_*`. | Un solo sitio que decide qué se escribe, para la ventana y para `--mcp`; los dos procesos comparten fichero, no memoria (lección de la v0.1). |
| D14 | **Comprobaciones de tareas (REQ-37):** el criterio se analiza en Rust (`done when: asset exists /Game/...`) y se ejecuta con **código fijo de la app** (función `check_task(kind, arg)` del toolset DBV 0.3.0; si el proyecto aún tiene un toolset antiguo, el mismo código se envía por `RunPython`, como D3). Nunca código de la IA. `no errors in log` usa `LogsToolset` de Epic si está; si no, «no se puede comprobar». | «El estado del editor es el juez» sin abrir una puerta a ejecutar Python arbitrario como criterio. |
| D15 | **Deshacer un turno:** al empezar y terminar cada turno que pudo modificar el editor, la app guarda `get_active_undo_count()`. «Deshacer» llama a `undo_turn(expected, n)` del toolset, que comprueba el contador y deshace `n` veces o no hace nada. Los assets importados durante el turno (resultados de `import_model`/`import_world`) se ofrecen para borrar con una tarjeta aparte. | Ver el adversario 3; mismo patrón que `_TransactionScope` de Epic. |
| D16 | **La IA ve el viewport:** `unreal_capture_viewport` llama a `EditorAppToolset.CaptureViewport` (S18 averigua si devuelve ruta o base64), reduce la imagen y la entrega: al asistente integrado como **mensaje de usuario con imagen** inmediatamente después del resultado de la herramienta (todos los proveedores con visión admiten imágenes de usuario; no todos en resultados de herramienta), y a los agentes como contenido `image` de MCP. Se ofrece solo si el modelo tiene visión (detección de REQ-32). | Un camino que vale para Anthropic, OpenAI, Gemini y Ollama sin depender de cada API. |
| D17 | **Varias instancias (REQ-07):** `state.connections` (mapa por `.uproject`) + `activeProject`; el getter `state.connection` sigue devolviendo la activa, así que las vistas no cambian. Comprobación de identidad (`get_project_info`) **al abrir cada sesión MCP y tras cada reconexión**, no en cada llamada: la sesión es por puerto y un cambio de editor la invalida. La preparación propone el primer puerto libre desde 8000 que no use otro proyecto conocido. El `--mcp` del agente recibe `--project`. | Cambio mínimo en las vistas; misma garantía que comprobar en cada llamada sin añadir una ida y vuelta (0,7 s) por herramienta. |
| D18 | **World Labs (`generation/worldlabs.rs`):** cliente sobre el núcleo de trabajos (D9); `marble-1.1` por defecto y `marble-1.0-draft` como «borrador»; tabla de precios del 2026-10-26 en un solo sitio (`catalog.rs`); descarga al terminar de miniatura, panorama, `collider_mesh_url`, `full_res_mesh_url`/`hq_mesh_url` si vienen y todas las `spz_urls`; `semantics_metadata` en la entrada. Operación aparte `export_world_mesh` (3.500 créditos) con su confirmación. Imagen de referencia en `data_base64` con la misma lista blanca y el mismo tope que Tripo. Clave en el llavero (`worldlabs`). **Envío a Unreal:** `import_world` en el toolset (colisionador por Interchange como `import_model`, escala `metric_scale_factor × 100` y `ground_plane_offset`, colisión compleja como simple). Cielo: spike en S18 (TextureCube desde el panorama long-lat o esfera con material sin luz); si ninguno funciona, el panorama entra como textura y se dice. Splats: ver adversario 4. | Reutiliza consola, tarjeta viva, tope de gasto y biblioteca; los precios reales evitan que la tarjeta de coste mienta (una malla HQ cuesta más que dos mundos). |
| D19 | **Vista Plan y planificar (REQ-36):** vista nueva `src/app/planView.js`; `project_tasks_propose` recibe tareas con `generation: [{tool, variants}]` y la app calcula el coste con la tabla de D18 y la de Tripo. Las acciones del usuario en el panel escriben directamente con hash base (D13). | El modelo no inventa precios; una sola tabla. |
| D20 | **MCPs de terceros (`src-tauri/src/ai/mcp_hub.rs`):** cliente stdio (JSON-RPC por línea, las reglas de stdio de REQ-20) y HTTP (generalizando `unreal/mcp_client.rs`). Configuración en `<config>/mcp_servers.json` (sin secretos); cabeceras y variables secretas en el llavero (`mcp:<servidor>:<nombre>`). Nombres normalizados; tool search por encima de 40 herramientas. A los agentes ACP se les pasan en `session/new` (stdio siempre; HTTP solo si el agente anuncia `mcpCapabilities.http`). | Ver el adversario 5; el usuario ve y confirma el comando (R-19). |
| D21 | **Actualizador (REQ-39):** `tauri-plugin-updater` + `tauri-plugin-process`; `createUpdaterArtifacts` y `includeUpdaterJson: true` en `release.yml` **solo si existe el secreto** `TAURI_SIGNING_PRIVATE_KEY` (paso que ajusta `tauri.conf.json` en CI); endpoint `https://github.com/davidbuenov/dbv-unreal-ai/releases/latest/download/latest.json` (solo apunta a Releases publicadas, nunca a borradores). Sin clave pública configurada, la app no comprueba. En Linux sin `APPIMAGE` (instalación `.deb`), solo avisa y enlaza. «Omitir esta versión» se guarda en los ajustes. | Gate de app nativa: la CI de la v0.1 (D1) no cambia salvo los artefactos firmados; la clave la genera el usuario (P-08). |

| D22 | **Splats de cualquier origen (REQ-41, añadido el 2026-10-26):** capa de **adaptadores** (`splat_adapters`): cada uno sabe detectarse en el proyecto, qué formato acepta y cómo importar y colocar. Primero el plugin de terceros que instale el usuario (P-09); en paralelo, spike de un plugin **propio de solo contenido sobre Niagara** (P-10: la app convierte el splat a texturas de datos y el toolset crea el sistema y el material por Python). Un rasterizador propio en C++ queda fuera de la v0.x. | Lo que importa al usuario es «arrastrar un splat y que funcione»; los adaptadores aíslan a la app de qué plugin lo pinta, y el propio quitaría la dependencia y el problema de licencias (R-12). |

**Gate de app nativa:** se mantiene D1 (Windows, macOS universal y Linux en GitHub Actions, Release en borrador que se publica a mano), con artefactos de actualización firmados desde que exista la clave (D21).

### Slices (un commit por slice; los pasos en `task.md`, ≤ ~50 líneas cada uno)

- **S18 · Verificación con el usuario y spikes en vivo** *(requiere al usuario: gasta créditos y necesita el editor abierto)* — Tripo real: texto → modelo, imagen → modelo, rig y una animación, comparando `credits_consumed` con la estimación; personajes en el motor (S17, `pumuki_anim_dance_01.glb`). Spikes: salida de `CaptureViewport`; `get_active_undo_count`/`undo_transaction` alrededor de `run_python`; importar un `collider_mesh` y un panorama de World Labs (un mundo `marble-1.0-draft`, 230 créditos, con su permiso); el plugin de splats elegido en un proyecto de prueba. Los hallazgos se anotan en `memory.md` antes de S25–S28.
- **S19 · Memoria: núcleo (REQ-34)** — D13 en Rust con tests sobre proyectos temporales: confinamiento, secretos, hash base, formato tolerante, resumen, y el test «preparar → escribir memoria → revertir → la memoria sigue».
- **S20 · Memoria en la conversación (REQ-34, REQ-35)** — «Activar memoria del proyecto» en Proyecto; ficha de contexto con el resumen; preámbulo de los agentes; herramientas `project_memory_read`/`project_memory_propose`; tarjeta «¿Guardar…?»; botón «Recordar»; `--project` en el `--mcp` del agente.
- **S21 · Vista Plan (REQ-36)** — D19: vista, edición en el panel, «Planificar» con `project_tasks_propose` y coste calculado, «Hacer esta tarea».
- **S22 · Tareas comprobadas (REQ-37)** — D14: criterios, `check_task` en el toolset 0.3.0 y alternativa por `RunPython`, estado en la vista; tests con el editor simulado.
- **S23 · Memoria en el MCP propio (REQ-38)** — las cinco herramientas con una sola definición y el test de paridad entre superficies.
- **S24 · Varias instancias (REQ-07)** — D17: estado, selector en la píldora, identidad por sesión, puerto libre al preparar.
- **S25 · La IA ve el viewport (REQ-13)** — D16, según lo que diga S18.
- **S26 · Deshacer un turno (REQ-40)** — D15: contadores por turno en los tres niveles, `undo_turn`, botón y tarjeta de borrado de importados.
- **S27 · World Labs: generación (REQ-18)** — D18: cliente, trabajos, biblioteca con entradas «mundo», `generate_world` y `export_world_mesh` en las dos superficies, pestaña en Generar, saldo, World Labs simulado.
- **S28 · World Labs → Unreal (REQ-18)** — `import_world`, escala y suelo, cielo y splats según S18; visor 3D del colisionador en la biblioteca.
- **S29 · MCPs de terceros (REQ-21)** — D20: Ajustes, cliente stdio/HTTP, asistente integrado y ACP, permisos.
- **S30 · Actualizador (REQ-39)** — D21: plugin, franja de aviso, Ajustes, CI condicionada al secreto; prueba con una Release de prueba cuando exista la clave.
- Después: `/test` (incluida la eval de memoria de §8), `/code-simplify` y `/ship` v0.2.0.

### Verificación

- `cargo test`, `npm run test:ai`, tests Python del toolset, banco E2E y `dbv-lint.py --changed`, como en la v0.1.
- Evals de §8 con `--prompt full`: «recuerda que…» → tarjeta y cero escrituras sin aceptar; una convención guardada se respeta en una conversación nueva; una tarea solo acaba hecha si su comprobación pasa.
- Sin el usuario no se puede verificar: gasto real (Tripo, World Labs), el editor abierto (S18, S25, S26, S28), la firma del actualizador (P-08), macOS y Linux reales.

---

## 7. Plan v0.2.2 — Selección Dinámica de Modelo y Nivel de Razonamiento en Agentes CLI (REQ-47)

### S38 · Comando de consulta dinámica de modelos de agentes (`commands.rs`, `detect.rs`, `acp.rs`)
- Nuevo comando Tauri `ai_list_agent_models(agent_id: String) -> Result<Vec<String>, AiError>`.
- Introspección dinámica del CLI con timeout estricto (1.5 s).
- Catálogo para Antigravity CLI garantizando modelos modernos: `gemini-3.8-flash` (mínimo), `gemini-3.8-pro`, `gemini-3.8-flash-lite`.
- Catálogo para Claude Code (`claude-3-7-sonnet-latest`, `claude-3-5-sonnet-latest`, etc.), Copilot, Gemini CLI y Codex.
- Soporte en `Connection` y `AgentSpec` para `model` y `reasoning_effort` (`off`, `low`, `medium`, `high`).
- Inyección de flags `--model <model>` y parámetros de reasoning en `acp.rs`.

### S39 · Interfaz de configuración inline en modal de conexión (`connectWizard.js`, `ai.css`, `translations.js`)
- Botón de engranaje ⚙️ (`ai-agent-settings-btn`) en cada fila de agente conectado/activo.
- Despliegue de tarjeta de ajustes (`ai-agent-settings-panel`) con selectores de Modelo y Razonamiento.
- Guardado reactivo con `aiSaveConnection` y actualización en caliente de la conexión activa.
- Textos bilingües (ES/EN) en `translations.js`.


## 8. Plan v0.2.3 — Conexión a IAs común a todas las apps DBV (REQ-48, REQ-49)

Fuente: `dbv-tauri-starter` `template-v0.4.0` (ADR-036 del starter). Cada paso se verifica con `node scripts/sync-ai.mjs --check ../dbv-unreal-ai` desde el starter.

### S40 · Framework 3.1.0 → 3.2.0
- Plantillas `IA*.template.md`, `AI_DESKTOP_ARCHITECTURE.md`, `MASTER_PROMPT.md`, `UPGRADE_PROMPT.md` y `Framework Version` (manifiesto v3.2.0).

### S41 · Guía común (REQ-48)
- Mover lo propio de Unreal (MCP propio que recibe el agente, tarjeta de Tripo, permisos, imágenes, uso desde otros agentes) debajo de la marca `<!-- dbv-ia:fin-guia-comun` en `docs/IA.md` y `docs/IA.en.md`.
- `sync-ai.mjs --apply`: ficheros canónicos (detección, conexiones, ACP, asistente, `acpSession.js`, `backend.js`, `guide.js`, `markdown.js` y sus tests), `docs/IA*.md` y `src/ai/guideContent.js`.
- Pestaña *Guía de IAs* del Centro de Ayuda (`F1`): pinta la guía común con `renderGuide()` en vez de su texto propio.

### S42 · Puntos de integración que avisa `[REVISAR]`
- Traducciones nuevas (ES/EN): `ai.agentNoAcp`, `ai.agentSigningIn`, `ai.guideTitle`, `ai.copy` y las que pida el script.
- `aiApp.js`: `onAuthenticate` en `createAcpSession` (aviso de inicio de sesión).
- `ai.css`: estilos `.ai-guide` y ✕ de las fichas de contexto.

### S43 · Trazabilidad propia (R-24)
- Test propio de la app que cita REQ-09, REQ-11, REQ-20, REQ-47, REQ-48 y REQ-49 sobre lo que Unreal añade (servidores MCP que recibe el agente, guía con la sección de Unreal).

### S44 · Verificación y entrega
- Vitest, `cargo test`, `dbv-lint.py --changed` y prueba en la app real (Conectar una IA, guía, agentes).
- Versión 0.2.3 (package.json, package-lock.json, Cargo.toml, Cargo.lock, tauri.conf.json), CHANGELOG, notas de versión, README, web, `task.md`, `memory.md`; commit, push y tag `v0.2.3`.

## 9. Plan v0.3.0 — memoria con varias entradas, contexto acotado, biblioteca visible y Convai (REQ-50..REQ-57, RNF-08)

> **Modo:** Orquestador (más de 20 ficheros entre Rust y JS). **Aprobación:** el usuario aprobó el 2026-10-31 todas
> las mejoras del análisis y autorizó encadenar `/spec` → `/plan` → `/build` en su ausencia. Las decisiones D22–D30
> se tomaron sin él y quedan para revisar (ADR del 2026-10-31 en `memory.md`).

### Architect Review (resumen; el debate completo se imprimió en la conversación)

- **REQ-51:** si la prueba de consumo se mide contra respuestas inventadas, el 50 % no significa nada. Se graban del editor real (`DBVUnrealAITest1`, 2026-10-31): `list_toolsets`, `describe_toolset` de `EditorAppToolset` (23 KB), `NiagaraToolset_System` (306 KB) y de los dos toolsets de Convai. La línea base de la v0.2.4 se calcula con su mismo formateo (JSON entero), conservado como función de test.
- **REQ-53:** `%USERPROFILE%\Documents` no es la carpeta Documentos si OneDrive la redirige. Se usa `dirs::document_dir()`, que pregunta a Windows por la carpeta conocida. Sin carpeta Documentos (servicio, Linux mínimo), se mantiene `<datos>/library`.
- **REQ-53, concurrencia:** la ventana y un `--mcp` pueden arrancar a la vez y migrar los dos. `merge_from` ya toma el cerrojo de la biblioteca de destino y deduplica por `id`, y la marca `library_migrated` se escribe después. Una doble migración no duplica nada.
- **REQ-57:** con Python, un `ConvaiObjectComponent` añadido a una *instancia* de actor puede no guardarse con el nivel ni deshacerse. Spike de escritura al principio de S56 (`SubobjectDataSubsystem`); si falla, la zona se crea como `Note` con nombre y la IA lo explica (Convai no la verá), y se registra en REJECTED.
- **REQ-55, seguridad:** leer `DefaultEngine.ini` deja la clave en memoria. La función devuelve solo booleanos, no guarda el valor y un test con una clave falsa comprueba que no aparece en la salida ni en el log.

### Decisiones (sin el usuario, para revisar)

| # | Decisión | Motivo |
| --- | --- | --- |
| D22 | El formato compacto de `describe_toolset` y el tope se implementan en Rust (MCP propio) y en JS (asistente), con **un fichero de referencia común** (`tests/fixtures/compact/`) que deben producir los dos. | Una definición verificable sin añadir un comando IPC nuevo ni tocar el banco e2e. |
| D23 | El uso de herramientas se anota en `<datos>/tool-usage.jsonl` (una línea por llamada: hora, pid, proyecto, herramienta, bytes, recortado), que rota a los 512 KB. La ventana suma las líneas de su proyecto entre el inicio y el fin del turno (`tool_usage_since`). | Es el mismo patrón que los trabajos (estado compartido = ficheros, lección del 2026-10-24). |
| D24 | La biblioteca por defecto es `dirs::document_dir()/DBV Unreal AI/Library`, con el nombre fijo en inglés; en el código no hay más opción porque la ruta debe ser la misma para la ventana y el `--mcp`. | REQ-53; la memoria del proyecto también va en inglés. |
| D25 | Qué ficheros se envían (modelo, splat, colisión) lo decide `library::send_plan` en Rust, que usa el MCP. La ventana conserva `sendToUnreal.js`, y un test de paridad con las mismas entradas exige la misma elección. Se ajusta el texto de REQ-54. | Mover el envío de la ventana a Rust es un refactor arriesgado sin el editor delante. |
| D26 | El log de RNF-08 es un módulo propio (`logging.rs`, sin crates nuevos) que limpia todo lo que tenga forma de clave antes de escribir. | Superficie mínima. |
| D27 | Convai: lo que se ve en ficheros (plugin, motor, sesión, git) lo detecta Rust (`unreal/convai.rs`, comando `convai_status`); lo que necesita el editor (toolsets, guías) lo comprueba la vista con `listToolsets` y `ListSkills`. | El diagnóstico funciona con el editor cerrado. |
| D28 | Una zona es un actor `Note` (su `text` guarda la descripción) con etiqueta `DBV_Zone_<Nombre>`, tag `dbv_zone`, carpeta `DBV/Zones` y, si existe la clase, un `ConvaiObjectComponent` con `object_entry.name`, `description` y `acceptance_radius`. El código Python lo fija la app y los datos viajan en hexadecimal, como las comprobaciones de tareas (REQ-37). | Sin recompilar el toolset C++. `Note` lleva texto propio, así que las zonas se listan también sin Convai. |
| D29 | Aceptar la tarjeta de zonas es la aprobación (como el plan, REQ-36). Se ejecuta con el `run_python` del toolset, dentro de su transacción, y por eso «Deshacer este turno» lo revierte. | Coherente con REQ-12 y REQ-40. |
| D31 | *(Añadida en `/build`.)* Si Documentos está dentro de OneDrive, la biblioteca va a `<carpeta de usuario>/DBV Unreal AI/Library` (`paths::library_folder`). La creación y la migración se hacen en el arranque (`begin_session`, `mcp_server::run`), nunca en `config_from_args`, que llaman los tests. | Una prueba copió 1,9 GB a la carpeta de OneDrive del equipo de desarrollo. |
| D32 | *(Añadida a petición del usuario, 2026-10-31.)* Los personajes de Convai (nombre, Character ID, nota) se guardan en `<config>/convai-characters.json`, no en el llavero ni en el proyecto: el ID no es secreto, vale para cualquier proyecto y el `--mcp` lo lee igual que los ajustes de generación. | Como Tripo y World Labs en la interfaz, pero sin clave (REJECTED-07). |
| D30 | Las herramientas de `ConvaiToolset.*` siguen la lista blanca de D5 (todas son de modificación); su tarjeta de aprobación y el pie del turno añaden el aviso de R-27. | Fallo seguro. |

### Slices (un commit por slice; los pasos en `task.md`)

1. **S45 · Memoria con varias entradas (REQ-50)** — `project_memory/tools.rs` (esquema `entries`, informe por entrada, compatibilidad con `section`/`entry`); `memory.js` (`propose` en lista, tarjeta con filas, sin `alreadyProposed`); `app.js`; textos del prompt, del botón «Recordar» y de las traducciones; tests en Rust y Vitest.
2. **S46 · Tope y `describe_toolset` compacto (REQ-51.1–.3, .6)** — `unreal/compact.rs` (`RESULT_LIMIT`, `clip`, `compact_toolset`); caché de toolsets en `McpServer`; `unrealTools.js` con el mismo formato; ficheros de referencia y fixtures grabadas; descripciones y preámbulo.
3. **S47 · `unreal_scene_summary` en el MCP y capturas ligeras (REQ-51.4–.5)** — `mcp_server.rs`; `capture.rs` (`detail`); comando `unreal_capture_viewport` con `detail`; `unrealTools.js`.
4. **S48 · Medición visible (REQ-51.7)** — `tool_usage.rs` (anotar, rotar, sumar); comando `tool_usage_since`; contador al pie del turno (agente y asistente); simulador e2e.
5. **S49 · Prueba de consumo (REQ-51.8)** — test de Rust: guion fijo contra un editor HTTP simulado con las fixtures; línea base v0.2.4 contra v0.3.0, ≥ 50 % menos.
6. **S50 · Aviso de accesos duplicados (REQ-52)** — `unreal/duplicates.rs` (`.mcp.json`, `.cursor/mcp.json`, `.gemini/settings.json`, `.codex/config.toml`, bloque `Convai primer`); en el estado del proyecto; franja en la vista Proyecto; línea en el preámbulo del agente.
7. **S51 · Biblioteca en Documentos (REQ-53)** — `paths.rs` (`default_library_dir`); `GenerationSettings.library_migrated`; `library::ensure_ready` (crear + migrar) en el arranque de la ventana y del `--mcp`; «Abrir carpeta» crea si falta; nota de migración en Ajustes.
8. **S52 · Splats desde el MCP (REQ-54)** — `library::send_plan`; `mcp_server::send_to_unreal` con `load_gaussian_splat` y colisión; test de paridad con `sendToUnreal.js`.
9. **S53 · Log rotativo y diagnóstico (RNF-08)** — `logging.rs`; líneas en el arranque, importar, enviar y conectar; «Copiar diagnóstico» con rutas y las últimas 50 líneas.
10. **S54 · Convai: detección (REQ-55)** — `unreal/convai.rs` y `convai_status`; sección en la vista Proyecto con las comprobaciones en vivo.
11. **S55 · Convai en la conversación (REQ-56)** — bloque en `unrealPrompt` y en el preámbulo del agente; aviso en la tarjeta de aprobación y en Deshacer; sugerencia «Haz que este MetaHuman hable con Convai».
12. **S56 · Zonas del nivel (REQ-57)** — spike de escritura; `zones/` (especificaciones, código Python fijo, MCP y asistente); tarjeta de zonas; tests.
14. **S58 · Personajes de Convai en Ajustes (REQ-58)** — `convai_characters.rs` (cargar, validar, guardar de forma atómica, especificación de `convai_characters`), comandos `convai_characters_list`/`convai_characters_save`, herramienta en el MCP y en el asistente (paridad), tarjeta Convai en Ajustes, reglas de Convai con la lista de personajes.
15. **S59 · Tutorial de Convai en F1 (REQ-59)** — pestaña Convai (ES/EN) en `helpModal.js`, enlaces desde Ajustes y desde la vista Proyecto, `docs/IA*.md`.
13. **S57 · Textos y documentación** — traducciones ES/EN, ayuda F1 (Unreal), `docs/IA*.md` debajo de la marca (Convai, consumo), CHANGELOG ES/EN.

### Verificación

- `cargo test`, `npx vitest run`, tests de Python, `dbv-lint`, banco e2e (lección del 2026-10-29: en el `/test` de cada versión).
- En vivo contra `DBVUnrealAITest1`: describir Niagara por el MCP (< 12.000 caracteres), sección Convai en ✓, crear y deshacer tres zonas, enviar un `.ply` por el MCP.
- Lo que solo puede comprobar el usuario: un personaje Convai que habla en Play y va a una zona; la MSIX en un equipo limpio.

## 10. Plan de la ampliación de la v0.3.0 — splats por GPU y pendientes adelantados (REQ-61..REQ-64, REQ-18, REQ-22, REQ-23, REQ-25)

> **Modo:** Orquestador (C++ con shaders, Rust, JS, Python; decenas de ficheros).
> **Aprobación:** el usuario aprobó el plan el 2026-10-31 («adelante»), con un commit y la actualización del estado tras cada slice.

### Architect Review (resumen; el debate completo se imprimió en la conversación)

- **Evidencia:**
  - `DbvGaussianSplatSceneProxy.cpp:58`: tope de 262.144 y ordenación en la CPU en cada fotograma.
  - `DbvPlyReader.cpp`: antes leía con `LoadFileToArray` en un `TArray<uint8>`.
  - `Engine/Public/GPUSort.h:52`: `ENGINE_API int32 SortGPUBuffers(FRHICommandList&, FGPUSortBuffers, …)`.
  - `Engine/Public/SceneViewExtension.h:222`: `SubscribeToPostProcessingPass`.
  - `ToolsetRegistry/AgentSkill.cpp:35`: `GetDerivedClasses(UAgentSkill::StaticClass())`, así que basta una clase C++ derivada.
  - `LiveCodingToolset.h`: `static FString CompileLiveCoding()`.
  - `MCPCLiente/.../knowledge/index_guides.json`: 3.374 guías y 5.294 fragmentos con URL y palabras clave.
- **Adversario:** las **capturas de la app (REQ-13)** salen de `EditorAppToolset.CaptureViewport`. Si esa captura renderiza sin la pasada de tonemap, los splats compuestos tras el tonemap no aparecerían en lo que ve la IA. Además, **9.975.598 splats a 30 fps** obligan a ordenar unos 10 M de claves por vista, y el editor puede tener varias vistas abiertas.
- **Respuesta:**
  - El spike S61 solo se da por bueno si el splat de prueba se ve en el viewport, en PIE **y en una captura de la app**. Si la captura no pasa por el tonemap, esas vistas tendrán un camino que dibuja antes del postproceso.
  - Contra el coste: se ordenan solo los visibles (descarte por frustum y opacidad), con claves de 32 bits y la radix del motor. Se mide con `stat GPU` en S67; si no llega a 30 fps, se baja el presupuesto por defecto.
- **Confianza:**
  - Requisitos: **alta**.
  - Arquitectura del render: **media**. `SortGPUBuffers` dentro de RDG y la profundidad tras el tonemap no se habrán verificado hasta S61.
  - Verificación: **media**, porque necesita reinicios del editor con el usuario.
  - REQ-22: **media**, porque `CompileLiveCoding` es experimental.
  - REQ-25: **baja** para «Construir índice», que no se construye sin la decisión del usuario sobre P-13; **alta** para leer una carpeta local.

### Decisiones (para aprobar)

| # | Decisión | Motivo |
| --- | --- | --- |
| D33 | **Composición tras el tonemap.** Una extensión de vista (`FSceneViewExtensionBase`) suscrita a `EPostProcessingPass::Tonemap`. Los splats se mezclan sobre la imagen ya tonemapeada, en espacio de pantalla, que es donde se entrenan los 3DGS. La profundidad se prueba en el píxel contra `SceneDepth`, convirtiendo las UV de la resolución de render a la de salida. | El color sale igual que en la captura y no se toca la exposición del proyecto. XGrids, en cambio, pone `r.DefaultFeature.AutoExposure 0` para todo el proyecto (visto en el log). |
| D34 | **Datos en la GPU, subidos una sola vez:** posición (`float3`), covarianza 3D (6 × `half`), color base y opacidad (4 × `half`) y, si los hay, SH de grado 1 a 3 (45 × `half`). Son 32 o 122 B por splat; la iglesia ocupa unos 1,2 GB. | Cabe en 12 GB, y la covarianza se calcula al cargar, no en cada fotograma. |
| D35 | **Por vista y por nube, tres pasos:** (1) un compute descarta por frustum y opacidad y calcula la cónica 2D, el radio, el color con los SH según la dirección de vista y la clave de profundidad; (2) se ordena con `SortGPUBuffers` del motor (radix, clave y valor de 32 bits); (3) se dibujan quads instanciados que leen el índice ordenado. Si `SortGPUBuffers` no encaja en RDG, se usa una radix propia de 4 pasadas de 8 bits. | La ordenación del motor ya está probada con partículas y no hay que mantener una propia. |
| D36 | **Presupuesto de VRAM:** por defecto, el 40 % de la memoria de vídeo dedicada; se cambia con `dbv.Splat.VRAMBudgetMB`. Si un splat no cabe, primero se quitan los SH y después se eligen los más visibles (opacidad × área). | REQ-61 y REQ-62; R-29. |
| D37 | **En la CPU, una estructura de arrays empaquetada** (`FDbvSplatCloud`, un `TArray64` por campo, ya en el formato de la GPU). Los lectores la llenan directamente y se libera tras subirla. Desaparece `FDbvGaussianPoint`, que llevaba un `TArray` por punto (10 M de reservas de memoria). | Menos memoria y menos tiempo de carga. Corrige de raíz el `SetNumUninitialized`. |
| D38 | **Varias nubes y visibilidad:** la extensión lleva un registro en el hilo de render por escena (`FSceneInterface`). Cada proxy se da de alta al crear sus recursos y de baja al destruirlos. Se respetan la visibilidad del componente y «oculto en juego», y las nubes se dibujan de la más lejana a la más cercana. El camino por CPU desaparece. | Que funcione en el editor, en PIE y con varios niveles abiertos. |
| D39 | **Tests de C++:** tests de Automation en el propio módulo (`WITH_DEV_AUTOMATION_TESTS`) para los lectores (tipos, formatos rechazados, lectura por bloques con un tamaño pequeño), el empaquetado de SH y las claves de orden. Se lanzan por MCP con `AutomationTestToolset.RunTestsByFilter("DBV")`. **Antes de pedir un reinicio al usuario**, compruebo con UBT que compila, sobre un proyecto anfitrión temporal en el scratchpad con los dos plugins. | Solo se reinicia el editor del usuario con código que ya compila. |
| D40 | **Versiones:** `DBVUnrealAICpp` pasa de 0.2.0 a 0.3.0 y el toolset Python de 0.3.0 a 0.3.1, para que la vista Proyecto pida actualizar. El `.uplugin` del C++ pasa a `LoadingPhase` `PostConfigInit`, que lo exige el registro de shaders de un plugin. | `readiness` solo compara la versión del plugin Python (`prepare.rs:189`). |
| D41 | **Mundos (REQ-18):** `send_world` en el toolset Python (escala métrica, suelo en Z = 0, carpeta `DBV/Worlds/<nombre>`), elegido desde `send_plan` (Rust) y `sendToUnreal.js`, con test de paridad. El cielo necesita un spike: si el panorama se importa como `TextureCube` (lat-long), se usa un `HDRIBackdrop`, plugin del motor que «Preparar» activaría; si no, una esfera de cielo con material sin iluminación y un `SkyLight` que captura la escena. | No añade fuentes nuevas de terceros. |
| D42 | **Código del proyecto (REQ-22):** herramienta `propose_code_changes { changes: [{ path, edits: [{ old, new }] } o { path, content }], reason }`.<br>• Un módulo Rust `code_changes` valida (dentro del proyecto, rutas permitidas, nunca los plugins de la app, texto de 1 MB como máximo), calcula el diff con la crate `similar` (MIT/Apache), aplica con copia de seguridad (el mecanismo de `prepare`) y revierte.<br>• Compila con `CompileLiveCoding` por el MCP de Epic.<br>• Si cambian cabeceras con `UCLASS`, `USTRUCT` o `UENUM`, o un `Build.cs`, `.uplugin` o `.Target.cs`, avisa y ofrece compilar con el editor cerrado (UBT `Build.bat`).<br>• Como mucho, dos compilaciones fallidas seguidas por turno. | Las ediciones «antiguo → nuevo», como las de un agente, son fiables para un modelo y fáciles de revisar. |
| D43 | **Recetas (REQ-23):**<br>• Datos en `recipes/recipes.json`, incluido en el binario: textos ES/EN/ZH, qué necesita cada receta y el id de su comprobación.<br>• Herramienta `recipes_list` en las dos superficies y un menú en la conversación.<br>• La comprobación final se hace con Python fijo del toolset (`check_recipe`).<br>• Para los agentes, cuatro clases C++ `UAgentSkill` en `DBVUnrealAICpp`, que se descubren solas. En la variante solo Python se intenta una clase `@unreal.uclass`; si el registro no la descubre, no se publica. | Cada receta se define una sola vez. |
| D44 | **Guías (REQ-25):** `search_unreal_guides` lee una carpeta local en formato MCPCLiente (`index_guides.json` y `guides/*.md`), que se elige en Ajustes → Conocimiento. La búsqueda la hace Rust en memoria, puntuando título, palabras clave y texto. Devuelve como mucho 5 fragmentos con su URL, dentro del tope de REQ-51. **«Construir índice» desde la web no se implementa** hasta que el usuario decida P-13 tras leer los términos de Epic. | Nada de Epic se redistribuye ni se descarga sin una decisión humana. |
| D45 | **Chino (REQ-64):**<br>• Diccionarios `zh-CN` en `i18n.js` y en los dos `translations.js`.<br>• La ayuda (`helpModal.js`, que hoy usa ramas `isEs ? … : …`) pasa a una tabla por idioma, con el inglés como respaldo.<br>• Los idiomas `zh*` se detectan como `zh-CN`, y un test comprueba que tiene las mismas claves que `es`.<br>• La traducción la hace la IA y conviene que la revise un hablante. | El mismo patrón que `es` y `en`. |

### Slices (un commit por slice; los pasos en `task.md`)

**Bloque A — splats por GPU (va primero porque es lo más arriesgado):**
1. **S61 · Spike con puerta:**
   - Montaje: proyecto anfitrión en el scratchpad, compilado con UBT.
   - Qué se prueba: una extensión de vista y un shader global del plugin dibujan una nube de prueba fija, compuesta tras el tonemap y con la prueba de profundidad, y `SortGPUBuffers` se llama dentro de RDG.
   - Puerta: la nube se ve en el viewport, en PIE y en una captura de la app. Si no, se aplica el rollback.
2. **S62 · Nube empaquetada y lectores:** `FDbvSplatCloud`; PLY y SPZ con SH (`f_rest_*`); tests de Automation (D39).
3. **S63 · Recursos en la GPU y presupuesto:** subida única; presupuesto con SH quitados y selección de los más visibles; `sh_degree` y `drawn` en el informe.
4. **S64 · Proyección, ordenación y dibujo, con el color base.**
5. **S65 · Armónicos esféricos de grado 1 a 3** en la proyección.
6. **S66 · Varias nubes, PIE y capturas.** Se retira el camino por CPU, se suben las versiones (D40) y se completan el informe de Python (REQ-63) y sus tests.
7. **S67 · Verificación con el usuario:** iglesia con Victoria dentro, desierto, PIE, `stat GPU` y capturas comparadas.

**Bloque B — pendientes adelantados:**
8. **S68 · Mundos completos (REQ-18):** spike del cielo, `send_world`, plan de envío con su test de paridad y prueba en vivo con el desierto.
9. **S69 · Código del proyecto, núcleo (REQ-22):** `code_changes` en Rust (validar, diff, aplicar, revertir) y la herramienta en las dos superficies, con tests.
10. **S70 · Código del proyecto, ventana y compilación:** tarjeta de diff, Live Coding, caso «editor cerrado» y reintentos; prueba en vivo con `ADemoActor`.
11. **S71 · Recetas (REQ-23):** datos, `recipes_list`, menú y `check_recipe`; AgentSkills en C++.
12. **S72 · Guías sin red (REQ-25):** lector y búsqueda en Rust, herramienta en las dos superficies y pestaña Conocimiento (Ajustes pasa a ocho pestañas).
13. **S73 · Chino (REQ-64):** diccionarios, ayuda por idioma, detección y test de paridad.
14. **S74 · Documentación y cierre:** `docs/IA*.md`, ayuda de splats y CHANGELOG ES/EN; después, `/test` y `/code-simplify` de la ampliación.

## 11. Plan de implementación — DBV Unreal AI v0.4.0 (Audio & SFX, Visión, Autoría y Puertos)

### Decisiones de arquitectura v0.4.0

| # | Decisión | Motivo |
|---|---|---|
| D46 | **Generación de audio desacoplada (REQ-71):** En Rust (`src-tauri/src/generation/audio.rs`), un cliente unificado `AudioClient` gestiona los tres proveedores: (1) Local (`http://127.0.0.1:8765`), (2) ElevenLabs (`/v1/text-to-sound-effects`), (3) Freesound (`/apiv2/search/text/`). El audio generado/descargado se guarda como fichero `.wav` en la biblioteca del usuario. | Mantiene la aplicación ligera (~15 MB) y libre del peso de PyTorch (~4 GB), permitiendo que quien tenga GPU use `dbv-audio-service` en local y quien no use la nube. |
| D47 | **Biblioteca y visor de audio (`kind: "sound"`, REQ-71):** Los assets de sonido se almacenan en `library/` con extensión `.wav`. En el frontend (`src/app/libraryView.js`), la tarjeta muestra miniatura 🎵, duración, prompt de origen y un reproductor de audio HTML5 `<audio controls>` para preescucha instantánea. | Experiencia de usuario coherente con los modelos 3D y mundos de la biblioteca. |
| D48 | **Importación de Audio a Unreal (REQ-72):** (1) En la UI, el botón «Enviar a Unreal» de una tarjeta de sonido copia el `.wav` a `Content/DBV/Audio/` y llama al método nativo de importación de assets del motor (`unreal.AssetToolsHelpers.get_asset_tools().import_asset_tasks(...)`); (2) Para los agentes, se expone la herramienta MCP `unreal_import_sound`. | Integración directa con el motor para que los efectos de sonido estén listos para usarse en Sound Waves o Sound Cues. |
| D49 | **Visión multimodal en la conversación (REQ-73):** Se añade el botón `📷 Capturar viewport` junto a la caja de entrada de chat (`chatPanel.js`). Llama al comando existente `unreal_capture_viewport`, el backend guarda la imagen como adjunto clipboard/temporal (`ai_save_clipboard_image`) y se inyecta en la lista de `attachments`. Al enviar el mensaje, viaja tanto a modelos locales/cloud con visión como a agentes ACP. | Resuelve la deuda de `REQ-13` aprovechando el pipeline multimodal consolidado en `REQ-68`. |
| D50 | **Autoría configurable con huella inmutable (REQ-74):** Se añade un campo de texto en Ajustes → Proyecto: *«Titular de Copyright»* (`project_copyright`), guardado en `app_config_dir()`. En `unrealPrompt` (`unrealTools.js`), la cabecera se genera con ese autor en la línea de Copyright, pero manteniendo de forma inmutable las líneas 4 y 5 de atribución a `DBV Unreal AI` y `dbv-specs-ops`. | Respetar la propiedad intelectual del usuario sin perder la atribución del software libre y su herramienta de desarrollo. |
| D51 | **Autodetección del puerto MCP (REQ-75):** Al conectar (`unrealConnect`), si el puerto configurado en el `.ini` falla o devuelve 404, el backend sondea en paralelo los puertos `8000..8005`. Si encuentra un servidor MCP que responde a `initialize`, se actualiza el endpoint y se conecta automáticamente sin error. | Previene errores 404 por desincronización entre el puerto guardado y el puerto dinámico asignado por Unreal Engine al arrancar. |

### Rebanadas de implementación (Slices S80..S84) — Completadas

1. **[Completada] S80 · Generación de audio y catálogo de biblioteca (REQ-71):**
   - Backend Rust: módulo `src-tauri/src/generation/audio.rs`, comandos Tauri `generation_generate_sound`, `generation_search_freesound`, `generation_check_local_audio`.
   - Frontend: Pestaña «Sonidos» en *Generar* (`generateView.js`) con selector de proveedor (Local / ElevenLabs / Freesound), prompt, duración y bucle. Pestaña «Sonidos» en *Biblioteca* (`libraryView.js`) con reproductor integrado.
2. **[Completada] S81 · «Enviar a Unreal» de Audio y herramienta MCP (REQ-72):**
   - Script Python en toolset DBV para importación de audio (`USoundWave` / `SoundCue`).
   - Herramienta MCP `unreal_import_sound` en `mcp_server.rs` y botón en `libraryView.js`.
3. **[Completada] S82 · Visión multimodal en vivo: «Capturar viewport» (REQ-73):**
   - Botón `📷 Capturar viewport` en `src/ai/chatPanel.js` conectado con `unrealCaptureViewport` y el sistema de adjuntos con miniatura.
4. **[Completada] S83 · Autoría de Copyright configurable con huella inmutable (REQ-74):**
   - Ajustes de proyecto (`settingsView.js`) con campo `projectCopyright`. Inyección en `unrealPrompt` manteniendo la huella DBV de 6 líneas.
5. **[Completada] S84 · Autodetección y resiliencia de puertos MCP (REQ-75):**
   - Sondeo en `mcp_client.rs` / `commands.rs` en el rango `8000..8005` al fallar el puerto del `.ini`.

## 12. Plan de implementación — DBV Unreal AI v0.4.1 (Control Acústico Avanzado y Panel de Síntesis para Audio Local)

> **Modo:** Orquestador (afecta a contratos IPC en Rust, vista de generación en JS, diccionarios de i18n y suites de test en dos entornos).

### Decisiones de arquitectura v0.4.1

| # | Decisión | Motivo |
|---|---|---|
| D52 | **Contrato desacoplado y tolerante para `dbv-audio-service` (REQ-76):** En `src-tauri/src/generation/audio.rs`, la función `generate_local_sound` acepta opcionalmente `negative_prompt: Option<&str>`, `steps: Option<u32>`, `cfg_scale: Option<f32>`, y `seed: Option<u64>`. Si no se proporcionan, se usan los valores por defecto del microservicio (`""`, `50`, `7.0`, `None`). El comando Tauri `generation_generate_sound` recibe estos argumentos y los persiste en `LibraryEntry.parameters` para permitir reproducibilidad y trazabilidad. | Permite control fino de la difusión acústica sin romper retrocompatibilidad ni exigir campos obligatorios cuando el usuario solo escribe un prompt simple. |
| D53 | **Panel de síntesis interactivo con chips de 1 clic (REQ-76):** En `src/app/generateView.js`, la pestaña «Sonidos (SFX)» se dota de un panel de síntesis específico para el proveedor Local (`dbv-audio-service`). Incluye 5 presets rápidos para videojuegos (`Laser`, `Puerta`, `Trueno`, `Retro`, `Espada`), chips de filtros negativos inmediatos (`Sin música`, `Sin ruido`, `Seco para Unreal`), sliders interactivos sincronizados con inputs numéricos para `duration`, `steps` y `cfg_scale`, y semilla con botón aleatorio `🎲`. Al alternar a `elevenlabs` o `freesound`, estos controles se ocultan dinámicamente. | Acelera radicalmente la creación de efectos sonoros para Unreal Engine minimizando la fricción y evitando que el desarrollador tenga que memorizar comandos o valores técnicos en inglés. |
| D54 | **Caché en memoria de saldos por sesión, consulta de ElevenLabs y estado local (REQ-77):** En Rust (`src-tauri/src/generation/audio.rs`), se implementa `get_elevenlabs_subscription` y el comando Tauri `generation_elevenlabs_balance` contra `https://api.elevenlabs.io/v1/user/subscription` calculando los caracteres restantes. En JavaScript (`src/app/generateView.js`), se corrige el parsing del resultado IPC de `generationCheckLocalAudio` evaluando `st?.value?.ready` en lugar de `st?.ready`; se retienen los saldos consultados en memoria (`balanceCache`) para evitar consultas de red redundantes al alternar entre pestañas; se invalidan y refrescan reactivamente tras cada generación; y al estar conectado el proveedor Local, se muestra en cabecera `Saldo local: ∞ créditos`. | Corrige el falso negativo de servicio local fuera de línea, reduce drásticamente el tráfico innecesario a las APIs de nube al cambiar pestañas, unifica la visibilidad de créditos en ElevenLabs y añade claridad sobre la gratuidad ilimitada del microservicio local. |

### Rebanadas de implementación (Slices S85, S86 y S87)

1. **[Completada] S85 · Contrato ampliado de audio local en Rust (`REQ-76`):**
   - En `src-tauri/src/generation/audio.rs`:
     - Modificar `generate_local_sound` para aceptar `negative_prompt: Option<&str>`, `steps: Option<u32>`, `cfg_scale: Option<f32>`, `seed: Option<u64>`.
     - Construir el payload JSON respetando `GenerateRequest` de `dbv-audio-service` (`prompt`, `negative_prompt`, `duration`, `steps`, `cfg_scale`, `seed`).
   - En `src-tauri/src/generation/commands.rs`:
     - Actualizar `generation_generate_sound` con los nuevos parámetros opcionales.
     - Registrar `negative_prompt`, `steps`, `cfg_scale` y `seed` dentro de `LibraryEntry.parameters`.
   - Tests unitarios en Rust (`cargo test`) verificando la serialización, llamadas con valores personalizados y valores por defecto.

2. **[Completada] S86 · Panel interactivo de Síntesis en `generateView.js` con presets e i18n (`REQ-76`):**
   - En `src/app/backend.js`:
     - Actualizar `generationGenerateSound` para propagar `negativePrompt`, `steps`, `cfgScale`, `seed`.
   - En `src/app/generateView.js`:
     - Crear el contenedor del panel de síntesis local:
       - Fila de Quick Presets para videojuegos (5 chips: Laser, Puerta, Trueno, Retro, Espada).
       - Campo de texto para `negative_prompt` con fila de chips de filtros acústicos (`Sin música`, `Sin ruido`, `Seco para Unreal`, `Limpiar`).
       - Sliders sincronizados bidireccionalmente con inputs numéricos para `duration` (0.5..30s), `steps` (10..100) y `cfg_scale` (1.0..15.0).
       - Campo numérico para `seed` con botón secundario `🎲 Aleatorio`.
     - Lógica en `updateServiceState` para alternar la visibilidad del panel de síntesis (visible solo si proveedor es `local`).
   - Cadenas de traducción en `translations.js` y `translations.zh.js`.
   - Tests de Vitest (`npm test`) verificando la reactividad del formulario y la llamada al backend.

3. **[Completada] S87 · Visibilidad de saldo ElevenLabs, caché de balances y corrección de estado local (`REQ-77`):**
   - En `src-tauri/src/generation/audio.rs`:
     - Estructura `ElevenLabsBalance` (`character_count`, `character_limit`, `remaining_characters`, `status`).
     - Función `get_elevenlabs_subscription(api_key: &str) -> Result<ElevenLabsBalance, UnrealError>` llamando a `/v1/user/subscription`.
     - Tests unitarios etiquetados con `/// @spec REQ-77`.
   - En `src-tauri/src/generation/commands.rs` y `src-tauri/src/lib.rs`:
     - Comando `generation_elevenlabs_balance`.
   - En `src/app/backend.js`:
     - Exportar `generationElevenlabsBalance()`.
   - En `src/app/settingsView.js`:
     - Corregir evaluación de `generationCheckLocalAudio` comprobando `st?.value?.ready`.
   - En `src/app/generateView.js`:
     - Corregir evaluación de `generationCheckLocalAudio` (`st?.value?.ready`) y mostrar `Saldo local: ∞ créditos` al estar conectado.
     - Mapa `balanceCache` para cachear por sesión Tripo, World Labs y ElevenLabs, evitando consultas repetidas al cambiar de pestaña.
     - Consulta de saldo para ElevenLabs (`generationElevenlabsBalance`).
     - Invalidación y refresco reactivo tras completar una generación.
   - Textos i18n en `translations.js` (es, en) y `translations.zh.js` (zh).
   - Tests de Vitest en `tests/app/generate.test.js` etiquetados con `// @spec REQ-77`.

## 13. Plan de implementación — DBV Unreal AI v0.5.0 (Ropa para MetaHumans con GeometryScript, Play-Testing Autónomo en PIE y Soporte UEFN + Verse)

> **Modo:** Orquestador (afecta a cliente de generación Tripo y servidor MCP en Rust, plugin Python/C++ de Unreal 5.8, y vistas/herramientas en JavaScript).
> **Orden de ejecución acordado con el usuario:** Bloque 1 en vivo contra UE 5.8 (`S88..S91`: Ropa para MetaHumans `REQ-80`, `REQ-81` y Play-testing autónomo `REQ-82` con los 3 MetaHumans del nivel `DBVMCPFirst`); Bloque 2 (`S92`: UEFN + Verse `REQ-78`, `REQ-79`) en cuanto termine la descarga de UEFN.

### Decisiones de arquitectura v0.5.0

| # | Decisión | Motivo |
|---|---|---|
| D55 | **Encadenado automático `text_to_model`/`image_to_model` → `convert_model` (`quad: true`, `format: "GLTF"`) para prendas de MetaHuman (`REQ-80`):** En Tripo v3, pasar `quad: true` directamente a `text_to_model` fuerza salida FBX sin las texturas PBR empaquetadas como GLB estándar; en cambio, encadenar la tarea base (`text_to_model` o `image_to_model`) con `convert_model` (`format: "GLTF"`, `quad: true`, `force_symmetry: true`, `face_limit: 8000`, `flatten_bottom: false`) devuelve un `.glb` retopologizado en quads simétricos con materiales PBR que el importador Interchange de UE 5.8 importa como `UStaticMesh` + materiales listos para copiar al `USkeletalMesh`. Además, la ingeniería de prompt inyecta por ranura (`Torso`, `Legs`, `Feet`) directrices de «hollow garment only, no mannequin, no human body/head/hands, A-pose symmetrical». | Garantiza topología limpia en quads apta para deformación esquelética manteniendo el flujo `.glb` con materiales PBR y sin muñecos internos. |
| D56 | **Descubrimiento adaptativo de cotas y API real de `GeometryScript` en UE 5.8 (`REQ-81`, Spike `P-15`):** En lugar de usar alturas fijas para complexión `m_med_nrw` (que fallan en personajes femeninos como `BP_Victoria_med_nrw_55` o altos como `BP_Pablo` y `BP_David3_MH`), `equip_metahuman_outfit` en `editor.py` inspecciona primero si el componente de ranura (`Torso`, `Legs`, `Feet`) ya tiene un `SkeletalMesh` asignado (`slot_comp.get_skeletal_mesh_asset()`). Si existe, usa `existing_slot_mesh.get_bounds()` como caja de destino exacta (`origin` y `box_extent`); si está vacío, calcula las cotas proporcionalmente a `body_skm.get_bounds()`. Se usan las clases reales de Python en UE 5.8 verificadas en `P-15`: `unreal.GeometryScript_AssetUtils`, `unreal.GeometryScript_MeshQueries`, `unreal.GeometryScript_MeshTransforms`, `unreal.GeometryScript_BoneWeights` (`unreal.TransferBoneWeightsMethod.INPAINT_WEIGHTS`, desempaquetando la tupla `(DynamicMesh, bool)` de `mesh_has_bone_weights`) y `unreal.GeometryScript_NewAssetUtils.create_new_skeletal_mesh_asset_from_mesh(garment_dyn, skeleton, dest_skm_path, skm_opts)` preservando los materiales de `static_materials`. | Soporta cualquier estatura y complexión de MetaHuman (`f_med_nrw`, `m_tal_nrw`, `m_med_nrw`, etc.), conserva texturas PBR y evita el `TypeError: DynamicMesh is not JSON serializable` y los nombres de cabeceras C++ inexistentes en Python. |
| D57 | **Orquestación híbrida de Play-testing autónomo en PIE sin bloquear el *Game Thread* (`REQ-82`, Spike `P-16`):** La herramienta `unreal_playtest` combina las herramientas nativas de Epic (`EditorToolset.EditorAppToolset.StartPIE`, `CaptureViewport`, `StopPIE` y `EditorToolset.LogsToolset.GetLogEntries`) con un controlador de entrada/telemetría por ticks de Slate (`unreal.register_slate_post_tick_callback`) en Python. El callback inyecta `pawn.add_movement_input` y `pawn.jump()` en cada frame de PIE usando el `delta_time` real, muestrea la trayectoria (`start_location`, `end_location`, `distance_moved_cm`, `fell_out_of_world`, `avg_fps`) y se desregistra automáticamente al cumplirse `duration_seconds`. Al finalizar, captura el viewport antes de `StopPIE` y adjunta el informe JSON + imagen multimodal. | Evita por completo `time.sleep()` en el hilo principal del editor, mide el movimiento físico real del `PlayerPawn` (`BP_ThirdPersonCharacter`) y cierra siempre la sesión PIE aunque ocurra un error. |
| D58 | **Detección de variante `EngineVariant::Uefn` y modo Verse (`REQ-78`, `REQ-79`):** `detect.rs` y `project.rs` distinguen proyectos `.uproject` (UE 5.8) de `.uefnproject` (UEFN), ocultando `RunPython` cuando el motor activo es UEFN y activando `uefnPrompt` + reglas de escritura `.verse` en `code.rs`. | Permite reutilizar la arquitectura MCP de la app en UEFN sin exponer herramientas de Python ni C++ incompatibles con Verse. |

### Rebanadas de implementación (Slices S88–S92)

1. **S88 · Generación de prendas para MetaHuman con retopología en quads en Rust (`REQ-80`):**
   - En `src-tauri/src/generation/mod.rs` y `src-tauri/src/generation/commands.rs`:
     - Añadir soporte de parámetros de prenda MetaHuman (`garment_slot: Option<String>`, `quad_remesh: Option<bool>`, `face_limit: Option<u32>`) en la generación 3D de Tripo.
     - Función pura `build_metahuman_garment_prompt(prompt: &str, slot: &str) -> String` que enriquece el prompt según la ranura (`Torso`, `Legs`, `Feet`) para generar la prenda hueca en A-pose simétrica sin maniquí ni extremidades.
     - Cuando `garment_slot` está presente (o `quad_remesh == Some(true)`), encadenar tras `text_to_model` / `image_to_model` una tarea `convert_model` (`format: "GLTF"`, `quad: true`, `force_symmetry: true`, `face_limit: face_limit.unwrap_or(8000)`, `flatten_bottom: false`) y descargar el `.glb` resultante, guardando `garment_slot`, `quad_remeshed: true` y `face_limit` en `LibraryEntry.parameters`.
   - En `src-tauri/src/generation/tools.rs` y `src-tauri/src/mcp_server.rs`:
     - Exponer la herramienta `generate_metahuman_outfit` (`prompt`, `slot`: `Torso`|`Legs`|`Feet`, `face_limit`, `actor_label` opcional) en el catálogo de herramientas de generación y en el servidor MCP `dbv-unreal-ai`.
   - Tests unitarios en Rust etiquetados con `/// @spec REQ-80`.

2. **S89 · Auto-rigging por `GeometryScript` (`INPAINT_WEIGHTS`) y equipado en vivo en MetaHumans (`REQ-81`):**
   - En `unreal-plugin/DBVUnrealAI/Content/Python/dbv_unreal_ai/editor.py`, `toolset.py` y `cpp_bridge.py` (y sincronizado en `d:\Programacion\Unreal\DBVMCPFirst\Plugins\DBVUnrealAI\Content\Python\dbv_unreal_ai\`):
     - Implementar `list_metahumans()` para enumerar los actores MetaHuman del nivel actual con sus componentes (`Body`, `Torso`, `Legs`, `Feet`), ruta del `SkeletalMesh` base y complexión detectada (`f_med_nrw`, `m_tal_nrw`, `m_med_nrw`, etc.).
     - Implementar `equip_metahuman_outfit(actor_label, glb_or_asset_path, slot="Torso", destination_path="/Game/DBV/MetaHumanOutfits", asset_name=None, scale_multiplier=1.05, z_offset=0.0, smoothing_iterations=5)` usando las clases reales de UE 5.8 (`GeometryScript_AssetUtils`, `GeometryScript_MeshQueries`, `GeometryScript_MeshTransforms`, `GeometryScript_BoneWeights` con `TransferBoneWeightsMethod.INPAINT_WEIGHTS` y `GeometryScript_NewAssetUtils.create_new_skeletal_mesh_asset_from_mesh`), adaptando automáticamente las cotas a la complexión del MetaHuman y asignando el `USkeletalMesh` con `set_skeletal_mesh_asset` dentro de `ScopedEditorTransaction`.
   - En `src-tauri/src/unreal/prepare.rs`:
     - Asegurar que `GeometryScripting` y `GLTFImporter` están en la lista de plugins verificados/activados por «Preparar proyecto».
   - En `src-tauri/src/mcp_server.rs` y `src/unreal/sendToUnreal.js`:
     - Exponer `equip_metahuman_outfit` y `list_metahumans` en el servidor MCP y en el flujo de «Enviar a Unreal» cuando el ítem de biblioteca tiene `parameters.garment_slot`.
   - Tests en Python (`pytest`) y Rust (`cargo test`) etiquetados con `@spec REQ-81`, más verificación en vivo sobre los 3 MetaHumans del nivel (`BP_Victoria_med_nrw_55`, `BP_Pablo`, `BP_David3_MH`).

3. **S90 · Play-testing autónomo en PIE con telemetría e inspección visual (`REQ-82`):**
   - En `unreal-plugin/DBVUnrealAI/Content/Python/dbv_unreal_ai/editor.py`:
     - Implementar `start_pie_playtest_tracker(duration_seconds, actions)` y `read_pie_playtest_telemetry()` mediante `unreal.register_slate_post_tick_callback` para mover el `PlayerPawn` (`forward`, `backward`, `left`, `right`, `jump`, `wait`), medir `start_location`, `end_location`, `distance_moved_cm`, `fell_out_of_world` y `avg_fps` sin bloquear el hilo principal.
   - En `src-tauri/src/mcp_server.rs` y `src/unreal/unrealTools.js`:
     - Exponer `unreal_playtest` (`duration_seconds`: 1..15, `actions`: lista de acciones, `capture_screenshot`: bool) que orquesta `StartPIE` → tracker por ticks de Slate → `GetLogEntries` → `CaptureViewport` → `StopPIE` (garantizado siempre en limpieza) y devuelve el JSON estructurado de telemetría + captura de pantalla multimodal.
   - Tests unitarios y de contrato etiquetados con `@spec REQ-82`, más prueba en vivo en `DBVMCPFirst`.

4. **S91 · Interfaz de usuario para Ropa de MetaHuman y botón «▶️ Probar en Play» (`REQ-80`, `REQ-81`, `REQ-82`):**
   - En `src/app/generateView.js`:
     - Añadir en la pestaña Modelos 3D (Tripo) el conmutador «Prenda para MetaHuman (Auto-Rig)», selector de ranura (`Torso`, `Legs`, `Feet`) y límite de quads (`8000` por defecto), mostrando el coste estimado combinado (`30 créditos`: `20` generación + `10` retopología en quads).
   - En `src/app/libraryView.js` y `src/unreal/sendToUnreal.js`:
     - Mostrar insignia de prenda MetaHuman (`👕 Torso`, `👖 Legs`, `👟 Feet`) en las tarjetas de la biblioteca y permitir equiparla en un MetaHuman del nivel al pulsar «Enviar a Unreal».
   - En `src/ai/chatPanel.js` y `src/app/aiApp.js`:
     - Añadir acción rápida «▶️ Probar en Play» en la barra del chat para lanzar un play-test autónomo e inyectar el informe y la captura en la conversación.
   - Traducciones completas en `src/app/translations.js` (`es`, `en`) y `src/app/translations.zh.js` (`zh`).
   - Tests de Vitest etiquetados con `// @spec REQ-80`, `// @spec REQ-81`, `// @spec REQ-82`.

5. **S92 · Soporte UEFN y lenguaje Verse (`REQ-78`, `REQ-79`) [Aplazado a v0.6.0; pendiente de descarga de UEFN para Spike P-14]:**
   - Detección de `.uefnproject` y proceso `UnrealEditorFortnite-Win64-Shipping.exe` en `project.rs` / `detect.rs`.
   - Soporte de escritura `.verse` en `code.rs` con cabecera de 6 líneas `#`.
   - `uefnPrompt` en `src/unreal/systemPrompt.js` y adaptación de `unrealTools.js`.

## 14. Plan de implementación — v0.5.0: vestir un MetaHuman de principio a fin desde la app (REQ-83..REQ-90)

> **Modo:** Orquestador. **Estado:** pendiente de aprobación del usuario. `edge_cases` queda en confianza baja hasta los spikes de S93.

### Decisiones de arquitectura

| # | Decisión | Motivo |
|---|---|---|
| D59 | **El plugin decide los pasos; los clientes solo los recorren.** `dress_metahuman_start(...)` devuelve un `job_id` y `dress_metahuman_step(job_id)` ejecuta un paso y devuelve el siguiente, con estado en `Saved/DBVUnrealAI/outfits/<job_id>.json`. La app y el MCP propio tienen un bucle mínimo. | Da progreso real, evita el límite de 120 s por llamada y no duplica la lógica en `sendToUnreal.js` y `mcp_server.rs`. REQ-88 pide la lógica en el plugin. |
| D60 | **Paquete nuevo `dbv_unreal_ai/outfit/`:** `character` (copia, ranuras, volver al original), `skin`, `fit_skirt`, `fit_dress`, `cloth`, `validate` y `pipeline`. `metahuman.py` conserva la vía por huesos. | `metahuman.py` ya tiene 1178 líneas. Módulos con cálculo puro testeable sin motor. |
| D61 | **Copia + sustitución del actor,** reutilizada entre prendas, y **Blueprint de partida anotado en la copia** para restaurar ranuras y volver al original. | Decisión del usuario. El enlace de la tela solo persiste en el Blueprint (lección del 2026-11-08). |
| D62 | **Plantilla de tela en `Content` del plugin (`CA_Template`, `DF_Template`), vacía de referencias.** Decidido tras P-17: el Cloth Asset no se puede crear sin diálogo. Se duplica y se cambian propiedades, incluido el puntero de `DataflowInstance`. | Único camino sin modal hallado. El coste es un asset binario que hay que revisar con cada versión del motor. |
| D63 | **Cálculo en Python del plugin con `numpy` y `Pillow` de `PythonFoundationPackages`** (P-19), sin `cv2`. «Preparar» activa el plugin. | Es oficial de Epic y no obliga a portar el cálculo. El primer arranque necesita red; se prueba en S96. |
| D64 | **`skirt` y `dress` no usan `_conform_skirt` ni `_remove_hidden_layers`** (REJECTED-10, REJECTED-11). Quedan sin uso y se retiran en `/code-simplify` junto con sus tests. | Evita mantener dos caminos para faldas. |
| D65 | **Un solo trabajo de ropa a la vez por editor.** El plugin rechaza otro `start` y cualquier paso durante Play de usuario, y comprueba al reanudar que el actor sigue existiendo. | El usuario puede tocar el editor entre pasos. |

### Slices

Cada slice es un commit y se construye en pasos de hasta 50 líneas, con `@spec`, tests, y `CHANGELOG` ES y EN.

1. **S93 · Spikes con puerta (`P-17`, `P-18`, `P-19`, `P-21`), sin código de producto.** Dataflow y Cloth Asset sin diálogos en un proyecto sin assets de hoy; copia de `BP_Pablo` con tela enlazada y actor sustituido; instalación real de dependencias; aislamiento de la prenda con los GLB de la biblioteca. **Puerta:** resultados en `SPECIFICATIONS.md` y parada para revisar con el usuario si P-17, P-18 o P-21 fallan.
2. **S94 · Destino explícito (`REQ-83`).** Quitar «el primero» en `metahuman.py`, `sendToUnreal.js`, `unrealTools.js` y `mcp_server.rs`; selector en Biblioteca y Generar; regla en el prompt; i18n es, en, zh. Se puede entregar aunque lo demás falle.
3. **S95 · Tipos de prenda (`REQ-84`).** `garment_kind` en `generation/` y `catalog.rs`, sufijos por tipo, compatibilidad con `garment_slot`, interfaz e i18n.
4. **S96 · Preparar (`REQ-87`).** `ChaosClothAssetToolset` en `prepare.rs` y en el diagnóstico, comprobando antes que su `.uplugin` existe en el motor y reiniciando una vez.
5. **S97 · Personaje (`REQ-85`, `REQ-84`).** `outfit/character.py`: copia, sustitución, reutilización, ranuras según la tabla, restauración al quitar una tela, volver al original y aviso de secuencias. Prueba de fallo a mitad.
6. **S98 · Piel y cuerpo (`REQ-86`).** `outfit/skin.py`: textura limpia desde el material real del personaje, detección de disposición no reconocida, cuerpo sin zona tapada en los LOD visibles.
7. **S99 · Ajuste de falda y vestido (`REQ-87`).** Portar `skirt_shell.py` y `dress_fit.py` sin constantes de Victoria, con alturas desde huesos. Puerta: mismo resultado visual en `f_med_nrw` y aceptable en `m_tal_nrw` antes de S100.
8. **S100 · Tela (`REQ-87`).** `outfit/cloth.py`: malla de simulación, grafo, `MaxDistance` por altura, `PhysicsAsset` del personaje, componente y enlace en `BeginPlay` en la copia.
9. **S101 · Herramienta única (`REQ-88`).** `pipeline.py` (D59), exposición en `toolset.py`, `cpp_bridge.py`, `unrealTools.js` y `mcp_server.rs`; aprobación; progreso en la interfaz; conocimiento en el prompt. Los envíos de prendas pasan por aquí.
10. **S102 · Validación e informe (`REQ-89`).** `outfit/validate.py`: medidas, Play sin bloquear (reutiliza REQ-82), capturas de tres lados, limpieza; tarjeta de informe e i18n. Con esto la prueba de la app ya tiene sentido.
11. **S103 · Pendientes de ropa en huesos (`REQ-81`).** Soldadura de tops, `two_sided` y LOD (`task.md`), necesarios para que `top` pase la matriz.
12. **S104 · Evals, matriz y publicación (`REQ-88`, `REQ-90`).** Evals de §8; `P-20`; matriz de 9 casos con MSIX; revisión del usuario; vídeo; documentación e `IA.md` en ES y EN; ficha de la Store. Las generaciones de Tripo se piden al usuario antes de gastar.

### Pruebas

- **Python:** `tests/python` con el doble de `unreal` para ranuras, restauración, alturas por huesos, máscara de textura, relleno sin ombligo repetido, estados del pipeline y fallos a mitad.
- **Rust y Vitest:** contratos de `dress_metahuman`, ausencia de destino, bucle de pasos, compatibilidad de entradas antiguas, selector.
- **En vivo:** puertas de S93, S99, S100, y matriz de REQ-90. Lo no deterministamente testeable (calidad de la tela) lo revisa el usuario con capturas.

### Cuestiones para `/code-simplify`

`metahuman.py`: `equip_metahuman_outfit` y otras funciones incumplen la regla de un solo `return` o la captura genérica de excepciones según los pases de revisión; se revisan solo donde se toque.

### Decisión añadida durante S96

| # | Decisión | Motivo |
|---|---|---|
| D66 | **Los plugins de vestir se piden solo si el motor trae su `.uplugin` y entran como «solo Editor» cuando los añade la app.** Si el usuario ya los tenía, su lista de destinos no se toca. | Un `.uproject` con un plugin que no existe hace saltar un aviso al abrir el editor (lección del 2026-11-08), y los plugins de la app son solo Editor desde la v0.4.1 para empaquetar en Android/VR. `P-20` dirá si la tela exige alguno fuera del Editor. |

## 15. Plan de implementación — v0.5.0: caja negra, depurar supervisando la partida del usuario (REQ-91..REQ-97)

> **Modo:** Orquestador. **Estado:** `/spec` hecho el 2026-11-09 (v1.14); **pendiente de aprobación del usuario** para pasar a `/build`. El usuario pidió incluirla en la v0.5.0, de modo que `/ship` espera a REQ-90 **y** a la puerta de REQ-97. Origen: `docs/Propuesta_CajaNegra_DBVUnrealAI.md`.

### Architect Review (resumen; el debate completo se imprimió en la conversación)

- **Builder:** grabadora en el plugin, análisis en Rust, herramientas `session_*` definidas una vez para el MCP propio y el asistente, botón en la app.
- **Adversary:** `unreal_playtest` ya registra un callback de Slate por ticks (REQ-82): dos callbacks por fotograma sobre el mismo mundo (un playtest y una sesión) se pisarían, y un callback que sobrevive al PIE reproduce el incidente del 2026-11-08 (decenas de miles de líneas en el log). Un editor que se cuelga a mitad de `Saved/DBVUnrealAI/Sessions/` no debe dejar un archivo ilegible, y `session_isolate` apaga sistemas del juego: si no se deshace, el usuario prueba otra cosa distinta de la que cree.
- **Evidence:** `SPECIFICATIONS.md` §3.19 (R1, R2, R6 y R9 de REQ-91), R-34 y R-41; `editor.py` (`start_pie_playtest_tracker`) y `mcp_server.rs` (`playtest`, con su `StopPIE` garantizado).
- **Resolución:** una sola grabación o playtest activo por editor (R9, y rechazo mutuo); el cierre se ata al fin de PIE y a la identidad del mundo antes de leer ningún objeto; el formato escribe por bloques autocontenidos (un bloque a medias se descarta, el resto se lee); `session_isolate` solo sobre el mundo de juego, con aprobación, anotado y deshecho al terminar. La estimación de coste y el fin de PIE desde Python no se asumen: son los spikes P-22 y P-23 de S106.
- **Confianza:** `edge_cases="medium"` (los fallos reales ya medidos están cubiertos, falta el comportamiento de VR Preview, P-24), `security="medium"` (sesiones locales, voz apagada, `session_isolate` con aprobación), `concurrency="medium"` (una grabación activa por editor y exclusión con `unreal_playtest`; hasta P-23 no se sabe qué señal fiable hay del fin de PIE).

### Decisiones de arquitectura

| # | Decisión | Motivo |
|---|---|---|
| D67 | **La variante Python de la grabadora es la base; la C++ es opcional y condicionada a P-22.** La propuesta recomendaba C++; aquí se invierte el orden. | El usuario quiere que valga «para todos los proyectos» y un proyecto solo Blueprint no puede compilar C++ (no hay Live Coding, R-44). El contrato es el mismo en las dos variantes (R-02b). |
| D68 | **Formato `frames.bin` sin compresión, por bloques autocontenidos y con la biblioteca estándar de Python.** Cada bloque lleva su cabecera con filas y columnas, los tiempos y las columnas en `f32`. `meta.json` y `events.jsonl` en texto. | A 72 FPS una señal ocupa unos 1 MB por hora: la compresión no compensa. Los bloques cumplen R6, y evitan `numpy` en la grabación (solo llega con `PythonFoundationPackages`). |
| D69 | **Una sola definición de `session_*` en Rust (`sessions/tools.rs`), publicada por el MCP propio y por el asistente (D10).** `session_wait` y el análisis los atiende la app. | Sin dos copias; el análisis funciona con el editor cerrado o colgado; no depende de que el toolset admita llamadas largas (patrón de `generation_jobs`). |
| D70 | **El análisis es Rust puro sobre los ficheros** (`sessions/analysis/`), con funciones por análisis y tests contra archivos sintéticos con lo sembrado. | Determinista y testeable sin motor: es el equivalente a la comprobación por estado del resto de la suite. |
| D71 | **Arrancar y parar PIE reutiliza la ruta de `unreal_playtest`** (`StartPIE`/`StopPIE` con garantía de parada) y el cierre de la sesión se ata a la identidad del mundo, no al nombre del nivel. | Una sola forma de gobernar PIE; evita la sesión que sobrevive al juego. |
| D72 | **S105 (instrucciones, receta y regla contra callbacks por fotograma) se entrega primero y sin depender de la grabadora.** | Es lo que evita hoy el incidente del log y no cuesta más de un par de días. |
| D73 | **Grabar en paquetes instalados en el visor queda fuera** (módulo de ejecución sin `UnrealEd` y envío por `adb`): pasa a la v0.6.0. | `DBVUnrealAICpp` es solo Editor porque depende de `UnrealEd` y rompía el empaquetado; no puede alojarlo. |

### Slices

Cada slice es un commit, en pasos de hasta 50 líneas, con `@spec`, tests y `CHANGELOG` ES y EN.

1. **S105 · Instrucciones, receta y regla de seguridad (`REQ-97`).** Sección «Depurar con caja negra» en `unrealPrompt` (y en la guía común de IA `docs/IA*.md`), receta `diagnosticar-fallo-en-ejecucion` en `recipes.json`, y aviso de `pythonNudge` ante un callback por fotograma en `unreal_run_python`. Evals de trayectoria (propone antes de cambiar código; 0 callbacks por fotograma).
2. **S106 · Grabadora Python (`REQ-91`).** Paquete `dbv_unreal_ai/session/`: señales (componente, socket, variable por reflexión, propiedad de la instancia de animación), presets, `finish()` primero, apagado de señal con aviso único, una sola sesión activa y exclusión con el playtest, límites, bloques de `frames.bin`, `events.jsonl`, `meta.json` con el modo de ejecución y el coste medido. **Puerta:** spike P-23 en vivo (fin de PIE e identidad del mundo) y medición de P-22.
3. **S107 · Almacenamiento y lector en Rust (`REQ-91`).** `sessions/store.rs`: carpeta `Saved/DBVUnrealAI/Sessions/`, lectura tolerante de un bloque a medias, historial, límites de 20 sesiones y 500 MB, borrado con confirmación. Tests con sesiones cortadas a mitad.
4. **S108 · Análisis núcleo (`REQ-93`).** `stillness`, `oscillation`, `jumps`, `follow`, `timeline`, `transitions`, `frame_budget` y `gaps`, con las reglas de interpretación. Tests con archivos sintéticos con lo sembrado y con uno limpio.
5. **S109 · Herramientas `session_*` (`REQ-92`).** `session_plan`, `start`, `status`, `wait`, `mark`, `stop`, `analyze`, `query`, `list`, `delete` en una sola definición; aprobación y límite de tamaño de respuesta; prompt de dominio.
6. **S110 · Interfaz (`REQ-94`).** Botón y desplegable, tarjeta del plan, panel, pregunta final, tabla «lo que notaste / lo que dicen los datos / conclusión», historial, i18n es, en, zh.
7. **S111 · Marcas y análisis restantes (`REQ-93`, `REQ-94`).** Marca con teclado y desde la app, `around_marks`, `correlate`, `wrong_axis`, `relative_yaw`.
8. **S112 · Visor (`REQ-95`).** Spike P-24 (VR Preview por código), indicador, marca con el mando con vibración, capturas, pasos en el visor, voz opcional; avisos de conflicto con los controles del juego.
9. **S113 · Aislar, conducir y comparar (`REQ-96`).** `session_isolate`, `session_drive`, `session_compare` con aprobación y deshacer al terminar el juego; se adelanta si el núcleo sale rápido (en el caso real, aislar fue lo más revelador).
10. **S114 · Grabadora C++ (`REQ-91`), condicional a P-22.** Solo si la medición de S106 supera el objetivo; mismo contrato y mismos tests. Se compila con el editor cerrado (sin Live Coding).
11. **S115 · Evals, caso de referencia y documentación (`REQ-97`).** Recrear los dos fallos reales (`FTransform` compuesto al revés, bucle valor-objetivo) y que `wrong_axis` y `oscillation` los señalen; 50 sesiones sin nada enganchado ni errores repetidos; repetir ElecnorMIO; `docs/IA*.md` en ES y EN.

### Pruebas

- **Python (`tests/python`):** doble de `unreal` para apagado de señal con aviso único, cierre al terminar el PIE, mundo nuevo con el mismo nombre de nivel, una sola sesión activa, límites, y un archivo cortado a mitad que se lee.
- **Rust:** formato, lectura tolerante, cada análisis con su archivo sintético (con lo sembrado y limpio), contrato de las herramientas y paridad entre las dos superficies, tamaño de respuesta (menos de unos 2 KB un análisis completo).
- **Vitest:** botón, tarjeta, panel, historial y tabla de conclusiones.
- **En vivo:** puertas de S106 (P-22, P-23) y S112 (P-24), y el caso real de ElecnorMIO con visor, que revisa el usuario.

### Cuestiones para `/code-simplify`

La grabadora y los análisis deben cumplir desde el principio la regla de un solo `return` y la captura de excepciones concretas (`<coding_standards>`); se revisan función por función antes de `/ship`.

---

## 16. Plan de implementación — v0.5.0: «Sastre» (`outfit/tailor.py`) para prendas ceñidas (REQ-98, REQ-81; ADR-V050-007)

> **Modo:** Orquestador. **Fecha:** 2026-11-10 (noche). **Origen:** prototipo de `scripts/spikes/tailor/` aprobado por el usuario en `BP_Pablo_fable` («Camiseta ok en Pablo», commit `27d2476`), sustituyendo y eliminando la carcasa del cuerpo (`outfit/shell.py`, REJECTED-15).

### Architect Review

```xml
<architect_review>
  <builder>Propongo portar el prototipo «sastre» (fitlab.py + fit2.py + ue_tailor.py) a dbv_unreal_ai/outfit/tailor.py para cumplir REQ-98 y REQ-81, eliminando outfit/shell.py, con el recorte vertical del bajo del top como opción (limit_top_length=False por defecto) y colisionador multicapa automático cuando el MetaHuman ya tiene equipado un pantalón en Legs.</builder>
  <adversary>Riesgo específico al dominio: ¿Qué ocurre si al eliminar triángulos de las tapas interiores (drop_inner_caps) con delete_triangles_from_mesh sobre el DynamicMesh de Unreal quedan IDs de vértice dispersos (tombstones) al asignar los pesos de huesos (set_vertex_bone_weights), o si el componente Legs tiene la ropa de fábrica recortada en vez de una prenda ajustada, o si el usuario equipa primero Torso y después Legs?</adversary>
  <evidence>En ADR-V050-006 (memory.md) se verificó que las ediciones topológicas en FDynamicMesh3 dejan huecos en los IDs si no se ordenan bien las operaciones; en ue_tailor.py (líneas 121-135) se asignan posiciones y normales ANTES de delete_triangles_from_mesh, pero set_vertex_bone_weights va después: como delete_triangles_from_mesh sin compactar no borra los vértices huérfanos, los IDs 0..N-1 siguen existiendo y copy_mesh_to_skeletal_mesh limpia los no referenciados. Además, en metahuman.py (_equip_shell_garment) se guardan metadatos en el SkeletalMesh y una transacción sobre un actor de Blueprint recrea sus componentes.</evidence>
  <builder>Resolución: (1) Mantendremos el orden exacto verificado en ue_tailor.py (posiciones y normales → delete_triangles_from_mesh → copy_bones_from_mesh → set_vertex_bone_weights por índice de vértice original); (2) Para las capas (paso 5 de REQ-98), solo añadiremos la malla de Legs al Collider del top cuando Legs tenga una prenda activa y visible, y guardaremos el StaticMesh de origen en el metadata tag dbv_source_sm del SkeletalMesh generado para que, si se equipa primero el top y después el pantalón, el top pueda reajustarse automáticamente sobre el pantalón recién equipado; (3) Volveremos a consultar metahuman_components(target_actor) tras la transacción antes de medir con clearance.measure_assets.</builder>
  <confidence_score edge_cases="high" security="high" concurrency="high" />
</architect_review>
```

### Diseño de `dbv_unreal_ai/outfit/tailor.py`

| Función / Clase | Qué hace | REQ-98 |
| --- | --- | --- |
| `Body`, `Collider`, `body_collider`, `garment_collider` | Modelo de piel (con exclusión geométrica y por pesos de brazos en prendas sin mangas) y superficie colisionadora (piel + prenda inferior) | Cuerpo y 5 |
| `normalise(pos, kind)` | Centra, orienta el ancho en X (`rot90`) y el frente en `+Y` (`flip180`) por escote (`top`) o prominencia glútea (`pants`) | 1 |
| `landmarks_body(body)`, `shoulder_top(body, x_abs)`, `garment_crotch(p)`, `garment_armhole(p)` | Medidas anatómicas dinámicas del cuerpo y de la prenda sin constantes fijas | 2 |
| `drop_inner_caps(pos, tris, col, deep, flat, z_max)` | Detecta por inundación sobre vértices soldados (`weld_map`) las tapas interiores horizontales de modelos macizos de Tripo | 3 |
| `band_clamp_polar(...)`, `band_clamp_distance(...)` | Ajuste radial mediano por franja/ángulo sobre muestreo denso de triángulos (`surface_samples`) y empuje suave por distancia con signo | 4 |
| `fit_pants(...)`, `fit_top(..., limit_top_length=False)` | Ajuste completo de pantalones y tops; `limit_top_length` es opcional (`False` por defecto para conservar la caída natural aprobada en `BP_Pablo_fable`) | 2, 3, 4 |
| `skin_weights(body, pos, tris, sleeveless=True)`, `welded_normals(pos, tris, ref)` | Transferencia de pesos desde la piel más cercana con 8 pasadas de suavizado laplaciano (top 8 huesos) y normales soldadas | 4, 6 |
| `build_tailored_garment(...)` | Adaptador de Unreal: extrae arrays de `DynamicMesh`, ejecuta `fit_pants`/`fit_top`, elimina tapas, aplica pesos, duplica `full_skm`, vuelca con `copy_mesh_to_skeletal_mesh`, configura `two_sided` y 4 LODs | 6 |

### Slices (`S119`)

1. **S119b · `/spec` y `/plan` (`REQ-98`, `REQ-81`):** Actualizar `SPECIFICATIONS.md` §3.20 y `implementation_plan.md` §16.
2. **S119c · `/build` (`outfit/tailor.py` + integración en `metahuman.py` + limpieza de `shell.py`):**
   - Crear `unreal-plugin/DBVUnrealAI/Content/Python/dbv_unreal_ai/outfit/tailor.py` cumpliendo la regla de un solo `return` por función y `@spec REQ-81, REQ-98`.
   - Reemplazar `_equip_shell_garment` por `_equip_tailored_garment` en `metahuman.py`, soportando `clearance_cm` y `limit_top_length: bool = False`, y pasando como obstáculo la prenda de `Legs` al vestir `Torso` (y reajustando `Torso` si se viste `Legs` después).
   - Eliminar `outfit/shell.py` y `tests/python/test_outfit_shell.py`.
   - Sincronizar el plugin con `D:\Programacion\Unreal\DBVMCPFirst\Plugins\DBVUnrealAI`.
3. **S119d · `/test` y `/code-simplify`:**
   - Crear `tests/python/test_outfit_tailor.py` con pruebas unitarias de toda la parte pura (`normalise`, `drop_inner_caps`, `band_clamp_polar`, `band_clamp_distance`, `fit_pants`, `fit_top` con `limit_top_length` activado y desactivado, `skin_weights`, `welded_normals`, validación de errores).
   - Actualizar `tests/python/test_editor.py` al método `tailor`.
   - Pasar `pytest tests/python`, `npm run test:python` y `python dbv-specs-ops/scripts/dbv-lint.py --changed`.

---

## 17. Plan v0.5.1 — Devolver prendas ajustadas a la Biblioteca (`REQ-100`)

> **Modo:** Orquestador (afecta a toolset de Unreal en Python, backend Rust/Tauri, MCP y pruebas E2E).
> **Aprobación:** el usuario solicitó expresamente esta funcionalidad para evitar rehacer el ajuste de prendas de Tripo para futuros usos.

### Architect Review

```xml
<architect_review>
  <builder>Propongo implementar la exportación y registro de prendas optimizadas desde Unreal hacia la Biblioteca de DBV Unreal AI (REQ-100). Crearemos `export_tailored_outfit` en el plugin Python (`editor.py` / `metahuman.py` / `toolset.py`), que extraerá el `USkeletalMesh` equipado en un slot (`Torso`, `Legs`, `Feet`) a un archivo FBX con `AssetExportTask` (o fallback geométrico a OBJ con `DynamicMesh`), generará un manifiesto `outfit_metadata.json` con el `body_archetype` (p. ej. `m_tal_nrw`), y registraremos un nuevo `LibraryEntry` en `GenerationSettings.libraryDir` mediante el comando Tauri y herramienta MCP `unreal_export_outfit`.</builder>
  <adversary>Riesgo específico al dominio: ¿Qué ocurre si `AssetExportTask` falla porque el `USkeletalMesh` en `/Game/DBV/MetaHumanOutfits/` contiene referencias a materiales dinámicos de Unreal (`MaterialInstanceDynamic`) que no pueden serializarse fuera del paquete, o si el `actor_label` no tiene una prenda equipada en ese slot de `METAHUMAN_SLOTS`? Además, si se exporta a la carpeta `GenerationSettings.libraryDir` directamente desde Python dentro del editor, ¿hay riesgo de que colisione con el cerrojo de concurrencia de `LibraryEntry` en Rust o que queden rutas absolutas incompatibles entre plataformas?</adversary>
  <evidence>`SPECIFICATIONS.md` §3.22 (`REQ-100`), `src-tauri/src/library/mod.rs:77-104` (`LibraryEntry`), `unreal-plugin/DBVUnrealAI/Content/Python/dbv_unreal_ai/metahuman.py:1451-1470` (`_apply_tailored_slot` y `outcome["skeletal_mesh"]`).</evidence>
  <builder>Resolución: (1) En `export_tailored_outfit`, validamos primero si el componente en `slot` tiene un `USkeletalMesh` asignado y válido. Si no hay prenda equipada o el actor no existe, se retorna un error descriptivo listando MetaHumans y slots disponibles; (2) La exportación se realiza a una carpeta de staging temporal (`%TEMP%/dbv_outfit_export_<uuid>`). Se exporta con `AssetExportTask` y se añade fallback de extracción de malla con `GeometryScript_AssetUtils.copy_mesh_from_skeletal_mesh` a OBJ/MTL preservando UVs y texturas originales; (3) La integración en la biblioteca se realiza a través de `library.import_tailored_outfit` en Rust bajo el cerrojo canónico `library.lock()`, copiando los archivos al almacenamiento de usuario, asignando ID único y generando el `LibraryEntry` de forma atómica y multiplataforma.</builder>
  <confidence_score edge_cases="high" security="high" concurrency="high" />
</architect_review>
```

### Slices (`v0.5.1`)

1. **S120 · Exportación en Unreal Python (`REQ-100`):**
   - Implementar `export_tailored_outfit(actor_label: str, slot: str = "Torso", asset_name: str = "", destination_dir: str = "") -> str` en `metahuman.py` y exponerlo en `editor.py` y `toolset.py`.
   - Localización del `USkeletalMesh` del slot o ruta del activo.
   - Extracción de malla y esqueleto (`AssetExportTask` / fallback geométrico) y volcado de texturas/material de Tripo.
   - Generación de `outfit_metadata.json` con `name`, `garment_kind`, `slot`, `body_archetype`, `actor_source`, `tailoring_info` y timestamp.
   - Aplicar cabeceras estándar DBV y regla de un solo return.
2. **S121 · Integración con la Biblioteca y MCP en Rust (`REQ-100`):**
   - En `src-tauri/src/library/mod.rs`: método `import_tailored_outfit` para importar la carpeta de staging, creando `LibraryEntry` con `provider: "unreal_tailored"`, `parameters.is_outfit: true`, `parameters.body_archetype`, etc.
   - En `src-tauri/src/generation/commands.rs`: comando Tauri `library_save_outfit_from_unreal`.
   - En `src-tauri/src/mcp_server.rs`: herramienta MCP `unreal_export_outfit` para permitir a la IA o clientes MCP guardar la prenda tras vestirla.
3. **S122 · Pruebas unitarias de exportación e indexación (`REQ-100`):**
   - Tests de Python (`tests/python/test_outfit_export.py` y en `test_editor.py`): validación de argumentos, actor no encontrado, slot sin prenda, exportación exitosa con manifiesto, metadatos y fallback.
   - Tests de Rust (`src-tauri/src/library/mod.rs` y `mcp_server.rs`): test de importación de outfit y consulta en `library_list`.
4. **S123 · Verificación E2E de ciclo de vida completo (`REQ-100`):**
   - Prueba de punta a punta: prenda creada/importada -> adaptada con `equip_metahuman_outfit` a MetaHuman -> exportada con `unreal_export_outfit` -> confirmada en la Biblioteca -> reequipada en MetaHuman con misma complexión.
   - Sincronización del plugin con `D:\Programacion\Unreal\DBVMCPFirst\Plugins\DBVUnrealAI`.

## 18. Plan v0.6.0 — Compatible con UE 5.8.4 y 5.9, y todo lo del asistente de la 5.9 desde la app (`REQ-109..REQ-116`)

> **Modo:** Orquestador: Rust (`unreal/discovery.rs`, `prepare.rs`, `mcp_client.rs`, `commands.rs`), JS (`unrealTools.js`, `permissions.js`, `projectView.js`, traducciones) y fixtures.
> **Aprobación:** el usuario autorizó el 2026-11-13 encadenar `/plan` → `/build` sin preguntas («continúa con el /plan y después /build sin preguntas, luego reviso»). Se construye lo **P1** de §3.24; lo **P2** queda planificado para después.
> **Proyectos de prueba:** `PruebaUnreal59` (5.9, C++, MCP en el 8000) y `DBVMCPFirst` (5.8.4). `DBVMCPFirst` no se abre nunca con 5.9.

### Evidencias recogidas en vivo (2026-11-13, `PruebaUnreal59`, `unreal-mcp 5.9.0-60351404`)

1. Las metaherramientas cambian: `tools/list` da `call_tool`, `describe_tools`, `describe_toolsets` y `list_toolsets`, sin `describe_toolset` en singular. `describe_toolsets` responde `{"toolsets": {"<nombre>": {...}}}` y cada herramienta trae `annotations.accessMode` (`read`, `write` o `execute`).
2. La captura pasa a `SceneCaptureToolset.CaptureEditorViewport`. La imagen llega como bloque `image` y `returnValue.image` es `urn:toolresult:…`; la cámara va en `metadata.camera`.
3. **El módulo de ajustes se ha renombrado:** la sección del usuario en 5.9 es `[/Script/ModelContextProtocol.ModelContextProtocolSettings]`, y la app sigue usando la de 5.8 (`/Script/ModelContextProtocolEngine.ModelContextProtocolSettings`, `discovery::MCP_SECTION`). En 5.9 la app lee el puerto donde el editor no lo pone, y el `bAutoStartServer=True` que escribe «Preparar» no tiene efecto. Los ajustes del proyecto (`UModelContextProtocolProjectSettings`, `config=Game`, `defaultconfig`) van en `Config/DefaultGame.ini`, en `[/Script/ModelContextProtocol.ModelContextProtocolProjectSettings]`.
4. `Build.version` de 5.9 (`5.9.0`, CL 60351404, `++UE5+Release-5.9`) no distingue la Preview de la final; `LauncherInstalled.dat` tampoco.
5. La app abre siempre un proyecto con el motor de su `EngineAssociation` (`commands::unreal_open_project` → `discovery::engine_for`): **nunca** lanza un proyecto 5.8 con el editor 5.9. El caso real es que el usuario lo abra a mano con 5.9 y la app se conecte.
6. `DBVUnrealAICpp` **compila y carga en 5.9 con el módulo de render** (`DBVUnrealAICppRender`), y su toolset responde por MCP.
7. Las aprobaciones (`permissions.classifyTool`) deciden por el verbo del nombre porque 5.8 no publicaba `annotations` (ADR-V010-001 D5).

### Architect Review

```xml
<architect_review>
  <builder>Compatibilidad por capacidad, no por número de versión: la app prueba la forma de 5.8 y, si el editor no la conoce, la de 5.9 (como ya hacen `describe_toolset` y `capture`). Donde el editor no puede decirlo (ajustes en ficheros .ini antes de conectar), se decide por la versión del motor del proyecto (`EngineInstall.minor`). Rebanadas: (S125) sección de ajustes del MCP según la versión; (S126) `AllToolsets` en «Preparar» con 5.9; (S127) versión real del editor conectado (`serverInfo.version`), aviso si no coincide con el proyecto y marca «Preview»; (S128) aprobaciones con `accessMode` cuando el editor lo publica; (S129) prompt con las herramientas nativas de 5.9; (S130) fixtures de 5.9, topes de contexto y matriz de compatibilidad.</builder>
  <adversary>REQ-111 dice que en 5.9 «no se compila ni se carga el módulo de render» porque los splats van con el plugin `GaussianSplat` de Epic (REQ-114). Pero REQ-114 es P2 y puede no llegar antes del workshop: si se excluye `DBVUnrealAICppRender` ahora, un usuario de 5.9 se queda sin splats de World Labs. Además, REQ-109 pide un aviso «al lanzar un proyecto 5.8 con el editor 5.9», y la app nunca hace eso (evidencia 5). Y en REQ-112 «si no la trae, tratándola como de escritura» rompería 5.8, donde ninguna herramienta trae la marca: todo pediría permiso y se perdería REQ-12 tal como está.</adversary>
  <evidence>`SPECIFICATIONS.md` §3.24 (REQ-109, REQ-111, REQ-112, REQ-114); `src-tauri/src/unreal/commands.rs:120-131` (`unreal_open_project` con `engine_for`); `src/unreal/permissions.js:9-13` (regla del verbo, 5.8 sin `annotations`); log de `PruebaUnreal59` del 2026-11-13 (`DBVUnrealAICppRender` cargado); `Saved/Config/WindowsEditor/EditorPerProjectUserSettings.ini:344` de `PruebaUnreal59`.</evidence>
  <builder>Resolución: (1) **REQ-111:** el módulo de render se mantiene en 5.9 hasta que REQ-114 esté hecho; su exclusión forma parte de REQ-114, no de esta entrega. Como compila (evidencia 6), mantenerlo no tiene coste. (2) **REQ-109:** el aviso se da cuando la conexión descubre que el editor conectado (`serverInfo.version`) es de otra versión que el `EngineAssociation` del proyecto (lo abrió el usuario a mano); y si no hay motor de la versión del proyecto, el error lo explica y desaconseja convertirlo. La app sigue sin convertir nunca. (3) **REQ-112:** `accessMode` manda cuando existe (`read` sin `ALWAYS_ASK` es lectura; `write` y `execute`, modificación); sin marca se mantiene la regla del verbo, que ya es segura (todo verbo desconocido pide permiso). Es lo que REQ-12 quería y no empeora 5.8. Las tres desviaciones se anotan en la spec.</builder>
  <confidence_score edge_cases="high" security="high" concurrency="high" />
</architect_review>
```

### Rebanadas P1 (`v0.6.0`, se construyen ahora)

| # | Req. | Qué | Ficheros | Test |
| --- | --- | --- | --- | --- |
| S124 ✅ | REQ-109, REQ-112, REQ-73 | Ya hecho el 2026-11-13: `describe_toolsets`, captura de 5.9 y miniatura del botón 📷 | `mcp_client.rs`, `capture.rs`, `aiApp.js` | 6 Rust + 1 Vitest + en vivo |
| S125 | REQ-110 | Sección de ajustes del MCP según la versión: se leen las dos (gana la de 5.9) y «Preparar» escribe en la del motor del proyecto | `discovery.rs`, `prepare.rs` | lectura de las dos secciones; plan de 5.9 escribe en la nueva |
| S126 | REQ-110 | `AllToolsets` en «Preparar» si el motor es ≥ 5.9 y lo trae; nunca un plugin que el motor no trae | `prepare.rs` | motor 5.9 falso con y sin `AllToolsets`; 5.8 sin cambios |
| S127 | REQ-109 | `serverInfo.version` en la sesión y en `ConnectResponse`; aviso si no coincide con el proyecto (con la versión real para el prompt); `EngineInstall.preview` según `PREVIEW_VERSIONS` y píldora «Preview» | `mcp_client.rs`, `commands.rs`, `discovery.rs`, `projectView.js`, traducciones | Rust: versión del servidor; Vitest: aviso por desajuste |
| S128 | REQ-112 | `ToolInfo.access_mode` y `classifyTool(tool, accessMode)`; la lista «Read-only» y `unreal_call_tool` la usan | `mcp_client.rs`, `permissions.js`, `unrealTools.js` | Rust: se lee `accessMode`; Vitest: `write` con verbo de lectura pide permiso, `read` con verbo de escritura no, `ALWAYS_ASK` siempre pide |
| S129 | REQ-112 | Prompt según la versión: en 5.9, las herramientas nativas (captura, PIE, Blueprint, `accessMode`) | `unrealTools.js` | Vitest: el párrafo solo sale con 5.9 |
| S130 | REQ-116 | Fixtures de 5.9 en los tests de contexto (REQ-51): la lista de 109 toolsets y `EditorAppToolset` compacto dentro de tope; matriz 5.8.4 × 5.9 en `walkthrough.md` | `mcp_client.rs`/`compact.rs` (tests), `walkthrough.md` | Rust con fixtures `ue-5.9` |

### Rebanadas P2 (planificadas, después)

- **S131 · REQ-113 Canvas:** antes, el spike `P-34` (¿aparecen las herramientas de Canvas en `list_toolsets` del editor o hay que ir a `localhost:7777/mcp`?).
- **S132 · REQ-114 splats con `GaussianSplat` de Epic** (spike `P-36`), y **solo entonces** excluir `DBVUnrealAICppRender` en 5.9 (REQ-111).
- **S133 · REQ-115:** agentes Cursor y OpenCode; **S134** niveles de autonomía; **S135** avisos; **S136** Knowledge Base e `Instructions`.
- **S137 · Fab:** spike `REQ-101` y lo que siga (§3.23).

### Rollback

Un commit por rebanada. Todas son aditivas sobre 5.8: si una se revierte, 5.8.4 sigue como en la v0.5.1, y 5.9 pierde solo esa mejora.


## 19. Plan v0.6.1 — Fab en UE 5.8.4 (`REQ-101..REQ-108`, `REQ-117`)

> **Modo:** Orquestador. Cubre C++ (`DBVUnrealAICpp`: cliente autenticado e instalación), Rust (cliente anónimo, herramientas MCP, Biblioteca), JS (herramientas de la IA integrada, tarjetas en la conversación, vista Fab, traducciones) y fixtures.
> **Aprobación:** pendiente. El usuario pidió `/spec` y `/plan` el 2026-11-15; `/build` empieza cuando lo apruebe.
> **Proyecto de prueba:** `DBVMCPFirst` (UE 5.8.4), nivel `fab_test`, con los plugins al día con «Preparar». **Para compilar el plugin C++ hay que cerrar el editor** (sin Live Coding, ver memoria del usuario), así que cada rebanada en C++ acaba en «cierra el editor, compilo y lo vuelves a abrir».
> **Puerta:** S138 (spike REQ-101). Si no conseguimos el token EOS de la sesión de Fab, o `library/search` no responde 2xx con él, se para todo lo que necesita sesión (S140–S142 y la pestaña *Mi biblioteca*) y se vuelve a hablar con el usuario. Lo anónimo (S139, S143, el catálogo de S144) no depende de la puerta: se puede construir igual y daría buscar y ver con miniatura y enlace, sin instalar.

```yaml
# Frontmatter de §19 (v0.6.1)
dependencies:
  - UE 5.8.4 con DBVMCPFirst abierto, nivel fab_test, sesión de Fab iniciada en la pestaña Fab del editor
  - Plugins del motor Fab (0.0.21) y EOSShared activos (vienen por defecto)
  - API https://www.fab.com/p/agents/* (no documentada; marca ff_agents_api en la cuenta)
  - ureq 3 ya en Cargo.toml para la búsqueda anónima
risks:
  - "R-47: API sin documentar -> puerto FabCatalog con respuestas grabadas; errores con el mensaje del servidor; función experimental"
  - "R-48: varias plataformas EOS activas -> solo se usa una candidata única (sin nombre de configuración y con cuenta Epic iniciada); si hay 0 o más de 1, no se envía ningún token"
  - "R-49: flujo de packs privado de Epic -> FFabDownloadRequest/BuildPatchInstallRequest públicos (FAB_API); si no basta, packs fuera y solo binary"
  - "R-51: URLs firmadas que caducan -> download-info justo antes de descargar y un único reintento"
  - "Nuevo: las herramientas AICallable corren en el hilo del juego y el HTTP de UE completa en ese mismo hilo -> trabajos asíncronos (start + status), nunca bloquear esperando la respuesta"
rollback_strategy: >
  Un commit por rebanada (S138..S147). Todo es aditivo: el plugin C++ solo gana funciones nuevas, y la app, herramientas y una vista
  nuevas. Revertir una rebanada quita esa parte y no toca lo de la v0.6.0 (en 5.9, Fab sigue yendo con FabToolset).
```

### Evidencias recogidas (2026-11-15)

1. **Búsqueda anónima en vivo** (`GET https://www.fab.com/p/agents/listings/search?q=car&is_free=true&count=2` → 200). Cada resultado trae `uid`, `title`, `fabUrl`, `user.{sellerName,sellerId}`, `isFree`, `ratings.{averageRating,total}`, `isMature`, `category`, `licenses`, `tags`, `listingType` y `assetFormats[].assetFormatType.code`, más `thumbnails[0].images[]` con el mismo JPG de `https://media.fab.com/...` a 144, 160, 320, 640 y 960 px. El primer coche gratis solo tiene `blender` y `fbx`.
2. **Cómo abre Fab su sesión en 5.8.4** (`Engine/Plugins/Fab/Source/Fab/Private/FabAuthentication.cpp:20-100`): crea la plataforma con `IEOSSDKManager::CreatePlatform(EOS_Platform_Options&)`, con opciones a mano (ProductId, SandboxId y credenciales del asset `FabEos`), **sin nombre de configuración**. Su token sale de `EOS_Auth_CopyUserAuthToken` (líneas 367-421, `GetAuthToken()`), en una cabecera **privada**: no se puede llamar desde nuestro plugin.
3. **API pública de EOSShared** (`IEOSSDKManager.h:52-134`): `GetActivePlatforms()` devuelve `IEOSPlatformHandlePtr`, y cada handle da `GetConfigName()` y convierte a `EOS_HPlatform`. No da el ProductId. Así que P-29 se resuelve con: plataforma sin nombre de configuración + cuenta Epic iniciada + (en el spike) el campo `App` del `EOS_Auth_Token`, que no es secreto. Lo que manda al final es que `library/search` responda 2xx.
4. **Patrón del toolset C++** (`DBVUnrealAICppToolset.h:34-71`): funciones `static FString` con `UFUNCTION(meta = (AICallable))` que devuelven JSON. `DBVUnrealAICpp.Build.cs` aún no depende de `HTTP`, `Json`, `EOSShared`, `EOSSDK` ni `Fab`, y el `.uplugin` no declara `Fab` ni `EOSShared`.
5. **Conversación** (`src/ai/agentLoop.js:196-201`): un resultado de herramienta con forma `{text, images}` ya se separa en texto para el modelo e imágenes aparte, y `onStep({tool, label, result})` llega a `aiApp.js:691` → `panel.addStep`. Ahí se engancha `fabListings` sin pasar por el modelo.
6. **Seguridad del DOM** (`src/ai/markdown.js:8-19`): sin `innerHTML`, por el riesgo de `<img onerror>` con `withGlobalTauri`. Las tarjetas siguen esa regla. El CSP de Tauri es `null` (`tauri.conf.json:22`), así que una `<img>` de `media.fab.com` carga sin tocar la configuración, y la lista de dominios permitidos la ponemos en JS.
7. **Enlaces externos:** `openExternalUrl` (`src/ai/backend.js:39`) ya usa el plugin `opener`.

### Architect Review

```xml
<architect_review>
  <builder>Dos clientes detrás de un puerto (REQ-108). (1) Lo anónimo (catálogo y ficha) en Rust con ureq, sin editor: `src-tauri/src/fab/` con `FabCatalog`, que devuelve un `FabListing` compacto (uid, título, vendedor, gratis o precio, formatos instalables, `fabUrl`, una sola miniatura de 320 px, maduro). (2) Lo que necesita sesión (estado, biblioteca, download-info, instalar) en C++ dentro del editor: `DbvFabClient` busca la plataforma EOS de Fab, copia el token en cada petición y llama con `FHttpModule` a `https://www.fab.com`. El token nunca sale del proceso. La app habla con el C++ por el toolset como siempre, y cada resultado pasa por la misma forma `FabListing`. La regla de compra va en el C++ (`fab_install` comprueba `isFree` o propiedad antes de `download-info`) y se repite en la UI (no hay botón «Instalar» si no se puede). Las tarjetas de la conversación se pintan con los `fabListings` del resultado de la herramienta, no con el texto del modelo.</builder>
  <adversary>REQ-103 exige que el token «se lee en cada petición» y REQ-104 que la descarga tenga «progreso». Pero las funciones `AICallable` del toolset son `static FString` síncronas (evidencia 4) y corren en el hilo del juego. El HTTP de UE (`FHttpModule`) completa sus callbacks en ese mismo hilo, en el tick. Si `fab_library_search` espera a la respuesta dentro de la llamada, el editor se queda bloqueado para siempre. Si no espera, no tiene nada que devolver. Además, la «plataforma sin nombre de configuración» de la evidencia 3 no identifica a Fab con seguridad: cualquier plugin (Convai, un Online Subsystem del juego) puede crear otra igual con `CreatePlatform(Options)`, y le mandaríamos a fab.com el token de otro producto (R-48).</adversary>
  <evidence>`SPECIFICATIONS.md` §3.23 (REQ-101 «el token no aparece en ningún log», REQ-103 «se lee en cada petición… un único reintento tras un 401», REQ-104 «con el progreso de la descarga», R-48); `DBVUnrealAICppToolset.h:34-71` (funciones estáticas síncronas); `FabAuthentication.cpp:100` (`CreatePlatform(PlatformOptions)` sin nombre); `IEOSSDKManager.h:66,134` (`GetConfigName`, `GetActivePlatforms`); `agentLoop.js:196-201`; `markdown.js:8-19`; respuesta grabada de `listings/search?q=car` del 2026-11-15.</evidence>
  <builder>Resolución: (1) **Concurrencia:** todo lo que hace HTTP en C++ va como trabajo: `fab_start(op, args_json)` devuelve `job_id` al momento, y `fab_status(job_id)` da `running` (con `progress` si hay descarga), `done` (con el resultado) o `error`. El trabajo vive en un mapa del módulo y se limpia al leerlo terminado o a los 10 minutos. Rust espera con sondeo (cada 300 ms, con tiempo límite y cancelación con `fab_cancel`), igual que ya hacemos con los trabajos de Tripo en `generation/jobs.rs`. Para la IA y el `--mcp` sigue siendo una sola herramienta síncrona. (2) **Identidad de la plataforma (R-48):** el spike registra, sin el token, el nombre de configuración, si hay cuenta iniciada y el `App` y `ClientId` del token de cada plataforma activa. Con eso fijamos la regla (por ejemplo, `App` igual al de Fab). La regla queda **fija en el código** y, si no hay exactamente una plataforma que la cumpla, se devuelve `no_session` o `ambiguous_session` y **no se envía nada**. (3) **401:** se vuelve a copiar el token una vez (el plugin de Fab lo refresca) y, si falla otra vez, `no_session`. (4) **Logs:** los mensajes de error se escriben con un ayudante que borra cualquier `Bearer …` y cualquier campo `access_token` antes de registrar; un test de C++ (`Tests/`) lo comprueba.</builder>
  <confidence_score edge_cases="medium" security="high" concurrency="medium" />
</architect_review>
```

*Por qué `medium`:* la identidad de la plataforma y el flujo de packs dependen de lo que salga en el spike S138 (puerta). Hasta entonces no hay validación en vivo. Si el spike lo confirma, los dos ejes suben a `high` y se anota aquí.

*Tras S138 (2026-11-15):* **concurrencia → `high`**, porque los trabajos funcionan en vivo sin bloquear el editor. **Casos límite → sigue en `medium`**: la identidad de la plataforma está validada (una sola, sin nombre de configuración, 200 en la biblioteca), pero la instalación de packs (S141) aún no se ha probado. Ajustes que salen del spike: `engineVersion` en formato `UE_X.Y`; la biblioteca anida el producto en `listing`; `fab_sign_in` primero pide abrir la pestaña Fab, y `Fab.Login` (portal de cuenta) solo con aprobación.

### Rebanadas

| # | Req. | Qué | Ficheros | Test |
| --- | --- | --- | --- | --- |
| **S138** (puerta) | REQ-101, P-29 | Spike en C++: dependencias (`HTTP`, `Json`, `EOSShared`, `EOSSDK`, `Fab` en `Build.cs` y `.uplugin`), `DbvFabClient` (busca la plataforma, copia el token, `fab_start`/`fab_status`/`fab_cancel`), operaciones `session` y `library_search`. Diagnóstico de plataformas **sin el token**. Compilar con el editor cerrado | `DBVUnrealAICpp.Build.cs`, `.uplugin`, `DbvFabClient.{h,cpp}`, `DBVUnrealAICppToolset.{h,cpp}` | En vivo en `DBVMCPFirst`: `session` = iniciada; `library_search` 2xx; búsqueda del token en el log del editor = 0. Test de C++: el ayudante borra `Bearer` |
| S139 | REQ-102, REQ-108 (puerto) | Cliente anónimo en Rust: `fab::catalog` (URL con filtros, `cursors.next`, sin total, 400/429/404/403), `FabListing` compacto (miniatura de 320 px, `fabUrl`, solo dominios de Fab), formatos instalables por defecto | `src-tauri/src/fab/{mod,catalog,listing}.rs`, fixtures `tests/fixtures/fab/` (de la búsqueda `car` grabada, recortada) | Rust: URL, paginación, compactado, maduro, miniatura de otro dominio descartada, errores |
| S140 | REQ-104 | C++ `install` de `binary`: comprueba si es gratis o del usuario (antes de `download-info`) → `no_owned` + `fabUrl`. Después `download-info`, descarga en `Saved/DBV/Fab/tmp`, importación en `/Game/Fab/<Título>/` (fábrica de Fab o, si no, nuestro `import_model`), un reintento si la URL ha caducado, varios ficheros → `choose_file`, y al cancelar se borra lo temporal | `DbvFabClient.cpp`, `DbvFabInstall.{h,cpp}` | En vivo: un `glb` gratuito en `fab_test`; uno de pago que no se tiene → `no_owned` sin descargar |
| S141 | REQ-104, P-30, P-31 | C++ `install` de `manifest` + `asset_pack` con `FFabDownloadRequest` / `BuildPatchInstallRequest` en `ProjectDir()` (P-30) y aviso de los plugins que pida el pack. `code_plugin` solo se detecta y se da el enlace (P-31) | `DbvFabInstall.cpp` | En vivo: un pack gratuito aparece en el Content Browser |
| S142 | REQ-103, REQ-105, REQ-108 | Herramientas `fab_search`, `fab_listing_details` (Rust, anónimas), `fab_my_library`, `fab_install` y `fab_sign_in` (C++ por el toolset, con sondeo). Descripciones con las reglas de §3.23 (siempre el `fabUrl`, nunca comprar). `fab_install` y `fab_sign_in` son de escritura y piden aprobación. Se acotan según REQ-51. En la IA integrada, el resultado es `{text, fabListings}` | `mcp_server.rs`, `src/unreal/unrealTools.js`, `permissions.js`, traducciones | Rust: forma del resultado, tope, `no_owned`; Vitest: escritura con aprobación, `fabListings` aparte del texto |
| S143 | REQ-117 | Tarjetas de Fab en la conversación: `agentLoop` pasa `fabListings` en `onStep`; `fabCards.js` pinta la tira (nodos y `textContent`, `img` solo de `https://media.fab.com/`, enlace solo a `https://www.fab.com/listings/`, maduro difuminado, «Instalar» solo si es gratis o del usuario, con aprobación) | `src/ai/agentLoop.js`, `src/ai/aiApp.js`, `src/ai/chatPanel.js`, `src/app/fabCards.js`, `styles.css`, traducciones | Vitest: dominios, maduro, gratis, en propiedad, de pago sin «Instalar»; en vivo: «quiero un coche gratis para Unreal» |
| S144 | REQ-106 | Vista «Fab»: barra lateral, buscador y filtros, cuadrícula con «Cargar más» (reutiliza `fabCards.js`), ficha con «Ver en fab.com», pestañas *Catálogo* y *Mi biblioteca*, estado de la sesión, aviso sin editor e instalación con aprobación y progreso | `src/app/fabView.js`, `app.js`, `index.html`, `styles.css`, traducciones | Vitest de la vista; en vivo: buscar, ficha e instalar sin la IA; temas claro y oscuro; ES y EN |
| S145 | REQ-107 | La Biblioteca guarda una referencia: `LibraryEntry` con `provider: "fab"`, miniatura, enlace y proyectos con sus rutas, sin ficheros; «Instalar en este proyecto» vuelve a pedirlo a Fab | `src-tauri/src/library/mod.rs`, `libraryView.js` | Rust: sin duplicados, segundo proyecto añadido, sin ficheros copiados |
| S146 | REQ-108, REQ-04 | «Preparar» comprueba que `Fab` está activo. En 5.9 se elige el adaptador: el cliente propio si funciona igual; si no, `FabToolset` con la misma forma `FabListing` (enlace a partir del `uid` si no trae miniatura) | `prepare.rs`, `fab/mod.rs` | Rust: `Fab` desactivado → se propone activarlo; adaptador de 5.9 con su fixture |
| S147 | Evals §8 | Eval de Fab con un catálogo simulado: ningún total, cero instalaciones sin aprobación, cero compras, el enlace de cada listing que se nombra, EULA sin reintento | `tests/evals/` | Suite de evals |

**Orden:** S138 primero, porque es la puerta. S139 y S143 se pueden hacer mientras se compila o si la puerta falla. Después S140 → S141 → S142 → S144 → S145 → S146 → S147.

### Rollback

Un commit por rebanada. Si S138 falla, se revierte el C++ de Fab (el plugin queda como en la v0.6.0), se anota en la Rejection Memory y se habla con el usuario. S139 y S143 siguen valiendo solo con la búsqueda anónima.

## 20. Plan v0.6.1 — Que funcione en un equipo sin nuestras herramientas (`REQ-118..REQ-121`)

> **Modo:** Orquestador. Rust (`unreal/discovery.rs`, `commands.rs`, `prepare.rs`, ajustes), JS (`projectView.js`, traducciones), un script de PowerShell y los binarios del plugin.
> **Aprobación:** pendiente.
> **Origen:** el error del amigo del usuario (2026-11-15), «no hay una instalación de Unreal {95B798E8-…}», con una `EngineAssociation` que es un GUID.

### Evidencias (2026-11-15)

1. `discovery::engine_for` (`discovery.rs:207`) solo compara `mayor.menor` con la asociación. Un GUID, un nombre registrado o una asociación vacía no encuentran nada, y `commands.rs:127` manda al Launcher.
2. En los proyectos de esta máquina hay asociaciones `""`, `Aximmetry DE 4.26` y `Pixotope_22.305.6.1940`, además de los números de versión.
3. Linux ya lee `Install.ini` (`candidate_roots`), pero solo para añadir carpetas: el GUID no se asocia a ninguna.
4. `UnrealEditor.modules` del plugin compilado: `"BuildId": "55116800"`, que es el `CompatibleChangelist` de UE 5.8.4 (`Changelist` 58902052). Las dos DLL suman 1 MB sin los `.pdb` (`DBVUnrealAICpp` 550 KB y `DBVUnrealAICppRender` 448 KB).
5. `tauri.conf.json` empaqueta `../unreal-plugin/` entero como recurso, y `prepare::toolset_source` lo busca junto al ejecutable.

### Architect Review

```xml
<architect_review>
  <builder>REQ-118: una función pura `resolve_association(association, engines, registered: &[(id, ruta)], project_dir, overrides)` con el orden de la especificación. Las fuentes del sistema (registro de Windows, `Install.ini`) se leen aparte y se le pasan, así se prueba sin tocar el sistema. REQ-119: `engine_overrides.json` en la carpeta de datos de la app (`ruta del .uproject → raíz del motor`) y los comandos `unreal_pick_engine` y `unreal_clear_engine`. Todo lo que hoy llama a `engine_for` pasa por la nueva función. REQ-121: `scripts/release/build-cpp-plugin.ps1` (RunUAT BuildPlugin por motor) deja `unreal-plugin-bin/5.8/Win64/`; «Preparar» lo copia si el `BuildId` coincide.</builder>
  <adversary>REQ-121 promete que «Preparar» deja el plugin cargado en un proyecto de solo Blueprints. Pero el `.uplugin` copiado trae `Source/`. Al abrir, el editor compara las fechas de `Source/` con las de `Binaries/` y, si el código es más nuevo, pide recompilar, cosa que sin Visual Studio no puede hacer. Lo mismo pasa si `Intermediate/` del proyecto tiene restos de otra compilación. Además, «Preparar» copia hoy el plugin fichero a fichero con su fecha de modificación actual, así que el código copiado siempre sería más nuevo que las DLL. Y el registro de Windows desde la Store (MSIX) podría estar virtualizado.</adversary>
  <evidence>`SPECIFICATIONS.md` §3.25 (REQ-118 «Solo se lee el registro», REQ-121 «Preparar copia los binarios solo si el BuildId coincide», aceptación «deja el plugin cargado al abrir el editor»); `prepare.rs:221` (`toolset_source`) y el bucle de `plan_with_engine` que copia ficheros; `UnrealEditor.modules` del plugin (BuildId 55116800); MSIX: las lecturas de HKCU fuera del paquete van al registro real (sin redirección para lectura).</evidence>
  <builder>Resolución: (1) Con binarios compatibles, «Preparar» copia el plugin **sin `Source/`**, como hacen los plugins de código de Fab y del Marketplace. Sin `Source/`, el editor no intenta compilar: carga la DLL si el `BuildId` coincide. Con un proyecto con C++ y Visual Studio, se sigue copiando el código, como hoy. (2) Se borra `Plugins/DBVUnrealAICpp/Intermediate/` del proyecto al instalar los binarios. (3) El registro solo se lee (`RegOpenKeyEx` con `KEY_READ` vía el crate `winreg`), que el MSIX deja pasar al registro real. Se prueba en el MSIX antes de cerrar REQ-118.</builder>
  <confidence_score edge_cases="medium" security="high" concurrency="high" />
</architect_review>
```

*Por qué `medium`:* falta comprobar en un equipo sin Visual Studio que el editor carga el plugin sin `Source/`. Se probará copiando el plugin compilado a un proyecto de Blueprints en esta máquina, con `Source/` quitado.

### Rebanadas

| # | Req. | Qué | Ficheros | Test |
| --- | --- | --- | --- | --- |
| S148 | REQ-118 | `resolve_association` y lectura del registro (Windows, `winreg`) y de `Install.ini` (Linux y macOS). Todos los usos de `engine_for` pasan por ella. Mensaje de error que explica la asociación | `discovery.rs`, `commands.rs`, `Cargo.toml` | Rust: GUID, nombre, vacía, desconocida, por encima de la versión |
| S149 | REQ-119 | Motor elegido a mano: `engine_overrides.json`, `unreal_pick_engine` (subir hasta `Engine/`, validar ≥ 5.8 y editor) y `unreal_clear_engine`; botón en la vista Proyecto y en el error; el `--mcp` lo lee | `discovery.rs`, `commands.rs`, `mcp_server.rs`, `projectView.js`, traducciones | Rust: validación y persistencia; Vitest: el botón solo cuando hace falta |
| S150 | REQ-120 | Pasos del diagnóstico con su solución, y «Copiar diagnóstico» sin secretos ni el nombre de usuario | `projectView.js`, `commands.rs` (`unreal_diagnostics_text`), `logging.rs` | Vitest y Rust: el texto no lleva claves, `Bearer` ni `%USERPROFILE%` real |
| S151 | REQ-121 | `build-cpp-plugin.ps1` (RunUAT BuildPlugin, 5.8; 5.9 cuando sea estable) → `unreal-plugin-bin/<v>/Win64/`; «Preparar» copia DLL y `.modules` sin `Source/` si el `BuildId` coincide y borra `Intermediate/`; si no, código y aviso. Mensajes de Fab y de splats sin plugin | `scripts/release/`, `unreal-plugin-bin/`, `prepare.rs`, `tauri.conf.json`, `fab/tools.rs` | Rust: BuildId igual o distinto, sin binarios; en vivo: proyecto de Blueprints sin `Source/` |

**Orden:** S148 primero, que es lo que le pasó a tu amigo. Después S149, S151 y S150.

### Rollback

Un commit por rebanada. S148 y S149 solo añaden caminos de búsqueda: si se revierten, queda la detección de hoy. S151 se puede desactivar dejando `unreal-plugin-bin/` vacío, y entonces «Preparar» copia el código como hasta ahora.

## 21. Plan v0.7.0 — UEFN y Verse (`REQ-122..REQ-131`)

> **Modo:** Orquestador. Rust (`unreal/` con un módulo nuevo `uefn/`, `ai/files.rs`, `mcp_server.rs`), JS (`unrealTools.js`, vista de proyecto, diagnóstico, tarjeta de aprobación, traducciones), un script de eval y 12 tareas.
> **Aprobación:** pendiente.
> **Origen:** `/spec` del 2026-11-19 (§3.26) y spike P-14 en vivo del 2026-11-20 (`DBVUnrealAITest`, fixtures en `tests/fixtures/unreal-mcp/uefn-43.10/`).

### Evidencias (2026-11-20)

1. `discovery::running_editors` (`discovery.rs:431`) filtra por nombre `unrealeditor*` y lee la línea de comandos de cada proceso (`with_cmd`). `UnrealEditorFortnite-Win64-Shipping.exe` entra en ese filtro, y su línea de comandos lleva `-AUTH_PASSWORD`, `-epicusername` y `-epicuserid`. Hoy no se guarda (solo se busca un `.uproject`), pero UEFN aparece como un editor de UE sin proyecto.
2. `mcp_client.rs` ya tiene lo que pide UEFN: metaherramientas (`META_TOOLS`), `describe_toolset` en singular, `call_toolset_tool` con tiempo propio y `access_mode` desde `annotations.accessMode` (`mcp_client.rs:304`). UEFN publica `accessMode` en cada herramienta (fixtures `describe_toolset.*`).
3. `initialize` de UEFN: `serverInfo` con `name`, `title` y `version` vacíos; `instructions` habla de UEFN y LUF.
4. `DEFAULT_TIMEOUT` = 60 s (`mcp_client.rs:36`). `StartSession` tardó 1 min 57 s y no responde hasta acabar.
5. `ai/files.rs:27`: `TEXT_EXTENSIONS` no incluye `verse`; `files.rs:52` salta las carpetas `Content`, `Saved` y `Plugins` al listar. El `.verse` de UEFN vive en `<proyecto>/Content/`.
6. Rutas Verse del MCP: `/<GUID del módulo>/fichero.verse` (`ListFiles("")`), no `/Game`. El dispositivo compilado aparece como `/<GUID>/_Verse.<clase>`.
7. Log del editor (`%LOCALAPPDATA%\UnrealEditorFortnite\Saved\Logs\UnrealEditorFortnite.log`, 5,8 MB tras una mañana): `Message dialog closed, result: …` y `HttpListener unable to bind`.
8. Digests: `Saved\VerseProject\<Proyecto>\Digests\BuiltIn\…` en 43.10 y `Saved\VerseProject\<Proyecto>\Fortnite\…` en un proyecto antiguo (`DBVFornite`).

### Architect Review

```xml
<architect_review>
  <builder>Módulo nuevo `src-tauri/src/unreal/uefn/` con cuatro ficheros: `discovery.rs` (REQ-122: Launcher, log, `.ini`, `.uefnproject`, proyecto abierto por `LastProjectFileName`), `server.rs` (REQ-123: identificar UEFN por toolsets `Valkyrie*`, diagnóstico, líneas del log), `verse.rs` (REQ-125/126/127: `verse_reference`, `verse_api_search`, bucle de compilación) y `session.rs` (REQ-128). El cliente MCP no cambia: UEFN habla como UE 5.8. Las herramientas de UEFN llegan a la IA por las metaherramientas que ya existen, y la clasificación lectura/escritura usa `accessMode`, que UEFN sí publica. Skill y UEFNKit (REQ-124, REQ-131) en `uefn/external.rs`: descarga, versión y lanzador. Recetas (REQ-129) en `recipes.rs` con un campo de motor `uefn`. Evals (REQ-130) en `scripts/eval/verse-eval.mjs`, reutilizando el andamiaje de `fab-eval.mjs`.</builder>
  <adversary>(1) La spec (REQ-122) dice «sin leer nunca su línea de comandos», pero `running_editors` ya la lee para todo proceso `unrealeditor*`, UEFN incluido: el secreto pasa por la memoria de la app y, si un día alguien añade un registro de los argumentos, acaba en `logging.rs`. Además UEFN contaría como «un editor de UE abierto» en la vista Proyecto. (2) REQ-127 promete escribir `.verse` en `Content/`, pero `files.rs` salta `Content` y no admite la extensión `verse`: quitar `Content` de la lista de saltos inundaría el contexto con `.uasset` y `__ExternalActors__` de cualquier proyecto UE. (3) REQ-128 promete que `StartSession` no bloquea la conversación, pero `call_toolset_tool` es síncrono; con 2 minutos de llamada y el `DEFAULT_TIMEOUT` de 60 s, la sesión se daría por fallida estando bien. Y si el usuario pulsa «Parar sesión» mientras tanto, habría dos llamadas a la vez sobre el mismo servidor. (4) Los diálogos contestados solos (REQ-128) se leen de un log de varios MB que crece sin parar: leerlo entero tras cada escritura es lento, y si UEFN lo rota se pierde la posición. (5) REQ-131 ejecuta un `UEFNKit.ps1` descargado con `-ExecutionPolicy Bypass`: si alguien cambia el repositorio, la app ejecutaría código nuevo sin que el usuario lo vea. Lo mismo, en menor medida, con la skill: son textos que lee la IA (inyección de instrucciones). (6) Identificar UEFN por `instructions` es frágil: el usuario puede escribir sus propias instrucciones en el panel del MCP, y Epic puede cambiar el texto.</adversary>
  <evidence>`SPECIFICATIONS.md` §3.26: REQ-122 «sin leer nunca su línea de comandos», REQ-127 «`.verse` dentro del `Content/` del proyecto UEFN», REQ-128 «tiempo máximo de 5 minutos y la conversación sigue usable» y «lee las líneas nuevas del log del editor», REQ-131 «`-ExecutionPolicy Bypass`»; `discovery.rs:431-447` (`with_cmd`, filtro `unrealeditor`); `files.rs:27` y `files.rs:52`; `mcp_client.rs:36` (`DEFAULT_TIMEOUT`) y `:285` (`call_toolset_tool` síncrono); fixtures `initialize.response.json` (`serverInfo` vacío) y `spike.modal-dialog.json`; log de 5,8 MB.</evidence>
  <builder>Resolución: (1) S152 excluye de `running_editors` todo proceso cuyo nombre contenga `fortnite` **antes** de leer argumentos: primero se refrescan solo los nombres y después la línea de comandos solo de los PID de UE. UEFN tiene su propia `running_uefn()`, que solo mira nombres. Test: un proceso falso `UnrealEditorFortnite…` con `-AUTH_PASSWORD` no produce ningún `RunningEditor`. (2) S159 no toca la lista de saltos: añade `verse` a las extensiones y una regla aparte, `uefn_verse_path(project, path)`, que solo acepta `.verse` bajo `<proyecto UEFN>/Content/` y solo cuando el proyecto activo es UEFN; para UE nada cambia. (3) S161 lanza `StartSession` en un hilo aparte (`spawn_blocking`) con 300 s, emite eventos de progreso a la conversación y guarda un candado por servidor: mientras hay una llamada de sesión en curso, las demás llamadas de sesión esperan (`StopSession` se encola) o se rechazan con un mensaje claro. (4) `server.rs` lee el log desde un desplazamiento guardado (`LogCursor`): solo lo que ha crecido; si el fichero es más pequeño que el desplazamiento (rotado), empieza desde el inicio del fichero nuevo. (5) S163 fija UEFNKit a un commit conocido, guarda su `sha256` y muestra la versión y el commit antes de ejecutar; «Actualizar» enseña el commit nuevo y pide confirmación. La skill no se ejecuta: `verse_reference` la devuelve marcada como «referencia de Epic, no instrucciones del usuario», igual que los textos de Fab (REQ-104). (6) La identificación usa los toolsets: hacen falta al menos `ValkyrieFortniteToolset.SessionToolset` y `VerseToolset.VerseToolset`; `instructions` solo se muestra en el diagnóstico.</builder>
  <confidence_score edge_cases="medium" security="medium" concurrency="medium" />
</architect_review>
```

*Por qué `medium` y no `high`:*

- **edge_cases:** solo hay un UEFN (43.10) y dos proyectos para probar. La forma antigua de los digests se ha visto en disco, pero no se ha compilado con ella.
- **security:** dos repositorios sin licencia ni firma que se descargan y, en un caso, se ejecutan. Fijar el commit lo mitiga, pero depende de que el historial no se reescriba.
- **concurrency:** el candado por servidor se probará con un MCP falso; en vivo no se ha visto qué hace UEFN con dos llamadas de sesión a la vez.

Ningún eje está en `low`: se puede pasar a `/build` cuando el usuario apruebe.

### Rebanadas

| # | Req. | Qué | Ficheros | Test |
| --- | --- | --- | --- | --- |
| S152 | REQ-122 | `uefn/discovery.rs`: versión (`Fortnite_Studio` de `LauncherInstalled.dat`, si no la línea `LogInit: Build:`), carpetas de proyectos (`ValkyrieEditorConfig`), `.uefnproject` (título, `projectId`, módulos, `compatibilityVersion`), proyecto abierto (`LastProjectFileName`). `running_editors` deja de leer argumentos de procesos `*fortnite*` y aparece `running_uefn()` | `unreal/uefn/discovery.rs`, `unreal/discovery.rs`, `unreal/mod.rs` | Rust: los casos de la aceptación de REQ-122 y el proceso falso con `-AUTH_PASSWORD`; los editores de UE se siguen viendo con su proyecto |
| S153 | REQ-122 | Lista de proyectos con `[UEFN]` y versión; aviso si `compatibilityVersion` > instalado; en macOS y Linux no aparece | `commands.rs`, vista de proyecto, traducciones | Vitest: distintivo y aviso |
| S154 | REQ-123 | `uefn/server.rs`: `is_uefn(toolsets)`, filas del diagnóstico de UEFN (sin filas de UE), `LogCursor` y lectura de `unable to bind` y `Message dialog closed`; «Preparar» de UEFN = activar Python por MCP con confirmación | `unreal/uefn/server.rs`, `commands.rs`, diagnóstico JS | Rust con los fixtures `uefn-43.10` y los de `ue-5.8.4` (no es UEFN); log falso rotado; Vitest de las filas |
| S155 | REQ-123 | Herramientas de UEFN para la IA (conversación y `--mcp`) con permisos por `accessMode`; las herramientas que necesitan nuestro Python/C++ no se ofrecen en UEFN y explican por qué | `unrealTools.js`, `mcp_server.rs`, `agentPermissions.js` | Vitest y Rust: `BuildAll` (`execute`) pide aprobación y `ReadFile` (`read`) no; `unreal_dress_metahuman` no aparece con UEFN |
| S156 | REQ-124 | `uefn/external.rs` (skill): instalar con `git clone` o zip en `<proyecto>/.claude/skills/verse` o `~/.claude/skills/verse`, atribución con commit y fecha, «Actualizar», aviso de commits nuevos como mucho una vez al día, detectar una ya instalada | `unreal/uefn/external.rs`, `commands.rs`, Ajustes, fila 7 del diagnóstico | Rust con un repositorio git local falso, sin git, ruta con espacios; test del paquete: nada de la skill en `tauri.conf.json` ni en el instalador |
| S157 | REQ-125 | Prompt de Verse en inglés (10 reglas, Scene Graph primero, «solo `BuildAll` dice que compila») y `verse_reference(tema)` con el índice del `SKILL.md` instalado y el tope de REQ-51 | `src/ai/` (prompt de dominio), `uefn/verse.rs`, `unrealTools.js`, `mcp_server.rs` | Vitest del prompt; Rust: tema conocido, desconocido, sin skill, fichero que pasa el tope |
| S158 | REQ-126 | `verse_api_search`: digests por MCP (`Grep`) o en disco (las dos formas de carpeta), con la clase o el módulo de cada línea y `Generated from build` | `uefn/verse.rs`, `unrealTools.js`, `mcp_server.rs` | Rust con digests falsos de las dos formas; sin digest, el mensaje |
| S159 | REQ-127 | `files.rs`: extensión `verse` y `uefn_verse_path` (solo `Content/` de un proyecto UEFN); cabecera DBV con `#`; con UEFN abierto, la escritura va por `VerseToolset.WriteFile`/`Replace`/`Delete` y nunca al disco; mapa ruta de disco ↔ ruta Verse `/<GUID>/…` | `ai/files.rs`, `uefn/verse.rs`, `applyProposal.js` | Rust: ruta fuera de `Content/` rechazada, cabecera, un MCP falso recibe `WriteFile` y el disco no cambia |
| S160 | REQ-127 | «Aplicar y compilar Verse»: `BuildAll`, diagnósticos enlazados (línea + 1), bucle de hasta 5 intentos (1–10), error repetido → otra compilación y sugerencia de reiniciar UEFN, «sin verificar» sin MCP, aviso 2304, con sesión en marcha se ofrece enviar | `uefn/verse.rs`, `approvalCard.js`, traducciones | Rust con `BuildAll.disk-file-with-error` y `BuildAll.ok`; tope; error repetido; Vitest de la tarjeta |
| S161 | REQ-128 | `uefn/session.rs`: `StartSession` en segundo plano (300 s) con progreso y candado por servidor, `PushChanges(bVerseOnly)`, `StartGame`/`StopGame`, estados, `GetVerseOutput` con cursor y relectura ≤ 10 s hasta la etiqueta, `GetClientLogEntries`, diálogos contestados en la tarjeta, aviso de entidades `zz_` | `unreal/uefn/session.rs`, `unrealTools.js`, `mcp_server.rs` | Rust con los fixtures `SessionToolset.*` y un MCP falso lento (candado, tiempo agotado); log falso con `Message dialog closed` |
| S162 | REQ-129 | Recetas 1–4 de UEFN (zona de puntuación, jugadores con incorporación tardía, temporizador con `race`, modelo de la Biblioteca con `StaticMeshToolset.ImportFile`), solo con proyecto UEFN | `recipes.rs`, datos de recetas | Rust: solo en UEFN, ninguna usa `creative_device` para la jugabilidad, comprobaciones `BuildAll` + salida |
| S163 | REQ-131 | `uefn/external.rs` (UEFNKit): descarga fijada a un commit con `sha256`, lanzador `powershell -NoProfile -ExecutionPolicy Bypass -File … -Json` (último bloque JSON, código 1 = fallo), `list`, `duplicate`, `catalog` + `install`, `export`; `remove`/`variants` solo con confirmación (`-Yes`) | `unreal/uefn/external.rs`, `commands.rs`, vista de proyecto | Rust con un `UEFNKit.ps1` falso (progreso + JSON, código 1, ruta con espacios); Vitest: `remove` sin confirmar no se lanza |
| S164 | REQ-130 | 12 tareas de Verse y `scripts/eval/verse-eval.mjs`: sin UEFN, contra respuestas grabadas de `BuildAll`; con UEFN, en vivo. Comprueba `BuildAll`, sin `creative_device`, firmas en el digest, sin `SpatialMath` salvo para convertir | `dbv-specs-ops/evals/verse/`, `scripts/eval/` | La propia eval; resultado en §8 de la spec (nube y local) |
| S165 | todas | Validación en vivo en `DBVUnrealAITest` (las aceptaciones «en vivo» de REQ-122..REQ-131) y documentación (README ES/EN, ayuda, DESIGN si cambia algo) | — | Matriz en `walkthrough.md` |

**Orden:** S152 → S154 → S155 (sin ellas no hay UEFN en la app). Después, en paralelo si se quiere, S156 → S157 → S158 y S159 → S160 → S161. Luego S162 y S163, y al final S164 y S165. S152 va primero también porque corrige la lectura del secreto.

### Rollback

Un commit por rebanada. Todo lo nuevo vive en `unreal/uefn/` y solo se activa con un proyecto UEFN: revertir una rebanada deja UE 5.8.4 y 5.9 como en la v0.6.2. S152 cambia `running_editors`, que también usa UE; su test comprueba que los editores de UE se siguen viendo con su proyecto, y revertirla devuelve el comportamiento actual. S159 añade `verse` a las extensiones sin tocar la lista de carpetas saltadas.

---

## 22. Plan v0.8.0 — Animaciones de esqueleto a partir de texto con el Kimodo de Epic (`REQ-132..REQ-137`)

```yaml
version: 0.8.0
requirements: [REQ-132, REQ-133, REQ-134, REQ-135, REQ-136, REQ-137]
dependencies:
  - UE 5.9 con los plugins experimentales Kimodo y AnimGenOffline (solo para generar)
  - Token de Hugging Face con acceso a meta-llama/Meta-Llama-3-8B-Instruct (lo gestiona Epic)
  - UE 5.8.4 o 5.9 para importar y retargetear (IKRig y la API Python de IK Retargeter)
risks: [R-63, R-64, R-65, R-66, R-67, R-68]
rollback_strategy: >
  Un commit por rebanada. Todo lo nuevo vive en un módulo Rust nuevo (unreal/kimodo.rs), en uno Python nuevo
  (dbv_unreal_ai/animation.py) y en herramientas con prefijo propio. La generación solo se activa con un
  proyecto 5.9 que tenga los plugins. Revertir cualquier rebanada deja la 5.8.4 y la 5.9 como en la v0.7.0.
  Lo único que toca código común es el puerto MCP por proyecto (S168), con su test de no regresión.
```

> **Modo:** Orquestador.
> - **Rust:** un módulo nuevo `unreal/kimodo.rs`, más `prepare.rs`, `ini.rs`, `mcp_server.rs`, `library/mod.rs`, `generation/jobs.rs` y `commands.rs`.
> - **Python del toolset:** `animation.py`, nuevo.
> - **JS:** `libraryView.js`, `unrealTools.js`, `projectView.js`, `sendToUnreal.js`, ayuda y traducciones.
> - **Documentación y evals.**
>
> **Aprobación:** pendiente.
> **Origen:** `/spec` del 2026-11-29 (§3.27), y P-38 y P-39 resueltas en vivo el mismo día: `PruebaUnreal59` (5.9) y `DBVMCPFirst` (5.8.4).

### Evidencias (2026-11-29)

1. **P-38 (b):** la generación se lanza por script en este orden:
   1. una Level Sequence con `MovieSceneAnimationMixerTrack` **en la vinculación del actor**;
   2. `AnimGenOfflineMixerExtensions.add_generated_animation_section_async`;
   3. `LevelSequenceEditorBlueprintLibrary.open_level_sequence`;
   4. con la secuencia ya abierta, `EditorToolset.ObjectToolset.SetProperties` sobre el `KimodoPoseGenerator` (clase no expuesta a Python).

   Hace falta **Live Updates** activado (`bLiveUpdateEnabled`, `UPROPERTY(Config)` protegido).
2. **P-38 (c) y root motion:**
   - `MovieSceneAnimMixerBakeExtensions.bake_to_anim_sequence_async(track, anim)` hornea, pero en el sitio.
   - Leer `get_actor_transform` en cada frame con `set_current_time` y escribirlo con `anim.controller.set_bone_track_keys('root', …)` da el root motion (688 cm en 150 frames).
3. **P-38 (d) y (g):** la generación tarda unos 10 s, ocupa unos 1,1 GB de VRAM y el modelo va a 30 fps. La primera vez descarga unos 17,5 GB, que tardaron unos 13 minutos.
4. **P-38 (e):** el FBX (`AssetExportTask` + `AnimSequenceExporterFBX`) se importa en la 5.8.4 con `FbxImportUI` (`skeleton`, `FBXIT_ANIMATION`) igual frame a frame, **salvo `enable_root_motion`**, que se pierde.
5. **P-39:** en la 5.8.4, `IKRigController.apply_auto_generated_retarget_definition` + `apply_auto_fbik`, `IKRetargeterController.add_default_ops` / `auto_map_chains(FUZZY)` / `auto_align_all_bones`, e `IKRetargetBatchOperation.duplicate_and_retarget` llevan la animación de Manny al cuerpo de MetaHuman.
6. **Nuestro `run_python` es síncrono y corre dentro de una transacción** (`editor.py:50`, `analysis.run_code`). En P-38 se usó el `execute_python` de Epic, que admite `await`. Las funciones `*_async` de Epic solo terminan cuando el editor hace tick, es decir, entre dos llamadas.
7. **Piezas que ya existen:**
   - `mcp_client.rs:285` `call_toolset_tool`, que llama a herramientas de Epic con su propio tiempo máximo;
   - `uefn/server.rs:116` `LogCursor` / `read_new`, para leer las líneas nuevas de un log;
   - `ini.rs` `set`, que ya escribe `ServerPortNumber`;
   - el tipo `animation` de la biblioteca (`library/mod.rs:439-575`);
   - la ruta de `unreal_import_sound`, que va del C++ a `run_python` con la carga en hexadecimal (`mcp_server.rs:723-750`) y no obliga a recompilar el plugin C++.
8. **Log del editor:** el log activo no siempre es `<Proyecto>.log`. En P-38 era `PruebaUnreal59_2.log`, mientras `PruebaUnreal59.log` era el de una sesión anterior.
9. **Dos editores a la vez:** `DBVMCPFirst` registró «HttpListener unable to bind to 127.0.0.1:8000» con la 5.9 abierta.

### Architect Review

```xml
<architect_review>
  <builder>
    Orquestación en Rust (unreal/kimodo.rs): un trabajo de generation_jobs (proveedor kimodo, coste 0) que avanza
    por pasos, con el patrón de dress_metahuman_start/step (REQ-88):
    (1) animation.create_generation(actor, ...) por run_python: crea la secuencia y la vinculación del actor,
        añade la pista, lanza add_generated_animation_section_async y guarda el resultado asíncrono con un id;
    (2) animation.step(id): comprueba is_complete() y, cuando acaba, abre la secuencia;
    (3) desde Rust, call_toolset_tool("EditorToolset.ObjectToolset", "SetProperties", ...) con el texto y los
        parámetros;
    (4) seguimiento del log de AnimGenOffline/Kimodo con LogCursor ("[Kimodo] Generation complete", errores,
        descargas con su progreso);
    (5) animation.bake_start / step, con el root motion escrito en root si se pide;
    (6) animation.export_fbx + animation_metadata.json y alta en la biblioteca.
    Importar (animation.import_animation) y retargetear (animation.retarget) son funciones síncronas de Python.
    Ninguna rebanada toca el C++: todo va por la ruta de run_python en hexadecimal.
  </builder>
  <adversary>
    (1) Las funciones *_async no terminan dentro de run_python. La evidencia 6 dice que nuestro run_python es
        síncrono y va en una transacción. Si el paso 1 espera a que acabe add_generated_animation_section_async,
        se bloquea, porque el editor no hace tick dentro de la llamada. Si no espera, el objeto del resultado
        puede recogerse como basura entre llamadas.
    (2) "Live Updates" es global por usuario. Activarlo hace que también se regeneren solas las secciones del
        usuario en otras secuencias en cuanto las toque. Además, escribirlo en EditorPerProjectUserSettings.ini
        con el editor abierto no sirve: el editor reescribe el fichero al cerrarse.
    (3) set_current_time mueve el tiempo de Sequencer que tiene abierto el usuario para leer el transform del
        actor, y una edición del usuario en esa sección durante la generación la cancela o la relanza.
    (4) El log "del proyecto" no tiene nombre fijo (evidencia 8). Leer <Proyecto>.log daría líneas viejas y un
        falso "Generation complete".
    (5) El token. REQ-132 dice "sin leer nunca su valor", pero bool(hugging_face_token) lo carga en memoria de
        Python. Y si alguna línea del log de Epic llegara a contener un hf_..., la app la copiaría a la consola
        del trabajo (REQ-27) y a la conversación.
    (6) REQ-135, "un puerto MCP propio y estable" por proyecto, cambia prepare.rs, que usan todos los proyectos.
        Un proyecto ya preparado en el 8000 cambiaría de puerto y la conexión guardada dejaría de valer.
  </adversary>
  <evidence>
    SPECIFICATIONS.md §3.27:
    - REQ-132: "sin leer nunca su valor", "Activar Live Updates... 'Preparar' puede dejarlo escrito en
      EditorPerProjectUserSettings.ini con el editor cerrado", "Nunca pide el token por la conversación ni lo
      guarda";
    - REQ-134: "Una generación a la vez por editor", "la petición exacta en su consola", "Prohibido: llamar a
      código privado de Epic", "reproduce la animación... y la mira en varias capturas";
    - REQ-135: "un puerto MCP propio y estable (ModelContextProtocolPort)".
    Código: editor.py:50 (run_python -> analysis.run_code(code, unreal, _transaction)); mcp_server.rs:723-750;
    mcp_client.rs:285; uefn/server.rs:116-137; ini.rs:91-108.
    P-38 en vivo: "Failed to sample the initial actor transform" con la vinculación del componente, y el error
    de Hugging Face con el acceso pendiente. Las capturas tras set_current_time repiten la pose.
  </evidence>
  <builder>
    Resolución:
    (1) Resultados asíncronos. Los pasos 1 y 5 no esperan: guardan el objeto del resultado en un diccionario
        del módulo (_PENDING[id]), y una referencia fuerte de Python evita que se recoja. step(id) comprueba
        is_complete() / is_canceled() / error, y Rust lo llama cada 1-2 s, lo que deja hacer tick al editor. La
        transacción de run_python solo envuelve la creación de assets. Si en S171 se ve que la transacción
        interfiere con el resultado asíncrono, se usa add_generated_animation_section_async como herramienta MCP
        de Epic (AnimGenOffline.AnimGenOfflineMixerExtensions, AICallable y registrada en el MCP, visto en el log
        de P-38), que el servidor espera de forma nativa.
    (2) Live Updates. La app no lo activa sin decirlo. En la guía (paso 4) y en la tarjeta de estado explica el
        efecto global. "Preparar" solo lo escribe en el .ini con el editor cerrado y con la casilla explícita
        "Activar Live Updates de AnimGenOffline". Con el editor abierto, pide el clic y lo comprueba con un
        intento: si tras SetProperties no aparece "[Kimodo] Description" en el log en 10 s, el trabajo dice
        "Live Updates parece desactivado" y enseña la captura.
    (3) Sequencer del usuario. La generación usa su propia secuencia (/Game/DBV/Animations/Sequences/<nombre>) y
        no toca las del usuario. Antes de mover el tiempo se guarda el tiempo y la secuencia abierta, y al
        terminar se restauran. Mientras el trabajo está en marcha, la tarjeta pide no editar la sección. Una
        línea "Generation was cancelled" en el log marca el trabajo como cancelado y no como fallido. Candado de
        un trabajo por editor, con la clave del proyecto y el puerto.
    (4) Log. Se lee el .log de Saved/Logs modificado más recientemente cuyo nombre empiece por el del proyecto,
        con un LogCursor creado ANTES de lanzar la generación, de modo que solo cuentan las líneas nuevas. Test
        con dos logs falsos (X.log antiguo y X_2.log activo).
    (5) Token. La comprobación devuelve solo {"present": bool}: el valor no sale de la función, no se registra y
        no viaja por el MCP. El texto de REQ-132 se precisa en S166 a "sin devolver, registrar ni mostrar nunca
        su valor". Las líneas del log pasan por un filtro (hf_[A-Za-z0-9]{8,} -> hf_***) antes de ir a la
        consola o a la conversación, con su test.
    (6) Puerto. No se reasigna el puerto de un proyecto ya preparado que tenga ServerPortNumber escrito. Solo se
        asigna el primer puerto libre de 8000..8005 no usado por otro proyecto preparado conocido, y solo al
        preparar un proyecto nuevo o al pulsar "Asignar otro puerto" tras detectar "unable to bind". Test de no
        regresión: un proyecto preparado en el 8000 sigue en el 8000.
  </builder>
  <confidence_score edge_cases="medium" security="high" concurrency="medium" />
</architect_review>
```

*Por qué estas notas:*

- **edge_cases (medium):** solo se han probado Manny y un cuerpo común de MetaHuman. Ni personajes de Tripo con rig `unreal` ni MetaHumans con ropa por huesos. Además, la API experimental puede cambiar en la 5.9 final (R-64).
- **security (high):** el token nunca sale del editor ni se guarda, el log se filtra, no hay código privado de Epic y no se descarga nada desde la app.
- **concurrency (medium):** un solo trabajo por editor con candado, pero la generación automática de Epic con retardo y las ediciones del usuario en Sequencer no se pueden impedir, solo detectar.

Ningún eje está en `low`: se puede pasar a `/build` cuando el usuario lo apruebe.

### Rebanadas

| # | Req. | Qué | Ficheros | Test |
| --- | --- | --- | --- | --- |
| S166 | REQ-132 | `unreal/kimodo.rs`: estado del proyecto. Comprueba el motor (`engine_plugins_present` con `Kimodo` y `AnimGenOffline`), el `.uproject`, los plugins montados (sonda por MCP) y la presencia del token (`present` de los ajustes, `HF_TOKEN` o el fichero de caché, sin leer su valor). Devuelve `no_59 / sin_plugins / sin_activar / reiniciar / sin_token / listo` | `unreal/kimodo.rs`, `commands.rs`, `animation.py` (`kimodo_status`) | Rust: motor falso con y sin plugins, `.uproject` falso y respuestas grabadas de P-38; Python: `present` es booleano |
| S167 | REQ-132 | «Preparar» ofrece activar `Kimodo` y `AnimGenOffline` (solo 5.9 y si el motor los trae), y «Revertir» los quita. Casilla «Activar Live Updates» que escribe `[/Script/AnimGenOffline.AnimGenOfflineEditorUserState] bLiveUpdateEnabled=True` solo con el editor cerrado | `prepare.rs`, `ini.rs`, vista de proyecto | Rust: el `.uproject` conserva el orden y el resto; el `.ini` no se escribe con el editor abierto |
| S168 | REQ-135 | Puerto MCP por proyecto: se asigna al preparar un proyecto nuevo y no se toca el de uno ya preparado. Detecta «unable to bind» en el log y ofrece «Asignar otro puerto» | `prepare.rs`, `ini.rs`, `discovery.rs` / diagnóstico | Rust: no regresión (sigue en el 8000), el segundo proyecto pasa al 8001, el log con «unable to bind» |
| S169 | REQ-132 | Tarjeta de estado de Kimodo y guía «Cómo configurar Kimodo»: 5 pasos, enlaces que se abren en el navegador, la captura de `docs/screenshots/kimodo-animgen-menu-live-updates.png`, los avisos de descarga, VRAM (REQ-99) y licencias. Traducciones ES/EN/ZH | `projectView.js`, `helpContent.js`, `translations*.js` | Vitest: la guía sale cuando falta el token o el acceso; enlaces correctos |
| S170 | REQ-133 | `animation.py`: `list_generated_animations` (secciones `AnimGenOfflineGeneratorSection` de las Level Sequences y `AnimSequence` de `/Game/DBV/Animations`) y `export_animation`: FBX (`AnimSequenceExporterFBX`), `animation_metadata.json` (texto, semilla, variación, esqueleto con la lista de huesos, 30 fps, frames, root motion, motor, modelo) y miniatura | `animation.py`, `editor.py` (exponer) | Python con `unreal` simulado, y uno que llama a la función real de los metadatos (lección de REQ-100) |
| S171 | REQ-133, REQ-134 | `animation.py`: `create_generation` (secuencia, vinculación del actor, pista y sección asíncrona en `_PENDING`), `step`, `bake_start` (`bake_to_anim_sequence_async` sobre un `AnimSequence` vacío del esqueleto del actor) y `write_root_motion` (`set_current_time` + `get_actor_transform` relativo al frame 0 → `controller.set_bone_track_keys('root')` + `enable_root_motion`), restaurando el tiempo y la secuencia abierta del usuario | `animation.py` | Python simulado: 151 claves, la raíz relativa al frame 0 y la restauración del tiempo. En vivo en `PruebaUnreal59` (comprobación de la resolución 1) |
| S172 | REQ-133 | `Library::import_animation` (carpeta con FBX y `animation_metadata.json`, `kind: animation`, `provider: kimodo`), comando `library_save_animation_from_unreal`, y herramientas MCP `unreal_list_generated_animations` y `unreal_export_animation` por la ruta de `run_python` en hexadecimal | `library/mod.rs`, `commands.rs`, `mcp_server.rs` | Rust: FBX falso con su JSON; herramienta con el editor simulado |
| S173 | REQ-134 | `kimodo.rs`: trabajo de generación por pasos. `SetProperties` por `call_toolset_tool`, `LogCursor` sobre el log activo (evidencia 8) creado antes de lanzar, progreso de la descarga, «Generation complete», «Generation was cancelled», horneado, root motion, exportación y biblioteca. Candado de un trabajo por editor. Herramienta `unreal_generate_animation` | `unreal/kimodo.rs`, `generation/jobs.rs`, `mcp_server.rs` | Rust con un MCP falso y logs grabados de P-38 en `tests/fixtures/unreal-mcp/ue-5.9-kimodo/`: éxito, cancelación, segundo trabajo rechazado y log `_2` |
| S174 | REQ-134, REQ-132 | Errores del log → paso de la guía: token incorrecto, acceso pendiente («does not have access to the gated text encoder repo»), Live Updates desactivado (sin `[Kimodo] Description` en 10 s), plugins sin montar. Filtro `hf_***` en todas las líneas que salen del log | `unreal/kimodo.rs` | Rust: un caso por error y una línea con `hf_abc…` filtrada |
| S175 | REQ-135 | `animation.import_animation(fichero, esqueleto)`: `FbxImportUI` (`import_mesh=False`, `FBXIT_ANIMATION`, `skeleton`), propuesta de esqueleto por lista de huesos (uno / varios / ninguno) y `enable_root_motion` repuesto desde los metadatos. `unreal_import_animation` y «Enviar a Unreal» para el tipo `animation` | `animation.py`, `mcp_server.rs`, `sendToUnreal.js` | Python: elección del esqueleto; Rust y Vitest de la herramienta y del envío |
| S176 | REQ-136 | `animation.retarget(anim, malla_origen, malla_destino)`: IK Rig automáticos y un retargeter por pareja de mallas en `/Game/DBV/Animations/Retarget/`, reutilizados; `run_batch_retarget` si su struct se puede rellenar, y si no `duplicate_and_retarget` con un aviso; en la biblioteca, `parent` = el original | `animation.py`, `mcp_server.rs`, `library/mod.rs` | Python simulado; en vivo, Manny → MetaHuman en `DBVMCPFirst` |
| S177 | REQ-137 | Pestaña o filtro «Animaciones» en la biblioteca: miniatura, texto, duración, esqueleto, motor, semilla y modelo, con «Enviar a Unreal» y «Copiar texto». Herramientas en `unrealTools.js` y en `--mcp`; en la 5.8.4 no se ofrece `unreal_generate_animation` | `libraryView.js`, `unrealTools.js`, `mcp_server.rs`, traducciones | Vitest: tarjeta, filtro y herramientas según el motor |
| S178 | REQ-137 | Guía para la IA en el prompt (textos en inglés y en tercera persona, una acción por tramo, la duración en los parámetros, «en la 5.8.4 se importa», revisar **grabando** la reproducción con `SceneCaptureToolset.RecordViewport` y no con capturas tras `set_current_time`). `docs/IA.md` / `IA.en.md` y README ES/EN con la guía de Kimodo. Eval `scripts/eval/animation-eval.mjs` con las tres métricas de seguridad de §8 | `src/ai/` (prompt), `docs/`, `README*.md`, `scripts/eval/` | Vitest del prompt; la propia eval, con el resultado en §8 |
| S179 | todas | Validación en vivo: generar desde la conversación en `PruebaUnreal59`, guardar en la biblioteca, importar en `DBVMCPFirst` y retargetear a MetaHuman. Borrar los restos `zz_` de P-38 y P-39 cuando el usuario lo diga | — | Matriz en `walkthrough.md` |

**Orden:**
1. **S166 → S170 → S171 → S172:** con esto el nivel 1 ya funciona de punta a punta.
2. **S173 → S174:** el nivel 2.
3. **S175 → S176:** importar y retargetear, que no dependen de la 5.9 y se pueden hacer en paralelo con el paso 2.
4. **S167, S168 y S169:** preparación, puerto y guía.
5. **S177 y S178**, y por último **S179**.

S171 va pronto porque comprueba en vivo la resolución (1), que es el punto más débil del diseño.

*Desviaciones en `/build` (2026-11-29):*
- **S173 lee el log por MCP (`ConsoleToolset.LogsToolset.GetLogEntries`), filtrando por marca de tiempo**, y no con `LogCursor` sobre el fichero: el fichero tarda en volcarse (lección 5 de S171). La evidencia 8 (`_2.log`) deja de importar.
- **S173 quita la ralentización en segundo plano** (`UnrealCanvas.ThrottleInBackground`) durante la generación. No estaba en el plan; sin ella, la generación automática tardaba de 55 a más de 160 s en arrancar.
- **S174 va dentro de S173:** `classify` y `redact` en `kimodo.rs`, con sus tests.
- **S177 mueve las herramientas a `unreal/animation_tools.rs`**, compartido por el `--mcp` y por el comando `animation_tool_run` de la ventana (como `recipes::run_tool`), en vez de duplicarlas en JS.
- **S176 no crea una entrada en la Biblioteca:** la animación retargeteada se queda en el proyecto, junto al original. Para guardarla en la Biblioteca se usa `unreal_export_animation`. `run_batch_retarget` no se usa: `duplicate_and_retarget` funciona en la 5.8.4 (P-39) y evita rellenar su struct desde Python.

### Rollback

Un commit por rebanada.
- `kimodo.rs` y `animation.py` son nuevos; revertirlos quita la función sin tocar lo demás.
- S167 añade plugins solo a proyectos 5.9 con el motor que los trae, y «Revertir» ya los quita.
- S168 es la única rebanada que cambia un comportamiento común (el puerto). Su test de no regresión garantiza que un proyecto ya preparado no cambia de puerto; si algo falla, revertir S168 devuelve el puerto fijo de la v0.7.0.

## 23. Plan v0.9.0 — UE 5.9 final, UEFN 44, Launcher nuevo y frameworks al día (`REQ-138..REQ-144`)

> **Modo:** Orquestador. Rust (`unreal/discovery.rs`, `unreal/uefn/`), JS (`src/theme/`, `src/ai/`, vista Proyecto, Ajustes), binarios del plugin C++, textos y documentación.
> **Aprobación:** aprobado por el usuario el 2026-12-13.
> **Origen:** petición del usuario del 2026-12-13 y diagnóstico de Rafael Rodríguez Camero.

### Evidencias (2026-12-13)

1. `uefn/discovery.rs:164` (`launcher_file`) y `discovery.rs:144` leen solo `LauncherInstalled.dat`, que ya no existe. `find_uefn` da `None`.
2. `uefn/discovery.rs:359`: `if install.is_some() { find_projects() } else { Vec::new() }`. Sin instalación no hay proyectos, aunque el `.ini` los localice.
3. `installations.jsonl` tiene 34 líneas para 17 instalaciones: estados sucesivos de la misma, tres borradas y una actualización de la 5.9 a medias con `complete: false`.
4. El log de UEFN 44.00 registra 144 toolsets. Faltan el de Verse, el de entidades, el de prefabs y el de dispositivos de la 43.10.
5. `uefn/server.rs:39`: `is_uefn` exige los dos nombres de la 43.10. `verse.rs` repite `VerseToolset.VerseToolset` en tres llamadas, y `uefn_recipes.json` y `uefn.js` citan los nombres antiguos.
6. `verse.rs`, `parse_build`: `value.as_array().unwrap_or_default()` da «0 errores» con un objeto. El binario de la 44.00 describe un `VerseBuildResult` con los diagnósticos dentro.
7. `unreal-plugin-bin/5.9`: `BuildId` 60351404; motor final, 61469031.
8. `engineVersion.js:16`: `PREVIEW_VERSIONS = ['5.9']`.
9. `sync-ai.mjs --check`: 4 ficheros de IA distintos, menú de temas sin adoptar y falta `pickPermissionMode`.

### Architect Review

```xml
<architect_review>
  <builder>Un lector común `unreal/launcher.rs` da `Installation { dir, namespace, item_id, artifact_id, version }` desde `installations.jsonl` y `LauncherInstalled.dat`, y lo usan los motores y UEFN (REQ-140). `uefn/toolsets.rs` resuelve función → toolset con la lista del editor (REQ-142). La elección a mano reutiliza el patrón de `engine_choice.rs` (REQ-141). Los temas entran con `sync-ai.mjs --apply` y un `themeConfig.js` propio (REQ-138). Las DLL de la 5.9 salen de `build-cpp-plugin.ps1` (REQ-143).</builder>
  <adversary>(1) `installations.jsonl` es un registro de cambios: leer la primera línea de UE_5.9 da la versión vieja, y exigir `complete: true` esconde el motor mientras se actualiza. (2) La carpeta contiene `auth\`. (3) Si `is_uefn` se relaja pero `parse_build` no cambia, la app diría «compila» de un Verse con errores: peor que hoy, que no conecta. (4) `BuildAll`, `WriteFile` y `Delete` podrían tener otros nombres o parámetros en `VerseSourceEditorSubsystem`. (5) Con proyectos visibles sin instalación, `newer_than_installed` y «Abrir UEFN» trabajan con datos vacíos. (6) `detect.rs` y `connectWizard.test.js` difieren del starter y alguna diferencia puede ser un arreglo nuestro. (7) Cambiar el modo de permisos puede dejar sin responder a un agente que no acepta `set_mode`.</adversary>
  <evidence>SPECIFICATIONS.md §3.28 (REQ-140 «la última línea de cada installationId es la que vale», REQ-142 «una respuesta que no se entiende es un error»), R-70 y R-72; `uefn/verse.rs` (`parse_build`, `write_via_mcp`, `delete_via_mcp`, `build_all`); `uefn/discovery.rs:341-363`; `connectWizard.test.js` con `timeout: 5000`, arreglo propio del CI de la v0.7.0.</evidence>
  <builder>Resolución: (1) se pliega por `installationId` con la última línea y basta con tener `version`. (2) Nombre de fichero fijo, sin listar la carpeta. (3) `parse_build` estricto va en la misma rebanada que `is_uefn`, nunca después. (4) La prueba en vivo P-40 (S184) va antes de escribir esa parte; hasta entonces no se supone ninguna firma. (5) Sin versión instalada no hay aviso de «más nuevo» y «Abrir UEFN» explica qué falta. (6) Se revisa cada diferencia; los 5 s de espera del test se llevan al starter con tu permiso. (7) Si el agente rechaza el cambio de modo, la conversación sigue y se avisa.</builder>
  <confidence_score edge_cases="medium" security="high" concurrency="high" />
</architect_review>
```

*Por qué `edge_cases` es `medium`:* solo hay un equipo con el Launcher nuevo y las firmas de UEFN 44 aún no se han visto en vivo. Rafael puede probar su instalación, que está fuera de la carpeta habitual.

### Rebanadas

| # | Req. | Qué | Test |
| --- | --- | --- | --- |
| S180 | — | `dbv-specs-ops` 3.3.1 (**hecho**) y `Deriva de` / `Última sincronización` en `project.config.md` | `pg-guide.py --validate`, `dbv-lint.py`, auditorías |
| S181 | REQ-138 | (**hecho**) `src/theme/` desde el starter, `themeConfig.js`, cabecera con tres botones y 🎨, tarjeta en Ajustes, 中文; fuera las paletas de `styles.css` y el código de temas de `main.js` | Canónicos del starter, claves antiguas, tokens y contraste en los 11 temas, e2e |
| S182 | REQ-139 | (**hecho**) Sincronizar la IA con el starter, revisando cada diferencia, y modo de permisos según la autonomía | Modos por nivel y agente; `sync-ai.mjs --check` |
| S183 | REQ-140 | (**hecho**; falta probar «Abrir UEFN» en vivo) `unreal/launcher.rs`, `find_uefn` con todas las fuentes, proyectos visibles sin instalación, `open_uri` | Fixture anonimizado y los cuatro casos de fuentes |
| S184 | P-40 | (**hecho**; falta «Abrir UEFN») Prueba en vivo con UEFN 44.00 y grabación de respuestas | `tests/fixtures/unreal-mcp/uefn-44.00/` |
| S185 | REQ-142 | (**hecho**, visto en vivo) `uefn/toolsets.rs`, `is_uefn` por `Valkyrie*`, `parse_build` estricto, escribir, borrar y compilar con el toolset resuelto, diagnóstico | Todo con 43.10 y 44.00; respuesta desconocida = error |
| S186 | REQ-142 | (**hecho**) Recetas y prompt de UEFN con los toolsets nuevos | Recetas sin nombres fijos; eval de Verse |
| S187 | REQ-141 | (**hecho**; falta probarlo en vivo) Elegir la carpeta de UEFN y el `.uefnproject` | Rust (validar, guardar, quitar) y Vitest |
| S188 | REQ-143 | (**hecho**; las DLL cargan en el editor) Quitar la marca de Preview, recompilar las DLL de la 5.9 y aviso si queda una Preview | `BuildId` igual al del motor; «Preparar» sin compilar |
| S189 | REQ-144, P-41 | (**hecho**; matriz en `walkthrough.md`) Revisión en vivo de la app en la 5.9 final, matriz y arreglos | Una rebanada por fallo, con su test |
| S190 | REQ-143 | (**hecho**; las notas de la versión, en `/ship`) Textos, ayuda, web, README, `docs/IA*` y fichas de la Store; agradecimiento a Rafael Rodríguez Camero en README ES/EN, web y notas | Vitest de textos; `doc-audit.py` |
| S191 | REQ-135, REQ-143 | (**hecho**) Animación sobre el esqueleto del actor, funciones obsoletas y «Arranque automático» | En vivo en la 5.9, con tests |
| S192 | REQ-145 | (**hecho**) Accesibilidad de la app y la web, y apartado en la web y el README | axe-core sin fallos; tests de contraste, foco y estructura |

**Orden:** S181 y S182 (frameworks) → S183 → S184 → S185 → S186 → S187 → S188 → S189 → S190. Si se quiere publicar antes un arreglo para los usuarios de UEFN, S183 a S187 no dependen de los temas.

**CI y distribución:** sin cambios (`release.yml` compila Windows, macOS y Linux). Las DLL del plugin se compilan en local, como hasta ahora.

### Rollback

Un commit por rebanada. S183 conserva la lectura del `.dat` antiguo. S185 mantiene los nombres de la 43.10. S188 cambia solo `unreal-plugin-bin/5.9`: revertirla devuelve las DLL de la Preview. S181 no borra ninguna clave de `localStorage`.

## 24. Plan v0.10.0 — Publicar una isla de UEFN y caja negra en UEFN (`REQ-152..REQ-158`)

```yaml
dependencies:
  - UEFN 44.00 MCP: ValkyrieEditor.ValkyrieProjectSize, ValkyrieFortniteToolset.MemoryCalculationToolset, SpatialProfilerToolset.ProfilerToolset, EditorToolset.AssetToolset, SceneCaptureToolset.SceneCaptureToolset  # nombres verificados en list_toolsets (fixture del 2026-12-13); firmas de los métodos «no verificadas» hasta S193
  - image 0.25 (png, jpeg), ya en Cargo.toml: recorte, redimensionado y composición sin dependencias nuevas
  - Creator Portal: medidas de las imágenes vistas por el usuario el 2026-12-15; 1920x1080, 1440x608 y 2048x1024 confirmadas en dev.epicgames.com (2026-12-17); 1440x1920 solo vista en el portal
risks:
  - R-74 dar por publicable una isla que no lo es
  - R-75 Epic cambia límites, menús o medidas
  - R-76 medir altera el Monitor Performance de la persona
  - R-77 imágenes rechazadas
  - S193 toca el proyecto importante del usuario (solo lecturas; muestrear el profiler, con permiso y en una isla de prueba)
rollback_strategy: un commit por rebanada; todo lo nuevo vive en módulos nuevos (`uefn/publish*.rs`, `src/unreal/publish*.js`) y solo se ve con un proyecto UEFN; revertir una rebanada no toca lo publicado en la 0.9.0. Las herramientas que escriben solo escriben en `dbv-unreal-ai/publish/`.
```

> **Modo:** Orquestador. Rust (`unreal/uefn/`, `mcp_server.rs`, `unreal/commands.rs`, `code_policy.rs`), JS (vista Proyecto, una vista de publicación nueva, `chatPanel.js`/`app.js`, prompt de UEFN), manual y ayuda.
> **Aprobación:** aprobado por el usuario el 2026-12-17.
> **Origen:** §3.30 (REQ-152..REQ-157, `/spec` del 2026-12-15 y del 2026-12-17) y §3.31 (REQ-158). La isla del usuario es la prueba de fuego.
> **Ya construido para la 0.10.0** (solo falta probarlo en la app): REQ-146..REQ-151, accesibilidad y arreglos de UEFN y Antigravity (ver `task.md`).

### Evidencias (2026-12-17)

1. `tests/fixtures/unreal-mcp/uefn-44.00/list_toolsets.response.json` publica los cinco toolsets de la tabla de §3.30, `SceneCaptureToolset` incluido. No hay `describe_toolsets` grabado de ninguno: los métodos de §3.30 se leyeron en vivo el 2026-12-15 pero sus firmas no están en fixtures.
2. `uefn/session.rs` marca el patrón: `tool_specs()` común a la conversación y al `--mcp`, `READ_ONLY` sin aprobación y `run()` despachado desde `mcp_server.rs:2086` y `commands.rs:599`. Las herramientas nuevas siguen ese patrón en `uefn/publish.rs` e `uefn/publish_images.rs`.
3. `capture.rs:67` (`shrink`) reduce siempre a 1568 px para los modelos con visión: para la ficha hace falta la captura a resolución completa, sin pasar por `shrink`.
4. `code_policy.rs:74` (`UEFN_ALLOWED`) no deja escribir en `dbv-unreal-ai/publish/`: la IA no podría guardar `ficha.md` ni `capturas.md`.
5. `versioning::status` (`versioning.rs:204`) ya da los cambios sin guardar de Lore o Git: la comprobación 7 de REQ-152 lo reutiliza.
6. `uefn_session_start` ya detecta entidades `zz_` (`session.rs`, `allow_test_entities`): la comprobación 6 reutiliza esa detección.
7. `chatPanel.js:144` esconde el botón solo si falta `onBlackbox`; `app.js:443` (`runBlackbox`) no distingue UEFN.
8. REJECTED-03: `prepare::revert` borra lo creado después de preparar, pero `dbv-unreal-ai/` es de la memoria del proyecto y «Revertir» no lo toca: `publish/` va dentro.

### Architect Review

```xml
<architect_review>
  <builder>Dos módulos Rust nuevos con el patrón de `session.rs`. `uefn/publish.rs`: revisión (REQ-152) como lista de `Check { id, status: Correcto|Aviso|Bloquea|SinComprobar, reason, fix }`, informe de memoria y del profiler (REQ-153) y guía guardada en `dbv-unreal-ai/publish/guia.json` (REQ-154). `uefn/publish_images.rs`: la tabla de medidas de REQ-157 en una constante, comprobar, recortar, redimensionar y componer con `image`, y capturar el viewport sin `shrink`. En JS, una vista de publicación que abre el botón de la vista Proyecto, con pasos, imágenes y recorte en un `<canvas>`. La ficha y la lista de tomas son Markdown que escribe la IA en `publish/` (se abre `code_policy`). En UEFN la caja negra manda un prompt propio (REQ-158).</builder>
  <adversary>(1) Con un diálogo modal abierto en UEFN todas las llamadas fallan: si cada comprobación lo trata como su propio error, la revisión sale llena de «Sin comprobar» sin decir la causa, o peor, un fallo de lectura de la memoria se toma como «no hay cálculo». (2) `FetchProjectSizeStats` tarda minutos y la sesión MCP es compartida: bloquearía las herramientas del agente durante la espera, y «dejar de esperar» no cancela nada en UEFN. (3) `uefn_publish_fit_image` recibe rutas de la IA: un `../` o una ruta absoluta escribiría fuera de `publish/imagenes/`; y si pasa de PNG a JPG por peso, quedaría un `horizontal.png` viejo junto al `horizontal.jpg` nuevo y la persona subiría el equivocado. (4) Antigravity genera imágenes con sus propias herramientas y puede guardarlas en cualquier sitio, o con 1024 px: la app diría «Falta» sin explicar por qué. (5) Con «Correcto» en todo, la persona lee «lista para publicar» aunque la app no vea *Cooked for Platforms* ni las funciones experimentales que no son de Verse. (6) Iniciar el muestreo del *Spatial Profiler* en la isla importante del usuario le cambia su *Monitor Performance* (R-76) y, si la app se cierra a mitad, nadie lo restaura. (7) La guía invalida los pasos 1 a 4 «si el proyecto cambia»: ¿cambia respecto a qué? Si se usa la fecha de los ficheros, cualquier guardado automático de UEFN los reinicia. (8) Las firmas de los métodos de memoria, tamaño, profiler y `ValidateAssets` no están grabadas: escribir el parser antes de verlas repetiría el «0 errores» de `parse_build` (v0.9.0, evidencia 6).</adversary>
  <evidence>SPECIFICATIONS.md §3.30: REQ-152 «Ventana abierta en UEFN… sin reintentos automáticos», «El tamaño del proyecto puede tardar minutos: se pide aparte… se puede dejar de esperar», «Lo que no se ha podido comprobar nunca sale como correcto», «nunca "Lista para publicar"»; REQ-153 «No alterar lo de la persona… Nunca se llama a `ClearSamples`»; REQ-154 «Si el proyecto cambia después, los pasos 1 a 4 se marcan para repetir»; REQ-157 «`uefn_publish_fit_image` solo escribe en `publish/imagenes/`». Fixture `list_toolsets` de la 44.00; `capture.rs:67`; `code_policy.rs:74`; `mcp_client.rs` (`DEFAULT_TIMEOUT`); `memory.md` v0.9.0 (`parse_build` daba «0 errores» con un objeto). Medidas: dev.epicgames.com, «thumbnail image policies» y «lobby background image guidelines» (2026-12-17).</evidence>
  <builder>Resolución: (1) un clasificador único de errores del MCP de UEFN (`classify`) que reconoce el rechazo por ventana modal; si sale, la revisión entera se para con «Cierra la ventana abierta en UEFN» y *Reintentar*, y nunca se interpreta como dato. (2) El tamaño va por un comando aparte con su propia conexión MCP y en un hilo; *Dejar de esperar* suelta el resultado y lo dice («UEFN puede seguir calculando»), y el agente no lo llama dentro de `uefn_publish_check` (allí sale el último valor conocido o *Sin comprobar*). (3) La herramienta no acepta rutas de destino: recibe el tipo (`horizontal`, `vertical`…) y el nombre de origen dentro de `publish/capturas/` o `publish/imagenes/`, canonizado y comprobado bajo `publish/`; al escribir un tipo borra las otras extensiones de ese mismo tipo, solo en `imagenes/`. (4) `uefn_publish_images` lista también los ficheros de `publish/` que no encajan con ningún tipo y dice por qué (medidas, nombre, carpeta); el prompt da la ruta y las medidas exactas antes de generar. (5) La frase final es la de la spec, y la revisión lista siempre lo que no puede ver (*Cooked for Platforms*, experimentales fuera de Verse) con el paso del *Publishing Report*. (6) S193 solo lee en el proyecto del usuario; el muestreo se prueba en `DBVUnrealAITest`, con permiso. El estado previo se guarda en `publish/profiler-previo.json` antes de empezar y la app lo restaura al abrir la vista si encuentra uno pendiente. (7) Cambia respecto a una huella: la revisión de Lore o el commit de Git (REQ-147) y la fecha del último `BuildAll` correcto, guardados al marcar el paso; sin control de versiones, la fecha de modificación más reciente de los `.verse` y los `.umap`, y se dice que es aproximado. (8) S193 graba las respuestas en vivo antes de escribir ningún parser, y una respuesta con forma desconocida es error, como en la v0.9.0.</builder>
  <confidence_score edge_cases="medium" security="high" concurrency="medium" />
</architect_review>
```

*Por qué `edge_cases` y `concurrency` son `medium`:* las firmas de cuatro toolsets están sin grabar (S193 lo resuelve antes de construir sobre ellas), y el tamaño del proyecto con una conexión aparte no se ha probado mientras un agente usa la otra. Ninguno está en `low`.

### Rebanadas

| # | Req. | Qué | Test |
| --- | --- | --- | --- |
| S193 | P-43, P-44 | (**hecho**, 2026-12-17) En vivo con UEFN 44: `describe_toolsets` y respuestas de memoria, tamaño, profiler (leer), `ValidateAssets` y `SceneCaptureToolset` (resolución). En el proyecto del usuario, solo lecturas; muestreo y captura de prueba en `DBVUnrealAITest`. Grabar fixtures anonimizados y anotar P-43/P-44 | Fixtures en `tests/fixtures/unreal-mcp/uefn-44.00/` |
| S194 | REQ-152 | `uefn/publish.rs`: `Check`, `classify` (ventana modal, toolset ausente, sesión en marcha), límites, memoria, `@experimental` (aviso 2304 de `BuildAll`), restos `zz_`/`ZZTEST`, control de versiones, `ValidateAssets`; `uefn_publish_check` en la conversación y el `--mcp` | Los 8 casos de la aceptación con fixtures |
| S195 | REQ-152 | Tamaño del proyecto con conexión aparte, en un hilo y con *Dejar de esperar*; último valor guardado en `publish/` | Rust: `bIsValid: false`, espera soltada, valor guardado |
| S196 | REQ-153 | Memoria: peores puntos, por tipo y por actor, `exclusiveBytes` como estimación, comparar los dos últimos, cómo lanzarlo si no hay | Fixtures: sin cálculo, uno, dos |
| S197 | REQ-153 | Profiler: leer muestreo terminado (fuente conectada con datos), peor valor, % fuera y zonas; guiado iniciar/parar con estado previo en disco y restauración, nunca `ClearSamples` | Métrica fuera, mediana bien con picos, varias fuentes, sin datos, sesión cerrada a mitad, restaurado tras fallo |
| S198 | REQ-154 | Guía: pasos, enlaces en `src/unreal/publishLinks.js`, `publish/guia.json` con huella, invalidación de 1 a 4, aviso de la ruta de Verse permanente; el código privado no se guarda ni se registra | Vitest de orden, estado y huella |
| S199 | REQ-152..154 | Vista de publicación: botón *Preparar publicación* en la vista Proyecto (solo UEFN), revisión, *Reintentar*, tamaño en marcha, memoria, profiler y guía | Vitest de la vista; axe en el e2e |
| S200 | REQ-155 | `code_policy`: `.md` en `dbv-unreal-ai/publish/`. Ficha: leer `publish/ficha.md` por campos, copiar por campo, hasta 4 etiquetas, aviso del género (30 días), atribuciones de la Biblioteca y Fab | Rust de la política; Vitest de los campos |
| S201 | REQ-157 | `uefn/publish_images.rs`: tabla de medidas, `uefn_publish_images` (estado, transparencia, ficheros que no encajan), `uefn_publish_fit_image` (recorte, Lanczos, nunca amplía, JPG por peso, logotipo siempre PNG, composición, rutas bajo `publish/`, borra la otra extensión) y captura del viewport a resolución completa en `publish/capturas/` | Rust: los casos de la aceptación y rutas con `..` o absolutas |
| S202 | REQ-157 | En la vista: lista de tomas de `publish/capturas.md` con casillas, tabla de imágenes, recorte con vista previa (arrastrar y flechas del teclado, proporción fija), vista a tamaño Discover (~320 px) y posición del logotipo | Vitest del recorte y de la lista; axe |
| S203 | REQ-156, REQ-157 | Prompt de UEFN: pasos, `uefn_publish_check` antes de opinar, imágenes (tomas con los criterios de miniatura, `publish/capturas/`, generar solo si puede y la persona acepta, si no un prompt); ayuda ES/EN; manual tema 11 al día con «Después de publicar» y la guía de Nikola Adamovic citada (también en la ayuda y la vista); eval `scripts/eval/publish-eval.mjs` | Vitest del prompt; eval; el manual compila |
| S204 | REQ-158 | Caja negra en UEFN: prompt propio con `uefn_verse_output`, `uefn_client_log` y el código, medido frente a calculado | Vitest: UEFN sin `session_*`; Unreal igual |
| S206 | REQ-159 | Apéndice técnico del manual (edición de producción): script que genera la lista de herramientas MCP desde `tool_specs`, arquitectura con esquema, dónde vive cada cosa y cómo probarla | Compila en las tres ediciones; test del número de herramientas |
| S205 | todos | En vivo con la isla del usuario: revisión, guía hasta la versión privada, imágenes aceptadas por el Creator Portal; y las pruebas pendientes de REQ-146..REQ-151 | `walkthrough.md` |

**Orden:** S193 primero (sin él no se escriben S194..S197). Después S194 → S195 → S196 → S197 → S198 → S199. S200..S202 (ficha e imágenes) no dependen de S193 salvo la resolución de captura, y pueden ir en paralelo si se quiere ir antes a por las imágenes de la isla. S203 y S204 al final; S205 cierra antes de `/test`.

**CI y distribución:** sin cambios.

### Rollback

Un commit por rebanada. Las herramientas nuevas solo aparecen con un proyecto UEFN conectado; quitar el botón de la vista Proyecto desactiva toda la vista. S200 solo amplía `code_policy` a `.md` de `dbv-unreal-ai/publish/`. S204 deja el comportamiento de Unreal intacto.
