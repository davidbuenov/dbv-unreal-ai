// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 0: Bienvenida y mapa de la aplicación
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(0, "Bienvenida y mapa de la aplicación", nivel: "Básico", version-ue: "UE 5.9 / 5.8.4 / UEFN")

#objetivo[
  Comprender qué problema resuelve *DBV Unreal AI*, cómo se integra con Unreal Engine y UEFN sin sustituir tu criterio técnico, y en qué tema del manual está cada cosa.
]

== Qué es DBV Unreal AI

*DBV Unreal AI* es una aplicación de escritorio nativa (Windows, macOS y Linux), gratuita y de código abierto (licencia MIT), construida con Rust y Tauri v2. Su misión es actuar como *copiloto y centro de control* entre cualquier inteligencia artificial que ya utilices y tu editor de *Unreal Engine 5.9, 5.8.4 o UEFN*. La 5.9 es la versión de referencia; la 5.8.4 sigue siendo compatible, pero ya no recibe novedades.

En lugar de copiar y pegar código a ciegas desde un navegador —donde el modelo no ve tu escena, inventa métodos obsoletos de la API de Unreal o desconoce los assets de tu proyecto—, DBV Unreal AI conecta la IA directamente con el servidor *MCP (Model Context Protocol)* del editor, valida el código Python antes de ejecutarlo y te pide aprobación explícita antes de cada modificación o gasto de créditos.

#figura("arquitectura_mcp.svg", [Arquitectura general de DBV Unreal AI: cualquier IA se conecta, a través de las comprobaciones de la app, al editor de Unreal Engine, UEFN y servicios generativos.])

== Cómo usar este manual

- *Si empiezas de cero,* lee los temas 1 a 4 en orden: instalar, conectar el proyecto, conectar una IA y trabajar con ella. Con eso ya puedes usar la aplicación.
- *Si buscas algo concreto,* ve directamente a su tema; cada uno se entiende por separado. Las cajas *Pruébalo* son ejercicios cortos y opcionales.
- *Si algo falla,* la tabla de problemas frecuentes está en el tema 12 y el glosario, en el 13.

El manual describe la *v0.9.0*. Las funciones marcadas con #nuevo están terminadas en el código, pero llegan con la versión siguiente: si no las ves en tu aplicación, es por eso. Las capturas de la aplicación se han hecho con proyectos de ejemplo; las de la Biblioteca y el visor 3D son de una versión anterior, con menos pestañas.

== Principios de diseño: tú siempre tienes el mando

Antes de tocar un solo botón, conviene tener claros cuatro principios que rigen toda la aplicación:

+ *Ninguna modificación sin tu permiso:* las consultas de solo lectura se ejecutan sin molestarte, pero cualquier cambio en el nivel, en tus Blueprints o en el código pasa por una tarjeta de aprobación revisable y un botón #boton("↩️ Deshacer este turno").
+ *Ningún gasto oculto:* toda generación en servicios de pago por créditos (Tripo 3D o World Labs) muestra su coste estimado antes de lanzarse, pide confirmación en todos los niveles de autonomía y respeta un tope por sesión configurable en Ajustes.
+ *Agnosticismo de IA:* puedes usar un modelo 100 % local y gratuito (Ollama, LM Studio, llama.cpp), tu suscripción actual mediante agentes CLI (Claude Code, Antigravity, Codex, Copilot, Gemini, Cursor, OpenCode) o claves de API en la nube.
+ *Sin cajas negras mágicas:* todas las acciones quedan registradas en el panel de registro (exportable a Markdown), los cambios de preparación muestran su *diff* y crean copia de seguridad reversible, y tus claves jamás se guardan en texto plano (viven en el almacén seguro del sistema operativo).

== Mapa de las siete vistas de la aplicación

La barra lateral izquierda organiza todo el flujo de trabajo en siete secciones estables:

#tabla(
  (1.3fr, 3.2fr, 1.3fr),
  [*Vista*], [*Para qué sirve*], [*Tema del manual*],
  [#boton("⌂ Proyecto")], [Detectar editores abiertos (Unreal y UEFN), ver el diagnóstico paso a paso, preparar proyectos, guardar versiones y configurar Kimodo y Convai.], [Temas 2, 8 y 10],
  [#boton("✦ Conversación")], [Hablar con la IA, elegir nivel de autonomía, aprobar cambios, lanzar Recetas, capturar el viewport, grabar Caja negra y deshacer turnos.], [Temas 3, 4 y 9],
  [#boton("☑ Plan")], [Pedir a la IA planes por tareas con verificación en el editor y gestionar la *Memoria del proyecto* (`memory.md` y `task.md`).], [Tema 9],
  [#boton("◆ Generar")], [Crear modelos 3D (texto o imagen con Tripo), mundos fotorrealistas (World Labs Marble) y efectos de sonido (Local, ElevenLabs, Freesound).], [Tema 6],
  [#boton("◈ Fab")], [Buscar e instalar assets gratuitos o de tu biblioteca de Fab y Quixel Megascans filtrados por compatibilidad con tu versión del motor.], [Tema 5],
  [#boton("▦ Biblioteca")], [Gestionar todos tus modelos, rigs, animaciones, mundos 3DGS y sonidos entre proyectos, inspeccionarlos en 3D y enviarlos a Unreal en 1 clic.], [Temas 5, 6 y 8],
  [#boton("⚙ Ajustes")], [Configurar IAs, claves en llavero, topes de créditos, personajes de Convai, guías offline, renderizador de splats y servidor `--mcp` externo, temas y colores.], [Temas 3 y 12],
)

Para publicar una isla de Fortnite hecha con UEFN, ve al tema 11.
