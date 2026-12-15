// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 10: UEFN y Verse
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(10, "UEFN y programación en Verse con IA", nivel: "Intermedio", vistas: ("Proyecto", "Conversación"), version-ue: "UEFN 43 y 44 (Windows)")

#objetivo[
  Conectar Unreal Editor for Fortnite (UEFN) a DBV Unreal AI, aprovechar la skill de Verse de Epic y la búsqueda real sobre digests (`verse_api_search`), compilar en bucle cerrado con `BuildAll` y probar tus cambios en sesión.
]

== Integración nativa con UEFN (sin plugins propios que compilar)

DBV Unreal AI trabaja con *UEFN* en Windows a través del servidor MCP oficial que ya trae el propio UEFN (`127.0.0.1:8000/mcp`). Funciona con la 43 y la 44, aunque Epic cambió el nombre de las herramientas entre una y otra.

#atencion[
  *Si UEFN tiene un diálogo abierto* (por ejemplo, el de crear una versión privada), rechaza todas las llamadas de la IA. Cierra la ventana y repite la petición.
]

=== Detección segura y diagnóstico de 7 comprobaciones
En la vista *Proyecto*, la aplicación detecta UEFN, su versión real (incluso si el Epic Games Launcher va retrasado tras un parche) y tus proyectos `.uefnproject` — *sin leer nunca la línea de comandos de UEFN*, que contiene tu código privado de acceso de Epic. Si no encuentra UEFN, pulsa #boton("Elegir la carpeta de UEFN…") y selecciona la carpeta de Fortnite; si tu proyecto está fuera de las carpetas habituales, ábrelo con #boton("Elegir proyecto…").

El diagnóstico comprueba 7 puntos concretos con solución guiada para cada uno:
+ UEFN instalado y versión compatible.
+ Editor de UEFN abierto (con botón #boton("Abrir UEFN") vía Launcher).
+ Proyecto abierto en UEFN.
+ Python activado (opcional: el MCP de UEFN funciona sin Python).
+ Servidor MCP respondiendo en el puerto `8000` (activa en UEFN: #menu("Edit", "Editor Preferences", "Agentic Workflows", "Model Context Protocol", "Start Server")). Detecta incluso el fallo silencioso cuando otro editor ocupó el puerto `8000` y UEFN muestra falsamente «Running».
+ Herramientas de UEFN disponibles.
+ *Skill de Verse de Epic* instalada (opcional, pero muy recomendada: se descarga de GitHub con un clic desde el diagnóstico, en el proyecto o en tu usuario).

== Cómo consigue la IA escribir Verse moderno que compila de verdad

Uno de los grandes retos de Verse es que muchos modelos de IA mezclan sintaxis antigua (`creative_device`) o inventan funciones que no existen en tu versión de UEFN. DBV Unreal AI combina tres piezas:

+ *Prompt especializado con Scene Graph primero:* prioriza componentes modernos de *Scene Graph* (`class<final_super>(component)`) frente a dispositivos heredados.
+ *`verse_reference`:* pone la *skill de Verse de Epic* (Magnus Enebakk) al alcance de *cualquier IA* (local, API o agente).
+ *`verse_api_search`:* busca firmas reales directamente en los *digests* del proyecto en disco para que la IA no invente nunca nombres de clases ni eventos.

#figura("bucle_uefn_verse.svg", [Bucle cerrado de desarrollo en Verse: consultar digests reales, aprobar diff en Content/, compilar con BuildAll hasta 0 errores y verificar en sesión con LogVerse.])

=== Bucle cerrado de compilación (`BuildAll`) y prueba en sesión
- Los cambios en `Content/*.verse` se presentan como *diff* revisable y se escriben a través del propio UEFN.
- Tras aprobar, la app compila con `BuildAll`. Solo muestra *«Compila»* si la lista de errores vuelve vacía.
- Si hay errores, regresan estructurados a la IA (`fichero:línea · código · mensaje`) hasta un máximo de *5 intentos*, siempre con tu aprobación en cada ronda.
- Después puedes lanzar la *sesión de UEFN* (unos 2 min al subir el proyecto), enviar los cambios de Verse, iniciar/parar partida y leer la salida real de `LogVerse` filtrando por marcas de prueba (ej. `ZZTEST`).
- Si el código usa una API experimental, la app te avisa: una isla con funciones experimentales no se puede publicar.

=== Actores con carga espacial
Map Check da el error «World references spatially loaded actor» cuando un componente apunta a un actor que se puede descargar durante la partida. #nuevo La IA lo comprueba en los actores que conecta a sus componentes. Si UEFN no le deja cambiarlo en algún dispositivo, te dice en cuáles desmarcar *Is Spatially Loaded* en el panel *Details*.

== Recetas para UEFN y utilidades del proyecto

Con UEFN conectado, el botón #boton("📋 Recetas") muestra cuatro recetas diseñadas con *Scene Graph*:

#tabla(
  (1.6fr, 3.8fr),
  [*Receta UEFN*], [*Qué construye*],
  [*Zona de puntuación*], [Componente de zona que detecta jugadores y lanza un `scene_event` hacia arriba + componente de reglas que suma puntos.],
  [*Jugadores que entran tarde*], [Rastreador de jugadores suscrito a `TeamMemberSpawnedEvent` que cuenta también a quienes se unen con la partida empezada, sin bucles de sondeo.],
  [*Temporizador y mecha*], [Cuenta atrás cancelable con concurrencia nativa de Verse (`race { Sleep(Seconds); CancelEvent.Await() }`).],
  [*Traer modelo de Biblioteca*], [Importa un `.glb` de tu Biblioteca o de Tripo como `StaticMesh` usando el propio UEFN y lo coloca cerca del inicio.],
)

En la vista *Proyecto* hay también utilidades para manejar la carpeta de la isla. Usan *UEFNKit*, la herramienta de Epic, que la app descarga en una versión revisada y comprueba con su `sha256`:

- #boton("Hacer una copia de pruebas"): otro proyecto igual, para probar sin tocar el bueno.
- #boton("Instalar un ejemplo de Epic"): lo descarga como proyecto nuevo.
- #boton("Exportar para compartir"): un `.zip` sin tu identidad de creador.
- #boton("Eliminar proyecto"): borra su carpeta para siempre, tras pedirte confirmación.

Para guardar versiones con Lore, ve al Tema 2. Para publicar la isla, al Tema 11.

#concepto("NPCs con voz e IA nativos en UEFN: Persona Device y persona_component")[
  Si en Unreal Engine completo usamos *Convai* para dar voz y conversación a MetaHumans (Tema 7), en UEFN Epic ofrece su equivalente nativo mediante el sistema experimental de *Persona Device / `persona_component`* (LLM Conversations):
  - *Conversación libre por voz:* defines la personalidad, historia y límites del NPC mediante texto plano en vez de árboles rígidos; los jugadores hablan por el chat de voz de Fortnite y el personaje responde en tiempo real con memoria de sesión.
  - *Integrado en Scene Graph y Verse:* al ser un componente de Scene Graph (`persona_component`), puedes conectar la conversación con reglas reales de la isla (abrir puertas, otorgar objetos o evaluar condiciones en Verse).
  - *Sin claves de terceros, pero experimental:* incluye moderación y síntesis gestionadas por Epic, pero mientras esté marcado como *Experimental* no podrás publicar la isla que lo use. Comprueba su estado en la documentación de Epic antes de diseñar tu juego alrededor.
  - *Con DBV Unreal AI:* gracias a `verse_api_search`, la IA ya puede consultar las firmas reales de `persona_component` presentes en los *digests* de tu versión instalada de UEFN sin inventar métodos.
  - *Recursos para profundizar:* #link("https://dev.epicgames.com/documentation/fortnite/llm-conversations-in-unreal-editor-for-fortnite")[Documentación oficial de Epic: LLM Conversations en UEFN] · #link("https://www.youtube.com/watch?v=z-f0yJtqXs8")[Videotutorial práctico sobre Persona Device en YouTube].
]

#prompt(titulo: "Ejemplo rápido en UEFN")[
  Crea en `Content/zz_zona_bienvenida.verse` un componente de Scene Graph que imprima en LogVerse «ZZTEST jugador detectado» cuando un jugador entre en su volumen de colisión, compílalo con BuildAll hasta que no haya errores y colócalo en la isla.
]

#guia-formador(titulo: "Cuánto tiempo dedicar a UEFN")[
  - Pregunta a mano alzada cuántos asistentes trabajan con *UEFN / Fortnite Creative*. Si son pocos, dedica 5 minutos a enseñar el diagrama del bucle `BuildAll`, las 4 recetas de Scene Graph y el paralelismo entre *Convai* (UE 5.8/5.9) y *Persona Device / `persona_component`* (UEFN).
  - Si el grupo tiene interés fuerte en UEFN, recuerda que *no deben estar abiertos Unreal Engine y UEFN a la vez en el puerto 8000* sin cambiar uno de los dos puertos.
]
