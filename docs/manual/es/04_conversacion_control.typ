// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 4: Conversación, autonomía y control
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(4, "Conversación, autonomía, recetas y código", nivel: "Básico", vistas: ("Conversación",), version-ue: "UE 5.8.4+ / 5.9")

#objetivo[
  Dominar el panel de Conversación: ajustar niveles de autonomía, revisar tarjetas de aprobación y validación Python, usar la visión del viewport, editar y compilar código, y ejecutar Recetas guiadas.
]

== La conversación conectada al editor

Cuando conectas un proyecto y una IA, el asistente descubre las herramientas disponibles del editor (más de 280 en un proyecto preparado, incluyendo en UE 5.9 las herramientas nativas de Blueprints, captura, consola, rendimiento y Unreal Canvas).

#captura("01-conversacion-agente.png", [La IA propone un script y espera: la tarjeta enseña el código entero antes de que pulses «Permitir».])

=== Niveles de autonomía

En el panel de Conversación puedes regular en todo momento cuánta libertad das a la IA:

#figura("niveles_autonomia.svg", [Los cinco niveles de autonomía disponibles en DBV Unreal AI y la regla invariante de control de costes.])

#tabla(
  (1.5fr, 3.6fr),
  [*Nivel*], [*Cuándo conviene*],
  [🛡 *Preguntar todo*], [Cuando quieres ver cada llamada, también las consultas.],
  [👁 *Solo lectura*], [Para preguntar, revisar o aprender sin que nada cambie.],
  [✋ *Preguntar al modificar*], [El recomendado para el día a día: consulta sola y pregunta antes de cambiar algo.],
  [⚡ *Automático*], [Para tareas largas en un proyecto con una versión guardada. Solo pregunta por el código.],
  [⚠ *Total*], [No pregunta nada, ni siquiera por los comandos del sistema. Úsalo solo si puedes permitirte volver a la versión anterior.],
)

Gastar créditos de Tripo o World Labs se confirma siempre, en cualquier nivel. Las herramientas de la 5.9 que lanzan programas en tu equipo (`ShellToolset`) piden permiso en todos los niveles menos en *Total*.

Cuando la IA espera tu aprobación y estás en Unreal Engine, la aplicación te avisa con un parpadeo y un sonido.

=== Saber qué está haciendo la IA

#nuevo Un indicador fijo sobre el cuadro de texto dice si la IA trabaja, qué hace, cuánto lleva y desde cuándo no da señales. También avisa si espera tu respuesta, y a qué hora terminó, se detuvo o falló.

La conversación enseña una línea por tipo de acción, como «Colocar objetos en el nivel · 13». Al desplegarla ves qué tocó en cada llamada. Los fallos se ven sin desplegar nada y, al acabar, hay un resumen de lo que ha cambiado.

=== Escribir mientras trabaja

#nuevo No hace falta esperar a que termine para corregir el rumbo:

- *Asistente integrado, Claude Code y Codex:* leen tu mensaje en mitad de la tarea.
- *Los demás agentes,* como Antigravity: el mensaje queda en una cola a la vista y se envía al acabar. Con #boton("Enviar ahora") se interrumpe lo que hace y lo lee ya, sin perder la conversación.
- *Si la IA te ha hecho una pregunta,* lo que escribas es la respuesta.
- *#boton("Detener")* corta el trabajo, y lo que estuviera en cola vuelve al cuadro de texto.

Si el servicio de un agente falla, la aplicación explica el motivo y ofrece #boton("Continuar"). Lo que ya había hecho, sigue hecho.

=== Validación previa de Python y botón «Deshacer este turno»

Uno de los mayores quebraderos de cabeza al usar IAs genéricas con Unreal Engine es que inventan métodos de Python que no existen o están obsoletos. DBV Unreal AI soluciona esto en dos capas:

+ *Validación estática antes de preguntar:* antes de enseñarte una tarjeta de aprobación de `run_python`, la app valida el script contra la API real de *tu versión exacta del motor*. Si detecta un símbolo `No existe` u `Obsoleto`, se lo devuelve automáticamente a la IA para que lo corrija sin hacerte perder tiempo.
+ *Reversión atómica en 1 clic:* si tras aprobar varias acciones el resultado en la escena no te convence, pulsa #boton("↩️ Deshacer este turno"). La app revierte en bloque todas las transacciones de ese turno en Unreal Engine (y te pregunta si quieres borrar también los assets creados).

#atencion[
  Las acciones que compilan y guardan Blueprints (como la configuración de Convai) pueden no revertirse por completo con *Deshacer este turno*. En proyectos reales, guarda una versión antes de empezar (Tema 2).
]

== Visión del viewport, capturas y archivos adjuntos

La IA no tiene por qué trabajar «a ciegas»:

- Pulsa #boton("📷 Capturar viewport") para tomar una captura del visor actual de Unreal (con rejilla en metros y etiquetado) y enviársela al modelo multimodal para que evalúe iluminación, composición o errores visuales.
- Pulsa #kbd("Ctrl+V") directamente en el cuadro de texto para pegar una captura del portapapeles, o arrastra imágenes (`PNG`, `JPG`, `WebP` hasta 10 MB) y documentos de texto sobre la conversación. Incluso si tu modelo no tiene visión, la app guarda la imagen y la IA puede pasar su ruta a Tripo para generar un modelo 3D a partir de ella.

== Editar y compilar código y documentos del proyecto

La IA puede proponer cambios con *diff* revisable en `Source/` (incluyendo `*.Build.cs`), `Content/Python/`, `Config/*.ini`, los `.md` de la raíz y la documentación de `docs/` y `dbv-unreal-ai/docs/`. En UEFN, también en los `.verse` de `Content/` (Tema 10). Nunca modifica `.uasset`, `.umap` ni archivos fuera del proyecto. #nuevo En las dos carpetas de documentación valen, además de `.md`, los formatos `.typ`, `.txt`, `.toml`, `.bib`, `.csv` y `.svg`.

Al aceptar cambios en C++:
- Si solo cambian ficheros `.cpp`, la app lanza *Live Coding* automáticamente con el editor abierto.
- Si cambian cabeceras (`.h`) o reglas de módulo (`*.Build.cs`), la app te avisa, espera a que cierres el editor, compila con *UnrealBuildTool* y te ofrece reabrir el editor reconectándolo sola.
- Si hay errores de compilación, se devuelven automáticamente a la IA (hasta dos intentos seguidos) para que los corrija.

== Recetas guiadas: tus flujos clave en un clic

Pulsa #boton("📋 Recetas") en la conversación para iniciar flujos completos paso a paso. Al terminar, la app ejecuta automáticamente `recipe_check` contra el editor para verificar qué se cumplió (`✓`) y qué falta (`✗`).

#tabla(
  (1.5fr, 2.7fr, 1.3fr),
  [*Receta (Unreal Engine)*], [*Qué construye y comprueba*], [*Requisitos*],
  [*Nivel de prueba*], [Suelo plano `DBV_Floor` con colisión en Z = 0, luz direccional, cielo (`SkyAtmosphere` + `SkyLight`), `PlayerStart` y `NavMeshBoundsVolume` en `DBV/TestLevel`.], [Solo editor],
  [*Personaje de Tripo con animaciones*], [Modelo humanoide de Tripo, auto-rig, animaciones *idle/walk/run*, importación y montaje en `Character Blueprint` orientado y listo para Play.], [Editor + Tripo],
  [*Caminar por un mundo de World Labs*], [Coloca un mundo de la biblioteca a escala métrica con suelo en Z = 0, colisión alineada y `PlayerStart` sobre el terreno.], [Editor + Mundo en Biblioteca],
  [*MetaHuman que habla con Convai*], [Lee las guías de Convai, configura el MetaHuman y el jugador, añade `NavMesh` y zonas opcionales del nivel.], [Editor + Plugin Convai],
  [*Diagnosticar un fallo en ejecución*], [Usa la Caja Negra para grabar mientras juegas, cruza sensaciones con datos reales y confirma la causa antes de tocar nada.], [Solo editor],
)

#captura("02-unreal-engine-nivel.png", [Una escena montada en Unreal Engine con modelos de la Biblioteca y la ayuda de la IA.])

#consejo[
  *Cómo gastar menos tokens y obtener mejores respuestas:* todo lo que devuelven las herramientas se reenvía en cada turno. Pide cosas concretas («lista solo las luces del nivel» en vez de «descríbeme todo el proyecto») y agrupa cambios pequeños en una sola petición. Si empiezas una tarea distinta, crea una *conversación nueva* para limpiar el contexto.
]

#actividad("Construye y personaliza tu Nivel de prueba")[
  + Comprueba que tienes el nivel de autonomía en *✋ Preguntar al modificar*.
  + Pulsa #boton("📋 Recetas") → elige *Nivel de prueba* → #boton("Empezar").
  + Revisa cada tarjeta de aprobación antes de pulsar #boton("Permitir") y comprueba el informe final de `recipe_check`.
  + Ahora pide a la IA una modificación creativa y luego prueba el botón #boton("📷 Capturar viewport"):
  #prompt[
    Cambia la iluminación a un atardecer cálido con sombras largas, añade 3 cubos a modo de plataformas escalonadas cerca del PlayerStart y captura el viewport para valorar cómo ha quedado.
  ]
  5. Prueba a pulsar #boton("↩️ Deshacer este turno") sobre una prueba pequeña (por ejemplo, añadir una esfera roja) para comprobar cómo se revierte al instante en Unreal.
]

#guia-formador(titulo: "Qué enseñar primero")[
  - *Receta estrella:* *Nivel de prueba* no requiere Tripo ni créditos y funciona en menos de 2 minutos. Hazla primero en tu pantalla explicando en voz alta qué contiene la tarjeta de aprobación (nombre de la herramienta, argumentos y el validador de Python).
  - *Destaca el botón «Deshacer este turno»:* a los desarrolladores de Unreal les da vértigo dejar que una IA toque su nivel. Enseña un cambio rápido y reviértelo con un clic.
  - *Ojo con la autonomía:* advierte que *⚠ Total* está pensado solo para cuando tienes una versión guardada y sabes lo que haces; con un grupo, que todo el mundo trabaje en *✋ Preguntar al modificar*.
]
