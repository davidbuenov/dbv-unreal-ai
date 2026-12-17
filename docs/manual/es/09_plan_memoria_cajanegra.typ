// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 9: Plan, Memoria y Caja Negra
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(9, "Plan, Memoria del proyecto y Caja Negra", nivel: "Intermedio", vistas: ("Plan", "Conversación"), version-ue: "UE 5.9 / 5.8.4 / UEFN")

#objetivo[
  Trabajar en proyectos medianos y grandes sin perder contexto entre sesiones mediante la *Memoria del proyecto* y la vista *Plan*, y depurar fallos reales de jugabilidad con mediciones objetivas usando la *Caja Negra*.
]

== Vista Plan y Memoria del proyecto

Cuando un proyecto de Unreal crece durante días o semanas, cada nueva conversación con una IA suele sufrir «amnesia»: olvida tus convenciones de nombres, qué Blueprints no se deben tocar o qué tareas quedan pendientes. DBV Unreal AI resuelve esto guardando la memoria *dentro de tu propio proyecto*, no dentro de un chat concreto.

#captura("08-plan-tareas.png", [Vista Plan: el objetivo, las tareas con su criterio de «hecho», los créditos previstos y el siguiente paso.])

=== Cómo funciona la Memoria del proyecto
- Al activarla en #menu("Plan", "Memoria") (o al aceptar una propuesta de «Recordar» en el chat), la app crea únicamente dos ficheros en inglés dentro de `dbv-unreal-ai/` junto a tu `.uproject` o tu `.uefnproject`:
  - `dbv-unreal-ai/memory.md`: decisiones técnicas, convenciones, zonas del nivel y advertencias del proyecto.
  - `dbv-unreal-ai/task.md`: objetivo actual y lista de tareas pendientes o completadas.
- *Portable y versionable:* viajan con tu proyecto en Git o Perforce y sirven para *cualquier IA* que conectes mañana (Claude Code, Codex, Ollama…). La app nunca toca `AGENTS.md` ni `CLAUDE.md` por su cuenta, y *siempre te pregunta* antes de guardar entradas (puedes marcar, editar o descartar varias entradas en una sola tarjeta).

=== Planificar tareas y verificar resultados
Pulsa #boton("Planificar") en la vista *Plan*, describe un objetivo (por ejemplo, «montar un patio medieval iluminado con 2 guardias patrullando y sonido ambiente») y la IA propondrá un plan estructurado con:
- Pasos pequeños y ordenados.
- Cómo comprobar en el editor que cada tarea está realmente hecha.
- Estimación automática de créditos (calculada por la app con las tablas oficiales; aceptar el plan no gasta nada).
- Botón #boton("Hacer esta tarea") para ejecutar paso a paso desde la conversación.

En la *5.9 y la 5.8.4*, la app comprueba en el editor los criterios de «hecho». #nuevo En los proyectos de *UEFN* también funcionan el Plan y la memoria, pero el final de cada tarea lo confirmas tú.

=== Tus documentos, junto al proyecto
Los manuales y guías que pidas a la IA van en `dbv-unreal-ai/docs/`. Tú también puedes dejar ahí los tuyos (documento de diseño, normas de nombres, referencias) para que la IA los lea.

== Caja Negra: depurar lo que ocurre mientras juegas

Muchos bugs en videojuegos solo ocurren en ejecución («la cámara tiembla al girar», «el personaje a veces salta raro», «pega tirones al acercarme a la puerta»). Pedirle a una IA que adivine mirando código suele llevar a cambios aleatorios. La *Caja Negra* aplica un principio de ingeniería: *medir primero, tocar código después*.

#figura("ciclo_caja_negra.svg", [Ciclo de depuración con la Caja Negra: grabar sin modificar el proyecto, marcar fallos con F10, verificar la fiabilidad de los datos con gaps y corregir la causa real.])

=== Cómo grabar y analizar una sesión paso a paso
+ Pulsa #boton("⏺ Caja negra") junto a *Probar en Play* en la Conversación (modos: *En el editor (PIE)*, *Partida ya en marcha* o *Elegir qué grabar…*), o usa la receta *Diagnosticar un fallo en ejecución*.
+ Describe qué has notado. La IA te propone un plan de grabación (`session_plan`): qué señales medir (tu personaje, cámara, actores o sockets concretos, variables de Blueprint, FPS, modo de movimiento, pausa…). *La Caja Negra solo lee el juego: nunca modifica el proyecto.*
+ Aprueba `session_start`. Mientras graba, la app desactiva temporalmente «Usar menos CPU en segundo plano» para que el editor no se frene al perder el foco.
+ *Haz clic dentro del viewport de Play* para darle el foco del teclado, juega con normalidad y pulsa #kbd("F10") justo cuando notes el problema (se guarda una marca temporal; puedes pulsar tantas veces como necesites).
+ Cuando acabes, pulsa #boton("Terminar") en el panel flotante inferior derecho (o detén Play).
+ La IA analiza los datos (`session_analyze`) y te responde siempre en tres bloques claros:
  - *Lo que notaste* (tus marcas de #kbd("F10") y tu descripción).
  - *Lo que dicen los datos* (telemetría exacta alrededor de cada marca).
  - *Conclusión* (causa confirmada o hipótesis pendiente de aislar).

=== El filtro anti-engaño: `gaps` siempre va primero
Antes de sacar conclusiones, la Caja Negra ejecuta `gaps` para comprobar si la medición es fiable (si hubo FPS demasiado bajos, tirones prolongados o pausas). Si la grabación no es fiable, la IA te lo dice claramente y te pide repetir en lugar de inventar una causa falsa. Después analiza `frame_budget`, `stillness` (temblor en reposo), `oscillation` (vaivén entre dos valores), `jumps` (saltos), `follow` (seguimiento entre objetos), `transitions`, `timeline` y `around_marks`.

=== #nuevo En UEFN: diagnóstico con los logs
UEFN no tiene grabadora. En un proyecto UEFN, #boton("⏺ Caja negra") no abre los modos ni usa F10: le pide a la IA que te pregunte qué has notado y diagnostique con lo que ya hay, la salida de Verse (`uefn_verse_output`), el log del cliente (`uefn_client_log`) y tu código Verse. La respuesta separa lo *medido* (lo que sale en los logs, citado) de lo *calculado* (lo que deduce del código). Si falta un dato (la semilla, el nivel, el motivo de un reinicio…), te propone la línea de `Print` que añadir y espera a que vuelvas a jugar.

#consejo[
  *Play-testing autónomo rápido (`unreal_playtest`):* además de la Caja Negra interactiva, la IA puede lanzar una prueba rápida automática en PIE sin congelar el editor para comprobar si el jugador cae al vacío (`fell_out_of_world`), medir FPS y recoger errores del log.
]

#actividad("Activa la Memoria y haz una prueba de Caja Negra")[
  + Entra en #menu("Plan", "Memoria") y pulsa #boton("Activar memoria del proyecto"). Revisa los dos ficheros que crea en `dbv-unreal-ai/`.
  + En Conversación, pide a la IA que guarde una regla del proyecto:
  #prompt[
    Recuerda en la memoria del proyecto que todos los actores de iluminación deben ir en la carpeta Lighting del Outliner y que el proyecto usa escala en centímetros.
  ]
  3. Pulsa #boton("⏺ Caja negra") → *En el editor (PIE)*, entra en Play, muévete unos segundos, pulsa #kbd("F10") dos veces y pulsa #boton("Terminar") para ver el informe estructurado de rendimiento y movimiento.
]

#guia-formador(titulo: "Cómo presentar la Caja Negra")[
  - Cuenta brevemente el origen real de esta función: nació depurando un proyecto real de VR donde 5 minutos de grabación por fotograma revelaron una transformación invertida y una nota obsoleta en la memoria que nadie veía a ojo.
  - Recuerda que hay que *hacer clic dentro de la ventana de Play* antes de pulsar #kbd("F10"), para que el foco del teclado esté en Unreal y no en la app.
]
