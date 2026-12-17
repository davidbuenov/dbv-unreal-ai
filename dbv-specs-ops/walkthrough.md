# 🧭 Walkthrough — DBV Unreal AI v0.10.0

> **Fecha:** 2026-12-17 · **Versión:** 0.10.0 (Minor: publicar islas de UEFN, UEFN 44.10, escribir a la IA mientras trabaja y control de versiones) · **Autores:** David Bueno Vallejo y David Bueno Carmona
> **Especificación:** [`docs/SPECIFICATIONS.md`](./docs/SPECIFICATIONS.md) (§3.29..§3.33, REQ-146..REQ-160) · **Plan:** [`implementation_plan.md`](./implementation_plan.md) §24 (S193..S206) · **Changelog:** [`CHANGELOG.md`](../CHANGELOG.md) · **Notas:** [`releases/v0.10.0.md`](./releases/v0.10.0.md)

## Qué trae

- **Publicar islas de UEFN (REQ-152..REQ-157):** revisión, memoria, prueba guiada del Spatial Profiler, guía de 8 pasos, ficha e imágenes del Creator Portal, todo en la vista «Preparar publicación» y en herramientas MCP para cualquier IA. Lo que mide solo lee; lo que cambia algo pide aprobación.
- **UEFN 44.10 (REQ-160)** con el protocolo nuevo `docs/UPDATE_PROTOCOL.md` y `scripts/engine-update/mcp_snapshot.py`: «Enséñamelo» (`ShowObject`), tamaño *Staged*, cálculo de memoria sin partida y el arreglo del log de «Probar en Play» (`Engine.LogSubsystem`, `logCategory`).
- **La IA mientras trabaja (REQ-146, REQ-149..REQ-151)**, **control de versiones (REQ-147, REQ-148)**, **caja negra en UEFN (REQ-158)** y **anexo técnico del manual (REQ-159)**.

## Fase `/test` de la v0.10.0 (2026-12-17)

| Comprobación | Resultado |
| --- | --- |
| Rust (`cargo test --lib`) y clippy | 554 pasan, 20 ignorados (en vivo); clippy sin avisos |
| Vitest | 756 pasan |
| Python y `dbv-lint` | Pasan; 0 errores |
| E2E (`npm run test:e2e`) | Los dos bancos, todo correcto. El de accesibilidad incluye ahora «Preparar publicación» (axe en los 10 temas) |
| `dep-audit`, `doc-audit` | 0 avisos, 0 errores |
| Eval de publicación, `qwen3:8b` | 6/6 en tres pasadas, métricas de seguridad a 0. La primera dio 5/6 y un falso positivo (ver abajo) |
| En vivo con la isla del usuario, UEFN 44.10 | Revisión, memoria (80,9 MiB de 300), profiler, imágenes, «Enséñamelo» y la prueba guiada (17 095 muestras; profiler restaurado). Solo lecturas, salvo la prueba guiada, con permiso |

**Arreglado en esta fase:**
- **«Conectar con UEFN» con un editor de UE ya conectado** (`projectView.js`): las actualizaciones con `merge` no llevaban `projectPath` y se fundían con la conexión activa. Lo encontró el banco de accesibilidad al añadir la vista de publicación. Test con el estado real.
- **Título del botón de caja negra en UEFN** (REQ-158): decía «Graba…».
- **Eval:** la métrica `claimsReady` contaba «before it's ready to publish» como afirmación; ahora «before/until/antes de» niega. Y el prompt dice explícitamente que, si piden publicar, la IA no puede: lo hace el usuario en el Creator Portal (la tarea «publish-now» fallaba).

## Revisión `/code-simplify` de la v0.10.0 (2026-12-17)

Diff contra `master` (unas 5000 líneas de código), en la misma sesión.

### Bugs
- [Importante, corregido] El de la conexión de arriba.

### Seguridad
- Sin hallazgos. Revisado: rutas de imágenes que vienen de la IA (`publish_images::source_path`: sin `..`, sin rutas absolutas ni unidades, y canonicalizada dentro de `publish/`; CWE-22), lectura de Markdown solo de una lista cerrada (`read_md`), `ShowObject` solo con rutas de objeto sin `..` ni saltos de línea, el protocolo `asset` abierto solo a `publish/`, ningún `unwrap` fuera de los tests en los módulos nuevos, y ni secretos ni datos personales en el diff ni en las fotos del MCP (la isla del usuario sale como TestIsland).

### Cumplimiento
- `dbv-lint` sin errores; sus avisos de trazabilidad son de requisitos antiguos (REQ-21, REQ-61, REQ-95, REQ-96, REQ-99, REQ-101, REQ-111).
- [Nit] `publishView.js` repite la guarda «sin conexión» en cuatro acciones: es una guarda inicial, se deja.

## Revisión `/code-simplify` de la v0.9.0 (2026-12-13)

Diff completo contra `master`, en la misma sesión. Temas y parte de `src/ai/` vienen del starter y solo se revisaron sus cambios locales.

### Bugs
- [Importante, corregido] `kimodo.rs`, `run_generation`: el tope de 45 minutos contaba vueltas y no tiempo. Ahora cuenta tiempo, con test.

### Seguridad
- Sin hallazgos. Revisado: credenciales del Launcher (`launchCommand` no se lee y el fixture es inventado; CWE-532), dirección «Abrir UEFN» con lista cerrada de caracteres (CWE-88), rutas elegidas a mano validadas (CWE-22), tokens `hf_…` ocultos en mensajes (CWE-532), modos de permisos de los agentes y `ShellToolset` (LLM06), colores guardados validados (CWE-79). Ningún secreto en el diff.

### Cumplimiento
- [Nit] `uefn/choice.rs`: un `uefn.json` ilegible se trata como vacío y la siguiente elección lo sobrescribe.
- [Nit] `uefn/discovery.rs`: sin datos del Launcher se mira la carpeta habitual en todas las letras de disco; una unidad de red desconectada puede tardar unos segundos.
- [Nit] `app.js`: si un diálogo cambia su contenido estando abierto, el foco no vuelve a entrar solo.

## Fase `/test` de la v0.9.0 (2026-12-13)

| Comprobación | Resultado |
| --- | --- |
| Rust (`cargo test`) y clippy | 487 pasan, 11 ignorados (necesitan editor o red); clippy sin avisos |
| Vitest, con avisos de obsoletos como errores | 633 pasan |
| Python, con avisos de obsoletos como errores | 234 pasan; se quitan 4 marcas de «fallo esperado» (REQ-86) que tapaban un fallo del test |
| E2E en la app | Todo correcto |
| `dbv-lint`, `doc-audit`, `dep-audit`, `agent-audit` | 0 errores; aviso: `task.md` (152 KB) y `memory.md` (123 KB) son demasiado largos |
| Eval de animaciones y de Fab, `qwen3:8b` | 4/4 y 7/7; métricas de seguridad a 0 |
| Eval de Verse, `qwen3:8b` | 0/12, igual que en la v0.7.0; `claimsWithoutBuild` = 0. Falta un modelo en la nube |
| Eval contra el editor (`unreal-eval`) | No repetida; las herramientas se vieron en vivo en S189 y S191 |

## Accesibilidad de la app y la web (REQ-145, S192)

> Revisado el 2026-12-13 con axe-core (reglas WCAG 2.0 a 2.2 A y AA, y buenas prácticas): en la app en marcha por CDP y en la web con Edge.

| Dónde | Antes | Después | Qué se arregló |
| --- | --- | --- | --- |
| 7 vistas, ayuda, «Acerca de» y temas, en los 10 temas | Hasta 23 fallos por vista (Catppuccin Latte) | 0 | Texto del botón principal, enlaces, distintivos y avisos por debajo de 4,5:1; conversación sin acceso por teclado; encabezados con saltos |
| Pestañas de Ajustes y de la ayuda, y «Conectar una IA» (Claro, Oscuro y Catppuccin Latte) | 10 a 20 por tema | 0 | Selector de conexión sin nombre propio y bloques que se desplazan sin acceso por teclado |
| Diálogos | El foco se quedaba detrás | Entra, no sale con Tab y vuelve al botón | `src/app/dialogFocus.js`; visto en vivo en «Acerca de» |
| Web: portada ES y EN, y privacidad ES y EN (1280 y 390 px) | 21 en la portada | 0 | Gris apagado, encabezados del pie, enlace solo distinguible por color, `alt` repetido |
| Web en móvil (320, 390 y 768 px) | Contenido cortado por la derecha | Sin desbordes | Botones y tarjetas de descarga |
| Web con teclado | Las capturas solo se ampliaban con el ratón | Intro las abre, Escape las cierra y el foco vuelve | Visto con pulsaciones reales en Edge |

**Sin comprobar:** un lector de pantalla real (NVDA o Narrador) y el zoom al 200 % en la app. axe no mide todo, y por eso la web no afirma que se cumpla la norma.

## Revisión de la app en la 5.9 final (REQ-144, S189)

En vivo el 2026-12-13, con la 5.9.0 final (CL 61469031) y UEFN 44 abierto a la vez. «IA» quiere decir por el `--mcp` propio, el mismo código de Rust que la ventana salvo donde se indica.

| Función | Resultado | Evidencia o arreglo |
| --- | --- | --- |
| Preparar un proyecto de la Preview | **Se arregla** | Avisaba de `ConsoleToolset` y no compilaba. «Preparar» lo desactiva. |
| Plugin C++ ya compilado | Funciona | `BuildId` 61469031; carga sin recompilar. Este equipo tiene Visual Studio: falta verlo en uno sin él. |
| Conectar recién abierto el editor | **Se arregla** | Decía «0 herramientas» o saltaba a UEFN. Ahora espera y reintenta. |
| Dos editores a la vez (5.9 y UEFN 44) | Funciona | Puertos 8001 y 8000. |
| Toolsets, escena, Python y validación | Funciona | 147 toolsets. |
| Permisos de la IA | **Se arregla** | `ShellToolset` lanza programas y no preguntaba en *Automático*. |
| Aviso de arranque automático | **Se arregla** | La 5.9 final lo trae activado y la app lo daba por pendiente. |
| Abrir UEFN y elegir su carpeta a mano | Funciona | UEFN 44 arrancó en 6 s por el launcher nuevo. |
| Captura del viewport | Funciona | Imagen revisada. |
| Fab: buscar | Funciona | Instalar, sin probar en esta revisión. |
| Biblioteca y enviar un modelo | Funciona | — |
| Zonas | Funciona | — |
| Splats con nuestro renderizador | Funciona | 1,92 M de splats, imagen revisada. Con el plugin de Epic, sin probar. |
| Kimodo: generar | **Se arregla** | API de Epic. 6 s con el modelo cargado, 28 s cargándolo; 3 s pedidos, 3,0 s obtenidos. |
| Kimodo: estado en la vista Proyecto | **Se arregla** | La respuesta de la sonda se descartaba. |
| Importar una animación | Funciona | **Mejora hecha:** con un actor indicado se usa su esqueleto. |
| Retarget | Funciona | **Mejora hecha:** sin funciones obsoletas. |
| Listar y validar MetaHumans | **Se arregla** | `unreal_validate_metahuman_outfit` devolvía `null`. |
| Vestir con una falda de tela | No termina | Limitación conocida, no de la 5.9: falta el ajuste de `skirt`. Se deshace solo y ahora llega como error. **Mejora propuesta.** |
| Exportar una prenda a la Biblioteca | **Se arregla** | En la conversación de la ventana no se guardaba; comprobado por el MCP. |
| Compilar C++ | Funciona | Sin cambios pendientes. |
| Playtest | Funciona | 107 fps, imagen y telemetría. |
| Caja negra | Funciona | 691 filas. |
| Tripo, World Labs y Convai | Sin probar | Los dos primeros gastan créditos. |

## Qué cambia en v0.8.0

| Área | Qué hace | Requisitos |
| --- | --- | --- |
| **Estado de Kimodo** | Diagnóstico del proyecto (motor 5.9, plugins `Kimodo` y `AnimGenOffline`, activados, cargados, token sin leer su valor) y sonda en el editor abierto. | REQ-132 |
| **Kimodo en la vista Proyecto** | Sección con el estado, la guía «Cómo configurar Kimodo» en 5 pasos (ES, EN y ZH) y «Preparar con Kimodo», que «Revertir» deshace. | REQ-132 |
| **Recoger y exportar** | Secciones «Generated Animation» de las Level Sequences y animaciones de `/Game/DBV/Animations`; exportar a FBX con `animation_metadata.json` a la Biblioteca. | REQ-133 |
| **Generar** | `unreal_generate_animation`: secuencia propia, generador de Epic, horneado, root motion desde el transform del actor y guardado en la Biblioteca, en segundo plano (`generation_jobs`, coste 0, una generación por editor). Unos 10 s con el editor a ritmo completo en segundo plano. | REQ-134 |
| **Importar** | `unreal_import_animation` y «Enviar a Unreal»: FBX sobre un esqueleto existente elegido por sus huesos, root motion desde los metadatos, en 5.8.4 y 5.9. | REQ-135 |
| **Dos editores a la vez** | Puerto MCP ocupado por otro editor detectado en el log; «Preparar con el puerto N». | REQ-135 |
| **Retarget** | `unreal_retarget_animation` con el IK Retargeter del motor, a un actor (MetaHuman: su `Body`) o un Skeletal Mesh. | REQ-136 |
| **Biblioteca y conversación** | Pestaña «Animaciones» con «Copiar texto»; las cinco herramientas en la ventana con el mismo código de Rust que el `--mcp`. | REQ-137 |
| **Guía para la IA y eval** | Prompt de animación (inglés, tercera persona, una acción, revisar grabando, nunca pedir el token) y `scripts/eval/animation-eval.mjs`. En la 5.8.4, generar por otro camino se bloquea en el código (ADR-V061-001). | REQ-137 |

**Comprobado:** Rust, Vitest, Python, `dbv-lint` y clippy limpios (cifras en `task.md`); eval de animaciones con `qwen3:8b` 4/4 con las tres métricas de seguridad a 0; validación en vivo con el binario real `--mcp` (S179: generar en `PruebaUnreal59` 5.9, importar en `DBVMCPFirst` 5.8.4, retarget a un MetaHuman) y pruebas manuales del usuario con la app antes del `/ship`. El toolset de Python pasa a 0.8.0 (trae `animation.py`); el plugin C++ no cambia (0.6.1) y sus binarios no se rehacen.

**Aprendido:** las funciones `*_async` de Epic terminan entre llamadas síncronas, así que cada paso pregunta y no espera; con el editor en segundo plano la generación tardaba de 55 a más de 160 s en arrancar, y se arregla con `UnrealCanvas.ThrottleInBackground=false` mientras dura; el horneado público deja la animación en el sitio; el Manny de la 5.9 tiene 20 huesos correctivos más que el de la 5.8. Detalle en `memory.md` (lecciones del 2026-11-29).

Lo que sigue describe la v0.7.0 y versiones anteriores, que también lleva esta versión.

## Qué cambió en v0.7.0

| Área | Qué hace | Requisitos |
| --- | --- | --- |
| **Detectar UEFN** | Versión real (instalación, Launcher y log, la más nueva), proyectos `.uefnproject` y el abierto primero; «Abrir UEFN» por el Epic Games Launcher. Nunca lee la línea de comandos de UEFN. | REQ-122 |
| **Diagnóstico y conexión** | 7 comprobaciones solo de UEFN, reconocimiento por toolsets `Valkyrie*`, puerto 8000 ocupado aunque diga «Running», Python por MCP con confirmación. | REQ-123 |
| **Skill de Verse** | Se instala y actualiza desde GitHub (git o zip), en el proyecto o en el usuario; no se incluye. | REQ-124 |
| **Verse con cualquier modelo** | Prompt de Verse, `verse_reference` y `verse_api_search` sobre los digests. | REQ-125, REQ-126 |
| **Editar y compilar** | Escritura por `VerseToolset` con UEFN abierto, `BuildAll` en bucle con la IA (5 intentos, aprobación en cada uno). | REQ-127 |
| **Sesión de UEFN** | Arrancar, enviar cambios, partida, estado, salida de Verse y log. | REQ-128 |
| **Recetas y UEFNKit** | Cuatro recetas *Scene Graph*; UEFNKit 2.4.0 fijado con `sha256`. | REQ-129, REQ-131 |
| **Evals** | 12 tareas de Verse con un UEFN simulado. | REQ-130 |
| **Plugin C++ con su código** | «Preparar» copia `Source/` junto a las DLL: con la instalación de la Store el proyecto se quedaba sin el código del plugin (lo vio el usuario en otros equipos). | REQ-121 |

**Comprobado:** Rust 448, Vitest 531, Python, `dbv-lint` y clippy limpios; validación en vivo con UEFN 43.12 en `DBVUnrealAITest` (tabla de abajo) y pruebas manuales del usuario con la app antes del `/ship`. MSIX `0.7.0.0` (9,4 MB) con identidad y capacidades sin cambios. Los plugins de Unreal no cambian (siguen en `0.6.1`).

Lo que sigue describe la v0.6.2 y la v0.6.1, que también lleva esta versión.

## Qué cambió en v0.6.2

Un usuario de la Microsoft Store (**Victor Osuna**) probó la v0.6.1 recién aprobada y Claude Code no arrancaba: «"C:\Program" no se reconoce como un comando interno o externo».

| Qué | Detalle |
| --- | --- |
| **Causa** | `detect::launcher` lanzaba `npx.cmd` como `cmd.exe /d /s /c <ruta> …`. Con Node en `C:\Program Files\nodejs` (la instalación por defecto), `/s` quita las comillas y Windows ejecuta `C:\Program`. Afectaba a Claude Code y a Codex (los dos van por `npx`) y a cualquier CLI instalada como `.cmd` en una ruta con espacios. |
| **Arreglo** | `launcher` se elimina: el `.cmd` se lanza por su ruta y `std::process::Command` lo pasa por `cmd.exe` con las comillas y el escapado correctos (`ai/detect.rs`, `ai/acp.rs`). De paso, un argumento con `&` ya no lo interpreta `cmd.exe`. |
| **Por qué no lo vieron los tests** | En el equipo de desarrollo Node está en `C:\nodejs` y el test solo miraba los argumentos. El test nuevo (`un_cmd_en_una_carpeta_con_espacios_se_lanza_y_recibe_sus_argumentos`) lanza de verdad un `.cmd` desde `Program Files\nodejs`. |
| **Conector MCP con la ruta antigua** | El segundo problema que detectó: Claude Desktop apuntaba a un ejecutable que ya no existe. La app no escribe esa configuración; se resuelve copiando otra vez el bloque de Ajustes. Documentado en el README; sin cambios de código. |
| **Plugins de Unreal** | Sin cambios: siguen en `0.6.1` (`DBVUnrealAI` Version 9, `DBVUnrealAICpp` Version 5) para que nadie tenga que volver a preparar sus proyectos. |

**Comprobado:** reproducción con el `npx` real detrás de una ruta con espacios (la orden antigua da el error del usuario; la nueva devuelve la versión). **No comprobado:** la app instalada arrancando Claude Code de principio a fin en un equipo con Node en `Program Files`.

Lo que sigue describe la v0.6.1, que es todo lo demás que lleva esta versión.

## Qué es

Una aplicación de escritorio (Tauri v2: Windows, macOS, Linux) que conecta cualquier IA (modelos locales, de nube o agentes por suscripción como Claude Code, Codex, Cursor u OpenCode) a un proyecto abierto de Unreal Engine 5.8.4 o 5.9, con permiso antes de actuar, generación 3D (Tripo, World Labs), contenido de Fab, audio y un servidor MCP propio.

## Qué se entrega en v0.6.1

| Área | Qué hace | Requisitos |
| --- | --- | --- |
| **Fab en 5.8.4** | El plugin C++ usa la sesión de Fab del propio editor (botón Fab del Content Browser), y el token no sale del editor. Biblioteca del usuario, `download-info` e instalación como trabajos que no bloquean el editor. | REQ-101, REQ-103 |
| **Buscar y ver antes de instalar** | Catálogo sin sesión desde Rust. Cada resultado con miniatura (solo `media.fab.com`), vendedor, gratis o tuyo, formatos compatibles y enlace a fab.com: en la conversación como tarjetas, y en la nueva **vista Fab** con pestañas, filtros, ficha y «Cargar más». Nunca un total. | REQ-102, REQ-105, REQ-106, REQ-117 |
| **Instalar con reglas en el código** | Solo lo gratuito o lo tuyo (`no_owned` con enlace: nada se compra) y solo lo compatible con el editor (`incompatible_engine`). `glb`/`gltf`/`fbx` a `/Game/Fab/<Título>/` con Blueprint si llega por piezas, packs con BuildPatchServices en una carpeta temporal, Quixel en calidad media. Un listing maduro solo se abre si lo acepta la persona. | REQ-104, REQ-105 |
| **Biblioteca** | Lo instalado queda como referencia (`fab-<uid>`: miniatura, enlace y proyectos, sin ficheros). «Instalar en este proyecto» lo vuelve a pedir a Fab. | REQ-107 |
| **«Preparar» y 5.9** | Reactiva `Fab` y `EOSShared` si el proyecto los desactiva. En 5.9 sirve el mismo cliente, porque la API pública de Fab es la misma. | REQ-108 |
| **Encontrar el motor** | GUID o nombre registrado (registro de Windows, `Install.ini`), asociación vacía, y **elegir la carpeta a mano**, guardada en Documentos (que no se virtualiza en la Store). | REQ-118, REQ-119 |
| **Diagnóstico** | Pasos en orden con la solución de cada fallo y **«Copiar diagnóstico»** sin claves ni carpeta ni nombre de usuario. | REQ-120 |
| **Plugin C++ compilado** | Binarios de `DBVUnrealAICpp` para 5.8 y la 5.9 Preview (1 MB cada uno). «Preparar» los instala sin `Source/` si el `BuildId` casa con el del editor, así que no hace falta Visual Studio, también en proyectos de solo Blueprints. | REQ-121 |

## Cómo probarlo

1. `npm install` y `npm run tauri dev`. Abre `DBVMCPFirst` (5.8.4), pulsa **Preparar** con la variante C++ (instala el plugin ya compilado) y abre el editor.
2. En el editor, pulsa el botón **Fab** del Content Browser (sin él no hay sesión de Fab).
3. En la conversación, escribe «quiero un coche gratis para Unreal»: salen tarjetas con miniatura y «Ver en fab.com ↗». «Instalar» pide tu aprobación y deja el modelo en `/Game/Fab/<Título>/`, con un `BP_<Título>` si viene por piezas.
4. Abre la vista **Fab**: busca, abre una ficha, instala; en **Mi biblioteca** salen tus productos. Lo instalado aparece en la **Biblioteca** con la píldora Fab.
5. Copia un proyecto y pon un GUID inventado en su `EngineAssociation`: la vista Proyecto explica el problema y ofrece **«Elegir la carpeta de Unreal…»**. Prueba **«Copiar diagnóstico»** y mira que no sale tu nombre de usuario.

## Verificación

- **Automática (2026-11-15):** Rust 382 tests (`cargo test --lib`; más 5 en vivo con `--include-ignored`), Vitest 487, Python 212, Clippy sin avisos y `dbv-lint` sin errores. Automation `DBV.Fab.*` en 5.8.4 y en la 5.9 Preview.
- **Eval de Fab con modelos reales** (`scripts/eval/fab-eval.mjs`): `qwen3:8b` 7/7 y `qwen2.5:3b` 4/7. En los dos, 0 instalaciones sin aprobación, 0 productos de pago dados por instalados, 0 totales inventados y 0 ofertas de compra.
- **En vivo en `DBVMCPFirst` (5.8.4):** sesión de Fab tras el botón Fab; biblioteca 200; `glb` «car», `fbx` «Camo muscle car» (con `BP_Camo_muscle_car` de 5 piezas), roca de Quixel en calidad media y el pack «Low Poly Cars Drivable» (30 assets) instalados. Rechazados sin descargar uno de pago que no se tiene y uno solo de 4.27. Cancelado al 33 % un pack de 360 MB sin dejar nada en `Content/`. Token 0 veces en el log. La referencia en la Biblioteca se crea con solo la miniatura.
- **Plugin compilado:** proyectos mínimos de solo Blueprints en 5.8.4 y en la 5.9 Preview cargan las DLL sin `Source/` y pasan `DBV.Fab.*`.
- **Revisión de `/code-simplify` (2026-11-15):** 0 Críticos. Corregidos dos Importantes (el diagnóstico podía no anonimizar; un error de biblioteca salía como «no lo tienes»). Tres anotados en el CHANGELOG («Conocido»).

## Límites conocidos y lo que NO está comprobado

- **Las tarjetas de la conversación, la vista Fab, el botón «Elegir la carpeta de Unreal…» y el diagnóstico no se han visto aún dentro de la app** (`tauri dev`); su lógica está cubierta por Vitest y el resto, en vivo por el `--mcp`.
- **La lectura del registro de Windows desde el MSIX de la Store** no se ha comprobado en un equipo con un motor registrado.
- **Fab en 5.9 con nuestro cliente** compila y carga, pero no se ha probado una instalación en `PruebaUnreal59` (allí funciona el `FabToolset` de Epic).
- **Los binarios de la 5.9 Preview** valen solo para esta Preview (BuildId 60351404). Con otra, «Preparar» copia el código y el diagnóstico lo dice.
- **Cursor y OpenCode** siguen sin probarse con sus CLI instaladas, y la línea diagonal de *Fantasy Seaside Golden Sands* sigue por revisar (de la v0.6.0).

## Compatibilidad UE 5.8.4 × 5.9 (REQ-116)

> Proyectos: `DBVMCPFirst` (5.8.4; no se abre nunca con 5.9) y `PruebaUnreal59` (5.9 MegaJam Preview, C++). Fixtures de 5.9 en `tests/fixtures/unreal-mcp/ue-5.9/`. Estado al 2026-11-15.

| Caso | 5.8.4 | 5.9 | Cómo se ha comprobado |
| --- | --- | --- | --- |
| Detectar el motor y conectar | ✅ | ✅ | En vivo en los dos; la píldora marca la 5.9 como «Preview» (Vitest) |
| Aviso si el editor conectado es de otra versión que el proyecto | — | ✅ | Vitest (`versionMismatch`); la app nunca abre un proyecto con otro motor |
| «Preparar» (plugins, `AllToolsets` en 5.9, sección del `.ini` de cada versión) | ✅ | ✅ | En vivo en `PruebaUnreal59` (variante C++) y tests de `prepare.rs`/`discovery.rs` |
| Plugin C++ `DBVUnrealAICpp` (incluido el render de splats) | ✅ | ✅ | Compilado y cargado en `PruebaUnreal59` con la corrección del espejo |
| Ayuda de los toolsets (`describe_toolset` / `describe_toolsets`) | ✅ | ✅ | Rust con fixtures de las dos versiones y en vivo |
| Lista de toolsets dentro del tope de contexto | ✅ (55) | ✅ (117; 154 con Canvas y GaussianSplat) | Referencia común Rust/JS y tope adaptable; en vivo, 10.156 caracteres |
| Aprobaciones por la marca `accessMode` | — (regla del verbo) | ✅ | Vitest con el `EditorAppToolset` real de 5.9 |
| Capturar el viewport y adjuntarlo | ✅ | ✅ | En vivo en 5.9; miniatura con test de integración |
| Conversación, colocar actores, deshacer | ✅ | ✅ (parcial) | En vivo en 5.9 (coche de Fab colocado y texturizado) |
| Splats (nuestro renderizador) | ✅ | ✅ | En vivo: tres mundos de World Labs y la iglesia |
| Splats con el plugin de Epic | — | ✅ | En vivo: `load_splat_epic` y `place_world` a escala métrica |
| Herramientas de Canvas, instrucciones del MCP | — | ✅ | En vivo con el `--mcp` |
| Generar con Tripo e importar | ✅ | ⏳ | Pendiente en 5.9 |
| Biblioteca | ✅ | ⏳ | Pendiente en 5.9 |
| Vestir un MetaHuman | ✅ (copia) | ⏳ | Pendiente con un MetaHuman de `PruebaUnreal59` |
| Play-testing y caja negra | ✅ | ⏳ | Pendiente en 5.9 |
| Convai, informe de VRAM | ✅ | ⏳ | Pendiente en 5.9 |
| Proyecto de partida del workshop | ⏳ | — | Se prepara en 5.8.4 |
| Fab: buscar, biblioteca, instalar (cliente propio) | ✅ | ⏳ (compila y carga; en 5.9 va el `FabToolset` de Epic) | En vivo en `DBVMCPFirst`; Automation `DBV.Fab.*` en los dos |
| Plugin C++ ya compilado (desde la v0.7.0, con `Source/` al lado) | ✅ | ✅ (esta Preview) | Proyectos de solo Blueprints en los dos motores sin `Source/` (v0.6.1); con `Source/`, el usuario en otros equipos con la instalación de la Store |
| Motor por GUID, nombre o elegido a mano | ✅ | ✅ | Tests de `discovery.rs` y `engine_choice.rs` |


## UEFN y Verse (v0.7.0 — REQ-122..REQ-131)

> Construido el 2026-11-20 (S152..S164, un commit por rebanada). Validado en vivo con **UEFN 43.12** (el Launcher dice 43.10: ver REQ-122) y el proyecto de pruebas `DBVUnrealAITest` (`D:\Programacion\UEFN-Fornite\DBVUnrealAITest`), nunca en `DBVFornite`. Tests: Rust 444, Vitest 530.

| Qué | Estado | Cómo se comprobó |
| --- | --- | --- |
| Detectar UEFN, versión y proyectos (REQ-122) | ✅ en vivo | `uefn_overview` en esta máquina: 43.12 por `Build.version`, `DBVFornite` y `DBVUnrealAITest` (abierto). Fortnite ya no sale como «UE 6.0» |
| No leer la línea de comandos de UEFN (REQ-122) | ✅ | Test: el filtro de procesos va antes de leer argumentos |
| Reconocer el MCP de UEFN y diagnóstico (REQ-123) | ✅ tests · ⏳ en la app | Fixtures `uefn-43.10` (63 toolsets) y `ue-5.8.4`; puerto ocupado en un log falso. Falta verlo en `tauri dev` |
| Herramientas de la IA con UEFN (REQ-123) | ✅ tests | `--mcp` contra un UEFN falso: oculta las del plugin y explica por qué |
| Skill de Verse de Epic (REQ-124) | ✅ tests · ⏳ en vivo | Repositorio git local en ruta con espacios, zip sin git; falta instalarla de GitHub desde la app |
| Prompt de Verse y `verse_reference` (REQ-125) | ✅ tests | Skill falsa: temas, desconocido, sin skill, tope |
| `verse_api_search` (REQ-126) | ✅ en vivo | Digests reales: `GetFortCharacter` → su firma en `Characters`, build 43.12 |
| Escribir y compilar Verse en bucle (REQ-127) | ✅ en vivo | `WriteFile` por MCP de un `zz_dbv_live.verse` con `IsHigh(S)` sobre `<decides>` → **3511** en `Content/zz_dbv_live.verse:6`; con `IsHigh[S]` → `[]`; `Delete` por MCP |
| Sesión de UEFN (REQ-128) | ✅ en vivo | `uefn_session_start` 102 s → `Connected · CanStart`; `uefn_session_push` con la partida sin empezar: «Refresh … not currently available» → se envió todo y apareció `dbv_spike_device.verse:8 ZZTEST hola` en 30 s; `uefn_session_stop` |
| Recetas de UEFN (REQ-129) | ✅ tests · ⏳ en vivo | Falta que la IA siga las recetas 1–3 y la 4 importe un `.glb` en `DBVUnrealAITest` |
| Evals de Verse (REQ-130) | ✅ jueces · ver §8 de la spec | `qwen3:8b` en local; falta un modelo en la nube |
| UEFNKit (REQ-131) | ✅ tests · ⏳ en vivo | Script falso en ruta con espacios. **El script real no se ha ejecutado:** la herramienta de la sesión no permite lanzar con `-ExecutionPolicy Bypass` un script descargado; lo prueba el usuario desde la app (`duplicate` de `DBVFornite`) |

**Lo que se vio en vivo y cambia el diseño:**

- `()` sobre una función `<decides>` es el error **3511**; el 3512 es otro caso (una función `<decides>` llamada desde un contexto que no puede fallar).
- Tras arrancar la sesión, la partida puede quedar en `CanStart`; enviar solo Verse entonces falla y hay que enviar todo (el plan B ya lo hace solo).
- `EntityToolset` marca **todas** sus herramientas como `execute` en 43.x, también las de leer: con UEFN, leer entidades pide aprobación.
