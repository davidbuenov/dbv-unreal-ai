// Estudio: animación de esqueletos por texto en Unreal Engine 5.8 para dbv-unreal-ai
// Compilar con: typst compile estudio-animacion-esqueletos.typ

#set document(
  title: "Animación de esqueletos por texto en Unreal Engine 5.8",
  author: "David Bueno Vallejo",
)
#set page(paper: "a4", margin: (x: 2.2cm, y: 2.4cm), numbering: "1", number-align: center)
#set text(lang: "es", size: 10.5pt)
#set par(justify: true, leading: 0.62em)
#set heading(numbering: "1.1")
#show heading.where(level: 1): set text(size: 15pt, fill: rgb("#1f3a5f"))
#show heading.where(level: 2): set text(size: 12pt, fill: rgb("#1f3a5f"))
#show heading: set block(above: 1.4em, below: 0.8em)
#show link: set text(fill: rgb("#1a5fb4"))
#show table: set text(size: 9pt)
#show raw.where(block: true): it => block(fill: luma(245), inset: 8pt, radius: 3pt, width: 100%, it)

#let nota(body) = block(
  fill: rgb("#eef4fb"), stroke: (left: 2pt + rgb("#1f3a5f")),
  inset: 9pt, width: 100%, radius: 2pt, body,
)
#let aviso(body) = block(
  fill: rgb("#fdf3e7"), stroke: (left: 2pt + rgb("#c77700")),
  inset: 9pt, width: 100%, radius: 2pt, body,
)
#let tabla(cols, ..celdas) = table(
  columns: cols, inset: 6pt, stroke: 0.5pt + luma(180),
  fill: (x, y) => if y == 0 { rgb("#e3ebf5") } else { none },
  ..celdas,
)
#let caja(t, c: rgb("#e3ebf5")) = box(
  fill: c, stroke: 0.6pt + luma(120), inset: 7pt, radius: 3pt, width: 100%,
  align(center, text(size: 9pt, t)),
)

#align(center)[
  #text(size: 20pt, weight: "bold", fill: rgb("#1f3a5f"))[Animación de esqueletos por texto en Unreal Engine 5.8]
  #v(0.3em)
  #text(size: 13pt)[Estudio de alternativas y arquitectura propuesta para dbv-unreal-ai]
  #v(0.6em)
  #text(size: 10pt)[David Bueno Vallejo · Investigación a fecha de 28 de noviembre de 2026]
]

#v(1em)

#outline(title: "Contenido", depth: 2)

#pagebreak()

= Resumen ejecutivo

*Objetivo.* Dotar a dbv-unreal-ai de una capacidad propia de texto a animación para personajes humanoides en Unreal Engine 5.8, equivalente a la que ofrece RIGIPO, pero integrada en la plataforma, sin depender de un plugin cerrado y con control de agente por MCP.

*Recomendación.*

+ Construir un *motor de movimiento agnóstico del proveedor* dentro de la aplicación (Tauri/Rust), con un *servicio Python independiente* (`dbv-motion-service`, con el mismo patrón que `dbv-audio-service`) que ejecuta el modelo y un toolset Python en Unreal que importa, retargetea y valida. El servicio puede estar en el PC o en el Mac mini.
+ Usar como *proveedor local por defecto NVIDIA Kimodo* (modelos SOMA-RP v1.1). Es la base de la mayoría de los plugins comparables de Fab que he encontrado, cubre texto y restricciones espaciales (trayectorias, waypoints, keyframes de cuerpo completo, extremos) y su código es Apache-2.0.
+ Añadir proveedores en la nube opcionales (SayMotion, Meshy, Hunyuan Motion alojado) detrás de la confirmación de coste que ya usas (`confirm_cost`), para equipos sin GPU NVIDIA o sin VRAM suficiente.
+ Dejar *ARDY* (tiempo real, NVIDIA) como línea de investigación para generar durante la partida, algo que RIGIPO declara no hacer.
+ Descartar *HY-Motion* como base: su licencia comunitaria excluye, según se cita en el repositorio, la Unión Europea, el Reino Unido y Corea del Sur.

*Diferenciador frente a un plugin.* Un plugin genera un clip y se acaba ahí. En dbv-unreal-ai la IA conectada puede generar varias muestras, importarlas, capturar el viewport, medir deslizamiento de pies y reintentar. Esa vuelta de verificación, junto con la biblioteca de clips y el multi-proveedor, es lo que justifica construirlo en lugar de comprarlo.

#aviso[
  *Condiciones antes de comprometerse.* (1) Leer el texto completo de la NVIDIA Open Model License aplicada a los pesos de Kimodo: la página del repositorio no detalla qué permite en uso comercial. (2) Kimodo necesita unos 17 GB de VRAM en GPU, o menos de 3 GB con el codificador de texto en CPU. (3) NVIDIA no documenta soporte para macOS, pero existen forks comunitarios para Apple Silicon (MPS y MLX) en estado beta; ver la sección de despliegue. Ver también riesgos y preguntas abiertas.
]

= Punto de partida

== dbv-unreal-ai hoy

Según el README del repositorio (versión 0.5.0 del 10 de noviembre de 2026), dbv-unreal-ai es una aplicación de escritorio para Windows, macOS y Linux que conecta una IA a Unreal Engine 5.8. Los datos relevantes para este estudio son:

- *Arquitectura.* Interfaz en HTML, CSS y JavaScript sin bundler; backend en Rust con Tauri v2; cliente MCP HTTP hacia `127.0.0.1:8000/mcp`, con varias instancias en puertos contiguos; y un servidor MCP propio por stdio (`dbv-unreal-ai --mcp`).
- *Toolset en Unreal.* Un plugin de solo contenido en Python, sin compilar, que activa `ModelContextProtocol`, `ToolsetRegistry`, `PythonScriptPlugin` y otros. Además, un módulo C++ opcional (`DBVUnrealAICpp`).
- *Herramientas.* Más de 280 herramientas del editor, entre ellas `unreal_capture_viewport` y `unreal_playtest`; 18 operaciones de Tripo (incluidas `rig_model` y `animate_model`); biblioteca local con «Enviar a Unreal» y `generation_jobs`.
- *Costes y seguridad.* Las operaciones que cuestan créditos exigen `confirm_cost: true`; las claves se guardan en el almacén de credenciales del sistema; las modificaciones del proyecto requieren aprobación.
- *Método.* Se construye con dbv-specs-ops; las especificaciones están en `dbv-specs-ops/docs/SPECIFICATIONS.md`.

Implicaciones de diseño:

- El puerto 8000 es el del MCP de Unreal 5.8, así que el sidecar de animación debe elegir un puerto libre por sí mismo.
- Ya existen la biblioteca y los trabajos de generación; el motor de movimiento debe reutilizarlos, no duplicarlos.
- Como el toolset de Unreal es Python sin compilar, la importación y el retarget deben poder hacerse sin C++.
- La aplicación es multiplataforma, pero los modelos de movimiento actuales son sobre todo CUDA. Hace falta una capa de proveedores para no atar la aplicación a una sola GPU.
- `animate_model` de Tripo aplica animaciones predefinidas a un modelo con rig. No genera movimiento a partir de texto libre, así que no resuelve este problema, aunque sirve para criaturas no humanoides.

== Qué hace RIGIPO (referencia funcional)

Datos de la ficha de Fab y del manual (Animation Handbook):

- Genera una Animation Sequence para el esqueleto seleccionado a partir de una frase. Usa un motor local con modelo grande sobre CUDA; la primera generación tarda varios minutos y las siguientes son rápidas.
- Controles: waypoints en el suelo, posado de huesos, poses fijadas a un waypoint, imagen a pose, animaciones propias insertadas en un waypoint, bucle, en el sitio y root motion.
- Humanoides: probado con Manny, UE4 Mannequin, MetaHuman y Mixamo. Un personaje a la vez, solo cuerpo.
- No genera cara, combate, ropa, pelo ni física, y no genera durante la partida.
- UE 5.6 a 5.8, Windows 10 u 11, GPU NVIDIA, unos 15 GB en disco.
- Desde el 26 de octubre de 2026 expone un control por MCP para asistentes como Claude Code.
- *El modelo interno no se declara en ninguna de las tres fuentes consultadas.*

Lecciones operativas que conviene copiar: motor como proceso aparte con puerto libre automático; apagado por inactividad (20 minutos en RIGIPO); modo de memoria baja; aviso de primera carga lenta; y registro en un archivo de log accesible.

= Anatomía del problema

Un sistema de texto a animación de esqueleto se compone de cinco etapas. Cada alternativa del estudio resuelve algunas y deja otras al integrador.

#tabla((0.9fr, 2.2fr, 2.6fr),
  [*Etapa*], [*Qué hace*], [*Dónde se decide*],
  [1. Texto], [Interpretar la frase (idioma, duración, estilo).], [Codificador de texto del modelo. Varios modelos esperan inglés. La IA conectada a la aplicación puede traducir y reescribir el prompt.],
  [2. Generación], [Producir movimiento sobre un esqueleto canónico.], [Modelo de movimiento (Kimodo, ARDY, HY-Motion, servicios).],
  [3. Control], [Trayectoria, poses, extremos, secuencia de acciones.], [Restricciones del modelo; interfaz de la aplicación.],
  [4. Retarget], [Pasar del esqueleto canónico al del personaje.], [IK Rig y IK Retargeter de Unreal, o el servicio.],
  [5. Integración], [Crear la Animation Sequence, validarla y catalogarla.], [Toolset Python en Unreal, biblioteca de la aplicación.],
)

El esqueleto canónico es la decisión que más condiciona el resto. Kimodo trabaja sobre SOMA; exporta 77 articulaciones aunque el modelo opera internamente con 30. Si todos los proveedores se normalizan a una representación común, el retarget a Unreal se hace una sola vez por personaje.

= Alternativas

== Modelos abiertos que se ejecutan en local

#tabla((1fr, 1.5fr, 1.7fr, 1.4fr, 1.6fr),
  [*Modelo*], [*Licencia*], [*Esqueleto y control*], [*Hardware*], [*Lectura*],
  [*Kimodo* (NVIDIA)], [Código Apache-2.0. Pesos con NVIDIA Open Model License; la variante SMPL-X usa una licencia de I+D.], [SOMA (77 articulaciones exportadas), G1 y SMPL-X. Texto más keyframes de cuerpo completo, extremos, trayectorias y waypoints 2D. Salidas NPZ y BVH (SOMA).], [Unos 17 GB de VRAM; menos de 3 GB con el codificador en CPU. Probado en RTX 3090, RTX 4090 y A100. Desarrollado en Linux; Windows con Docker. En Apple Silicon existen forks comunitarios (MPS y MLX), en beta.], [Candidato principal. Es la base de la mayoría de plugins de Fab.],
  [*ARDY* (NVIDIA)], [NVIDIA Open Model Agreement; la ficha dice apto para uso comercial y no comercial.], [Esqueleto «core» de 27 articulaciones a 20 fps y horizonte de 40 frames. Texto en streaming y restricciones de largo alcance.], [Linux; en la ficha de la variante G1, arquitecturas Ampere, Hopper y Blackwell. La instalación compila una extensión C++.], [Tiempo real (latencia media de 33 ms según el artículo). Interesante para una fase posterior.],
  [*HY-Motion 1.0* (Tencent)], [Licencia comunitaria de Tencent. Un issue del repositorio cita que excluye la UE, el Reino Unido y Corea del Sur.], [Modelos de 1.0B y 0.46B (Lite). No documenta restricciones ni keyframes. Prompts en inglés y de menos de 60 palabras.], [Mínimo de 24 a 26 GB de VRAM. La página declara compatibilidad con macOS, sin verificar.], [Descartado como base por la licencia en la UE. Útil solo como referencia.],
  [*MoMask, MDM, MotionGPT, T2M-GPT*], [Académicos; cada uno con su licencia.], [Habituales sobre HumanML3D (esqueleto SMPL reducido). Control espacial limitado.], [GPU modesta en general.], [Referencia de investigación. En un estudio independiente MoMask y Kimodo quedan empatados en métricas semánticas, con reservas del propio estudio.],
  [*MotionBricks* (NVIDIA)], [No verificada.], [Control por primitivas, 350.000 clips de entrenamiento, latencia de 2 ms según sus autores.], [Se ejecuta por ONNX en Unreal (NNE).], [Los únicos pesos públicos hoy son de un robot G1, según un plugin de Fab. No sirve aún para personajes humanos.],
)

== Servicios en la nube

#tabla((1fr, 1.8fr, 1.6fr, 1.8fr),
  [*Servicio*], [*Qué ofrece*], [*Salida*], [*Límites y coste*],
  [*SayMotion* (DeepMotion)], [Texto a animación 3D de cuerpo completo, con API REST.], [FBX, GLB, BVH y MP4.], [Planes de pago desde 9 USD al mes (facturación anual) y plan gratuito. La API tiene sus propias condiciones.],
  [*Meshy* Text to Motion], [Genera un clip de movimiento y lo aplica con la API de animación.], [GLB y FBX; opciones de fps.], [Solo rigs biped y solo rigs creados con el rigging de Meshy. Requiere plan de pago y créditos. Conserva los clips tres días.],
  [*Hunyuan Motion* en fal.ai], [Versión alojada de HY-Motion (1B y 0.46B).], [FBX o JSON.], [Unos 0,06 USD por generación en la variante rápida. La licencia de Tencent sigue aplicando; consultarlo antes de usarlo.],
  [*Tripo* animación], [Animaciones predefinidas sobre un modelo con rig (entre 90 y 100 presets; también criaturas).], [GLB y FBX.], [No es texto libre. Ya está integrado en dbv-unreal-ai.],
)

Los servicios ahorran GPU y resuelven el caso de un Mac, pero cada uno ata el flujo a un tercero, cobra por uso y, en el caso de Meshy, exige que el rig sea suyo. Encajan como proveedores opcionales, no como base.

== Plugins comerciales de Fab

#tabla((1.3fr, 1.2fr, 3fr),
  [*Plugin*], [*Ejecución*], [*Notas*],
  [RIGIPO], [Local, NVIDIA], [Modelo no declarado. UE 5.6 a 5.8. Control por MCP desde octubre de 2026.],
  [MotionSmith Pro V2], [Local], [Kimodo mediante un runtime propio; Meta Llama 3 8B Instruct se descarga aparte. UE 5.8. Retarget a Mixamo, Character Creator y UEFN Mannequin.],
  [MIA MotionForge], [Local], [Kimodo. UE 5.8, Windows. Crea el IK Rig, exporta root motion, en el sitio o tal cual, y tiene una pestaña opcional de MotionBricks.],
  [Altercode Text To Anim], [Local, RTX 20 o superior], [Kimodo. El modelo corre en un proceso aparte para que un error de GPU no cierre el editor.],
  [Animotive Kimodo], [Nube o autoalojado], [Restricciones por keyframes de cuerpo completo, raíz, manos y pies.],
  [MotionLLM Assistant], [Nube], [Integrado en Sequencer; exige conectar una cuenta.],
  [Embodied Space Studio], [Local con Docker], [Kimodo; línea de tiempo y exportación a Animation Sequence.],
)

Lectura: la mayoría de los plugins que he encontrado coinciden en Kimodo como modelo, en un proceso separado del editor como patrón de ejecución y en el IK Retargeter de Unreal como vía de retarget. Eso reduce el riesgo técnico de seguir el mismo camino y deja claro que el valor no está en el modelo, sino en la integración.

== Componentes nativos de Unreal que se reutilizan

#tabla((1.6fr, 3fr, 2fr),
  [*Componente*], [*Para qué*], [*Observación*],
  [IK Rig e IK Retargeter], [Retarget del esqueleto canónico al del personaje.], [Plugins incluidos en el motor, usados por varios plugins de Fab.],
  [Interchange y exportador glTF], [Importar la animación como `UAnimSequence`.], [Ruta que declara RIGIPO en su ficha.],
  [Editor Scripting y Python], [Crear y guardar assets desde el toolset.], [Ya presentes en dbv-unreal-ai.],
  [Control Rig], [Hornear poses y editar resultados.], [Opcional.],
  [NNE (ONNX Runtime)], [Inferencia dentro del motor.], [Solo si se usan modelos exportados a ONNX.],
  [Motion Matching y Game Animation Sample (5.8)], [Seleccionar animaciones existentes en tiempo de ejecución.], [Alternativa a generar: reutilizar una biblioteca ya hecha.],
  [MetaHuman Animator (captura sin marcadores)], [Convertir un vídeo en Animation Sequence.], [Experimental según el manual de RIGIPO.],
)

== Entrada por vídeo

El manual de RIGIPO aclara que no convierte vídeo en animación, y remite a la captura sin marcadores de MetaHuman Animator. NVIDIA describe GEM-X como una reconstrucción de movimiento de cuerpo entero desde un vídeo sobre el cuerpo SOMA, el mismo esqueleto que usa Kimodo. Esa coincidencia hace posible, más adelante, aceptar vídeo como fuente sin cambiar el resto del flujo.

= Evaluación comparada

Los criterios son los que importan a dbv-unreal-ai. Las valoraciones son un juicio mío a partir de las fuentes, no una medición.

#tabla((1.5fr, 1.3fr, 1.1fr, 1.1fr, 1.3fr, 1.2fr),
  [*Criterio*], [*Kimodo local*], [*ARDY*], [*HY-Motion*], [*Servicios nube*], [*Comprar plugin*],
  [Licencia utilizable en la UE], [Probable; leer pesos], [Probable; leer], [Problemática], [Según proveedor], [Según vendedor],
  [Control espacial], [Alto], [Alto], [No documentado], [Bajo o medio], [Medio],
  [Calidad del movimiento], [Alta], [Alta, con horizonte corto], [Alta], [Variable], [Depende del modelo],
  [Hardware], [Exigente], [Exigente; Linux], [Muy exigente], [Ninguno], [Exigente],
  [Multiplataforma], [Windows y Linux; Mac con forks comunitarios en beta], [Linux], [Mac declarado], [Total], [Windows],
  [Coste por uso], [Ninguno], [Ninguno], [Ninguno], [Por uso], [Pago único],
  [Control por agente (MCP)], [Total], [Total], [Total], [Total], [Parcial, solo RIGIPO],
  [Madurez], [Alta], [Media; reciente], [Media], [Alta], [Alta],
  [Valor propio añadido], [Alto], [Alto], [Medio], [Bajo], [Nulo],
)

Conclusión de la matriz: Kimodo en local como base, nube como alternativa por proveedor, ARDY como segunda fase. Comprar un plugin queda descartado porque el objetivo declarado es construir el sistema propio.

= Arquitectura propuesta: DBV Motion

== Vista general

#grid(
  columns: (1fr, auto, 1fr, auto, 1fr, auto, 1fr),
  column-gutter: 4pt, align: horizon,
  caja[Prompt y restricciones\ (interfaz o agente MCP)],
  [→],
  caja[Backend Rust\ cliente, trabajos, coste],
  [→],
  caja[dbv-motion-service\ PC, Mac mini o nube],
  [→],
  caja[Toolset en Unreal\ importar, retargetear, validar],
)

#v(0.6em)

#tabla((1.3fr, 3.5fr),
  [*Capa*], [*Responsabilidad*],
  [Interfaz], [Pantalla de animación con prompt, duración, semillas, personaje destino y vista de trabajos. Reutiliza la biblioteca existente.],
  [Backend Rust], [Cliente del servicio de movimiento: comprueba su estado, lanza trabajos y descarga clips. Gestiona además la confirmación de coste, los proveedores en la nube y el registro de proveedores con su estado.],
  [Servicio de movimiento], [Proceso Python independiente (ver la sección de despliegue). Ejecuta el modelo local y expone una API HTTP. Un fallo de GPU no afecta a la aplicación ni al editor.],
  [Proveedores], [Una interfaz común con implementaciones: Kimodo local, servicios en la nube y, en el futuro, ARDY.],
  [Toolset de Unreal], [Crea el IK Rig del esqueleto canónico y el retargeter por personaje, importa el clip como `UAnimSequence`, calcula métricas y lo guarda.],
  [Servidor MCP], [Expone el conjunto como herramientas para cualquier IA conectada.],
)

== Contrato del proveedor

Cada proveedor devuelve el mismo objeto, para que el resto del sistema no dependa del modelo:

```
generate(prompt, duracion_s, semilla, num_muestras, restricciones, esqueleto)
  -> [ClipMovimiento]

ClipMovimiento:
  formato:       npz | bvh | glb
  esqueleto:     soma77 | otro (se normaliza)
  fps:           numero
  rotaciones_locales, traslacion_raiz, contactos_pies (si existen)
  metadatos:     modelo, version, semilla, prompt, restricciones, coste
```

Kimodo entrega en su NPZ las rotaciones locales por articulación, la trayectoria de la raíz y los contactos de los pies, que bastan para reconstruir una animación. La página de formatos no indica los fps del NPZ; hay que averiguarlo en la fase de validación.

== Herramientas MCP propuestas

Los nombres son una propuesta alineada con las convenciones actuales (`unreal_*`, `generation_jobs`).

#tabla((1.7fr, 3.3fr),
  [*Herramienta*], [*Función*],
  [`motion_providers`], [Lista proveedores, su estado, la GPU detectada y si pueden ejecutarse aquí.],
  [`motion_generate`], [Lanza una generación con prompt, duración, semilla, número de muestras, restricciones y personaje. Pide `confirm_cost` si el proveedor cobra.],
  [`motion_setup_character`], [Crea una sola vez el IK Rig y el retargeter para un personaje.],
  [`motion_import`], [Convierte un clip en `UAnimSequence`, con raíz en el sitio o con root motion.],
  [`motion_validate`], [Calcula deslizamiento de pies, penetración del suelo y continuidad, y captura el viewport.],
  [`motion_constraints_from_scene`], [Construye la trayectoria a partir de actores o puntos de la escena.],
)

== Correspondencia con las funciones de RIGIPO

#tabla((1.7fr, 3.3fr, 1.2fr),
  [*Función de RIGIPO*], [*Cómo se obtiene en DBV Motion*], [*Fiabilidad*],
  [Frase a animación], [Prompt al modelo. La IA conectada traduce y reescribe a inglés si el modelo lo necesita.], [Alta],
  [Waypoints en el suelo], [Restricción de trayectoria o waypoints 2D de Kimodo.], [Alta],
  [Pose fijada en un waypoint], [Keyframe de cuerpo completo en ese instante.], [Media],
  [Bucle, en el sitio, root motion], [Posproceso del clip antes de importar; otros plugins ya lo hacen.], [Alta],
  [Puños cerrados], [Posproceso de la pose de manos. El modelo trabaja internamente con 30 articulaciones y poco detalle de dedos.], [Media (inferencia)],
  [Insertar una animación existente], [Convertir sus poses a restricciones. Exige pasar una `AnimSequence` de Unreal al esqueleto canónico. Es lo más difícil.], [Baja (inferencia)],
  [Imagen a pose], [Requiere un estimador de pose aparte; Kimodo no lo incluye.], [Baja, fase tardía],
)

== Bucle de calidad con IA

Es el diferenciador. Para cada petición, la IA conectada puede:

+ Generar varias muestras (Kimodo admite varias por ejecución).
+ Importar la mejor según las métricas de `motion_validate`.
+ Capturar el viewport con la herramienta que ya existe, comprobar visualmente la acción y los pies.
+ Reintentar con otra semilla o con un prompt reformulado.
+ Guardar en la biblioteca el clip con prompt, semilla, modelo y restricciones, para reproducirlo.

== Seguridad y coste

- Local por defecto: los prompts y los clips no salen del equipo.
- Todo proveedor que cobre usa `confirm_cost`, igual que Tripo.
- Las claves de los servicios, en el almacén de credenciales del sistema.
- El servicio escucha por defecto solo en `127.0.0.1` y no usa el puerto 8000 ni el 8765 del servicio de audio. Si se abre a la red, exige un token (ver la sección de despliegue).

= Despliegue: servicio independiente

== Decisión

El motor de movimiento se construye como un *servicio independiente*, `dbv-motion-service`, con el mismo patrón que `dbv-audio-service`. dbv-unreal-ai se conecta a él como cliente; no se integra dentro de la aplicación.

Razones:

- *Patrón ya probado.* `dbv-audio-service` es un microservicio local en Python con FastAPI que expone `GET /health` y `POST /v1/generate`. Su README declara que existe para que el cliente de escritorio no incluya PyTorch ni CUDA y siga siendo ligero y apto para Microsoft Store.
- *Rust no aloja un modelo Python con CUDA.* Aun integrado, necesitaría un proceso aparte. La diferencia real es si se distribuye con la aplicación o por separado.
- *Licencias aisladas.* Los pesos de NVIDIA y el codificador basado en Llama no viajan dentro de una aplicación MIT ni de la versión de la Store.
- *Aislamiento de fallos.* Un error de GPU no tumba la aplicación ni el editor.
- *Puede estar en otra máquina.* Es la razón decisiva en tu caso; ver la topología.
- *Reutilizable.* Un CLI u otro cliente MCP pueden usarlo sin la aplicación.

== Topología con tu equipo

#grid(
  columns: (1fr, auto, 1fr, auto, 1fr),
  column-gutter: 4pt, align: horizon,
  caja[PC principal\ Unreal Engine 5.8\ dbv-unreal-ai],
  [↔],
  caja[Red local\ HTTP con token],
  [↔],
  caja[Mac mini de 32 GB\ dbv-motion-service],
)

#v(0.6em)

El PC ejecuta Unreal y la aplicación; el Mac mini hace de servidor de IA. El servicio devuelve clips en NPZ o BVH, del orden de unos pocos megabytes (cálculo mío a partir de las matrices de rotación). La importación y el retarget ocurren en el PC, dentro de Unreal. Si el PC tiene una GPU NVIDIA suficiente, el mismo servicio puede correr allí con el backend CUDA sin cambiar nada en la aplicación.

== Backends del servicio

#tabla((0.8fr, 1.4fr, 2.2fr, 2.4fr),
  [*Backend*], [*Hardware*], [*Origen*], [*Estado*],
  [`cuda`], [GPU NVIDIA], [Kimodo oficial (nv-tlabs).], [Referencia. Código Apache-2.0.],
  [`mps`], [Apple Silicon, PyTorch con Metal], [Forks comunitarios (`kimodo_macos`, `kimodo-macos`).], [Beta. Soportan MPS y CPU; uno ofrece un codificador de texto de 8 bits.],
  [`mlx`], [Apple Silicon, MLX], [Kimodo Turbo.], [Paquete de 16,3 GB con el codificador de Llama 3 ya convertido. Su autor lo midió en un M5 Pro de 48 GB.],
  [nube], [Ninguno], [SayMotion, Meshy, Hunyuan alojado.], [Opcional. Clientes en Rust dentro de la aplicación, como Tripo.],
)

== Lo que sabemos del Mac mini

Que NVIDIA no documente macOS no significa que no funcione. Lo que he encontrado, todo de terceros y sin ejecutar yo:

- Hay varios forks que ejecutan Kimodo en Apple Silicon con MPS, y uno que lo porta a MLX.
- Un complemento de Blender lista macOS como beta y recomienda 32 GB o más de memoria unificada, que es justo tu máquina.
- Una integración en QtMeshEditor, medida en un Mac de 24 GB, declara que un codificador de texto en int8 baja la memoria de 15,2 a 8,7 GB y la generación completa de unos 110 s a unos 23 s.
- Hacen falta adaptaciones: la extensión de corrección de movimiento del Kimodo oficial usa instrucciones x86, y MPS no tiene float64, de modo que el modelo se carga en CPU, se convierte y se mueve.
- No hay issues sobre macOS en el repositorio oficial.

Conclusión: es viable pero con trabajo de integración, y por eso la fase F0 empieza por el Mac mini. El servicio debe tratar el backend como configurable y no asumir CUDA.

== API propuesta

Sigue la forma del servicio de audio, con una diferencia: la generación puede tardar decenas de segundos o más, así que se propone un trabajo asíncrono con consulta de estado, no una respuesta en la misma petición.

#tabla((2fr, 3.2fr),
  [*Endpoint*], [*Función*],
  [`GET /health`], [Estado (cargando, listo o error), backend activo y memoria en uso.],
  [`GET /v1/info`], [Capacidades: modelos, esqueletos, duración máxima y tipos de restricción.],
  [`POST /v1/jobs`], [Crea un trabajo de generación y devuelve su identificador.],
  [`GET /v1/jobs/{id}`], [Estado y progreso; al terminar, la lista de clips.],
  [`GET /v1/clips/{id}`], [Descarga el clip en el formato pedido: npz, bvh o glb.],
  [`GET /v1/history` y `DELETE /v1/history/{id}`], [Biblioteca local persistente, como en el servicio de audio.],
)

```
POST /v1/jobs
{
  "prompt": "a person walks forward and waves",
  "duration_s": 5,
  "seed": 0,
  "num_samples": 3,
  "model": "kimodo-soma-rp-v1.1",
  "constraints": [],      // formato JSON de restricciones de Kimodo
  "output": ["npz", "bvh"]
}
```

El puerto por defecto debe ser configurable y distinto del 8000 (MCP de Unreal) y del 8765 (servicio de audio). Kimodo Turbo usa el 8765 en su interfaz web, así que conviene evitarlo; el 8766 es una propuesta, no una comprobación.

== Seguridad en red

- Por defecto, solo `127.0.0.1`.
- Para usar el Mac mini desde el PC, la escucha en la red local se activa de forma explícita y exige un token compartido en la cabecera `Authorization`, guardado en el almacén de credenciales del PC.
- En HTTP plano, los prompts y los clips viajan sin cifrar por la red local. No exponer el servicio a Internet; si hace falta acceso remoto, usar una VPN.

== Reparto de responsabilidades

#tabla((1.4fr, 3.6fr),
  [*Componente*], [*Qué hace*],
  [`dbv-motion-service`], [Carga el modelo, genera, mantiene el historial, exporta NPZ y BVH y aplica posprocesos del clip (bucle, en el sitio).],
  [dbv-unreal-ai (Rust e interfaz)], [Vista de animación, cliente del servicio, herramientas MCP, confirmación de coste y proveedores en la nube.],
  [Toolset de Unreal (Python)], [Crea el IK Rig y el retargeter, importa el clip, valida y guarda el asset.],
  [Biblioteca], [Guarda los clips con prompt, semilla, modelo y restricciones.],
)

= Plan por fases

#tabla((0.8fr, 2.6fr, 2.6fr, 0.7fr),
  [*Fase*], [*Contenido*], [*Criterio de aceptación*], [*Tamaño*],
  [F0 Validación], [Cuatro pruebas técnicas: (a) Kimodo SOMA-RP v1.1 en la GPU disponible, con cinco prompts, midiendo tiempo y VRAM; (b) importar el resultado en UE 5.8 y retargetear a Manny por Python; (c) confirmar los fps y la licencia de los pesos; (d) probar el Mac mini con un fork de MPS y con Kimodo Turbo (MLX), midiendo tiempo y memoria.], [Un clip de «caminar» reproducido en Manny sin deslizamiento visible, y decisión documentada de ir o no ir.], [S],
  [F1 MVP local], [Servicio `dbv-motion-service` con backend CUDA o Mac, `motion_generate`, importación, biblioteca y trabajos. Un personaje, humanoide.], [Una frase produce una `AnimSequence` guardada y catalogada, desde la interfaz y desde un agente.], [M],
  [F2 Control], [Trayectorias, waypoints y poses fijadas.], [Un personaje recorre un camino dibujado y se detiene en una pose.], [M],
  [F3 Calidad], [Varias muestras, `motion_validate`, bucle con captura del viewport.], [La IA descarta sola un clip con pies deslizantes.], [M],
  [F4 Proveedores], [Nube opcional, selección automática de backend y apertura a la red con token.], [La aplicación del PC genera usando el servicio del Mac mini o un proveedor externo.], [M],
  [F5 Tiempo real], [Evaluar ARDY y generación en partida.], [Informe con latencia, licencia y viabilidad.], [L],
)

Tamaños relativos (S, M, L), no horas. La fase F0 es la que decide el resto; si falla la importación o el retarget, se rediseña la etapa 5 antes de escribir código de producto.

== Opciones para importar a Unreal (decisión de F0)

+ *GLB desde el sidecar* e importación con Interchange, que es lo que declara hacer RIGIPO. Es la más probada.
+ *FBX desde el sidecar* mediante una herramienta externa. Añade una dependencia.
+ *Escritura directa de las pistas de huesos desde Python en Unreal.* La más limpia si la API lo permite. No la he verificado: comprobarlo en el índice de la API Python de UE 5.8.

= Riesgos

#tabla((2fr, 0.9fr, 3fr),
  [*Riesgo*], [*Impacto*], [*Mitigación*],
  [Licencia de los pesos de Kimodo para uso comercial sin aclarar], [Alto], [Leer la NVIDIA Open Model License completa en F0. Si limita, ofrecer el modelo como descarga del usuario, no redistribuido por la aplicación.],
  [Codificador de texto con licencia de terceros (LLM2Vec; MotionSmith menciona Llama 3 8B Instruct)], [Medio], [Revisar la licencia del codificador. No redistribuirlo con la aplicación.],
  [HY-Motion excluido en la UE], [Medio], [No usarlo como base. Si se ofrece en la nube, revisar los términos del proveedor.],
  [VRAM de 17 GB], [Medio], [Codificador de texto en CPU (menos de 3 GB), el Mac mini con 32 GB de memoria unificada, proveedores en la nube y detección de hardware con aviso.],
  [Mac solo con forks comunitarios en beta. La extensión de corrección de movimiento de Kimodo usa instrucciones x86 y los forks la adaptan], [Medio], [Prueba en F0 en el Mac mini. Si falla, ejecutar el servicio en el PC o usar un proveedor en la nube.],
  [Los forks de Mac son de terceros, con licencias propias (el complemento de Blender es GPL-3.0) y un paquete incluye el codificador de Llama 3], [Medio], [Revisar cada licencia, no copiar código sin comprobarla y usar los forks como referencia o descargarlos del autor.],
  [Calidad del retarget con rigs propios], [Medio], [Validar con Manny y MetaHuman primero; avisar de que los rigs a medida pueden variar, como admite RIGIPO.],
  [Pies deslizantes y artefactos], [Medio], [Métricas en `motion_validate`, varias muestras y reintento. Kimodo ofrece contactos de pies en su salida.],
  [Conflicto de puertos con el MCP de Unreal (8000)], [Bajo], [Puerto libre automático en el sidecar y avisos claros, como hizo RIGIPO tras sus incidencias.],
  [Instaladores de Windows y macOS sin firmar], [Bajo], [Ya conocido en la aplicación; la versión de Microsoft Store sí está firmada.],
  [Cambios rápidos del ecosistema], [Medio], [Aislar los modelos tras la interfaz de proveedor y evitar acoplarse a un solo formato.],
)

= Preguntas abiertas

+ ¿Qué GPU tiene el PC principal y qué chip tiene el Mac mini? Los 32 GB indican memoria unificada de Apple Silicon, pero no el modelo. Decide qué máquina hace de servidor en F0.
+ ¿El uso previsto es investigación, docencia o producto comercial? Condiciona la lectura de las licencias.
+ ¿Solo humanoides, o también criaturas? Para criaturas, Tripo con presets ya cubre una parte.
+ ¿Qué personajes tienes que funcionar el primer día (Manny, MetaHuman, Mixamo, los tuyos)?
+ ¿Quieres generación durante la partida a medio plazo? Si sí, ARDY pasa a ser prioritario.
+ ¿Dónde se aloja la biblioteca de clips y qué metadatos quieres guardar?

= Qué no está verificado

- No he ejecutado ningún modelo ni plugin; todo viene de la documentación y de fichas públicas.
- El modelo interno de RIGIPO no se declara.
- La licencia exacta de los pesos de Kimodo y de ARDY para uso comercial (solo la ficha de ARDY lo afirma).
- Los fps del NPZ de Kimodo y el idioma admitido en los prompts.
- Los forks de Mac: no los he ejecutado. Los tiempos y la memoria que citan son los que declaran sus autores, en máquinas distintas a la tuya.
- El texto completo de la licencia de HY-Motion (solo he visto una cita en un issue del repositorio).
- La API Python de Unreal para escribir pistas de animación directamente.
- Los precios de los servicios cambian; los de SayMotion y fal.ai son los publicados al consultar.

= Fuentes

- RIGIPO, ficha de Fab: #link("https://www.fab.com/listings/5d79abf2-ac69-4372-be7d-644c0dd97da5")[fab.com/listings/5d79abf2-ac69-4372-be7d-644c0dd97da5]
- RIGIPO, web: #link("https://rigipo.com")[rigipo.com]
- RIGIPO Animation Handbook: #link("https://docs.google.com/document/d/1lgM5bU3qp1CfLrlPaLbJ6xqgP3sSrK7g/mobilebasic")[Google Docs]
- dbv-unreal-ai: #link("https://github.com/davidbuenov/dbv-unreal-ai")[github.com/davidbuenov/dbv-unreal-ai]
- Kimodo, repositorio: #link("https://github.com/nv-tlabs/kimodo")[github.com/nv-tlabs/kimodo]
- Kimodo, documentación y formatos de salida: #link("https://research.nvidia.com/labs/sil/projects/kimodo/docs/user_guide/output_formats.html")[research.nvidia.com]
- Kimodo, informe técnico: #link("https://arxiv.org/abs/2603.15546")[arxiv.org/abs/2603.15546]
- Kimodo en Apple Silicon (forks comunitarios): #link("https://github.com/sjchoi86/kimodo_macos")[kimodo_macos], #link("https://github.com/waylake/kimodo-macos")[kimodo-macos], #link("https://github.com/octaviusp/kimodo-turbo")[kimodo-turbo (MLX)], #link("https://huggingface.co/Javascript/Llama-3-Kimodo-Turbo")[paquete Kimodo Turbo], #link("https://github.com/atticus-lv/kimodo_motion")[complemento de Blender] y #link("https://github.com/fernandotonon/QtMeshEditor/pull/1142")[integración en QtMeshEditor]
- dbv-audio-service: #link("https://github.com/davidbuenov/dbv-audio-service")[github.com/davidbuenov/dbv-audio-service]
- ARDY: #link("https://github.com/nv-tlabs/ardy")[github.com/nv-tlabs/ardy] y #link("https://huggingface.co/nvidia/ARDY-Core-RP-20FPS-Horizon40")[ficha del modelo]
- HY-Motion 1.0: #link("https://github.com/Tencent-Hunyuan/HY-Motion-1.0")[repositorio] y #link("https://github.com/Tencent-Hunyuan/HY-Motion-1.0/issues/49")[issue sobre el territorio de la licencia]
- MotionBricks: #link("https://arxiv.org/pdf/2604.24833")[arxiv.org/pdf/2604.24833]
- SayMotion: #link("https://github.com/SayMotion/REST-API")[REST API] y #link("https://deepmotion.com/pricing-saymotion")[precios]
- Meshy, API de animación: #link("https://docs.meshy.ai/api/animation")[docs.meshy.ai/api/animation]
- Tripo, animación: #link("https://developers.tripo3d.com/en/models/animation")[developers.tripo3d.com]
- Hunyuan Motion en fal.ai: #link("https://fal.ai/models/fal-ai/hunyuan-motion/fast/llms.txt")[fal.ai]
- Plugins de Fab: #link("https://www.fab.com/listings/3d83439b-d1b1-4345-865e-08ed69b995b2")[MotionSmith], #link("https://www.fab.com/listings/47e0108e-c8a9-4bee-b3c8-710786dd9b47")[MIA MotionForge], #link("https://www.fab.com/listings/c746ffa2-7d6c-4a85-b0d8-eec7090636f8")[Animotive Kimodo]
- Game Animation Sample para UE 5.8: #link("https://www.unrealengine.com/tech-blog/download-the-latest-game-animation-sample-project-now-updated-for-ue-5-8")[Epic Games]
- SOMA Retargeter y GEM-X: #link("https://developer.nvidia.com/blog/?p=125128")[blog de NVIDIA]
