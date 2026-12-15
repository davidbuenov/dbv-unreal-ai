// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 12: MCP externo, Ajustes y soporte
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(12, "Usar DBV Unreal AI por MCP externo, Ajustes y solución de problemas", nivel: "Intermedio", vistas: ("Ajustes",), version-ue: "MCP stdio")

#objetivo[
  Conectar herramientas externas (Claude Desktop, Claude Code, Cursor, Gemini CLI…) al servidor MCP propio de DBV Unreal AI, dominar todas las pestañas de Ajustes y resolver en segundos los problemas más habituales.
]

== Servidor MCP propio (`--mcp`): lleva DBV Unreal AI a tu agente favorito

¿Prefieres trabajar desde *Claude Code*, *Cursor*, *Claude Desktop* o *Gemini CLI* en tu terminal o IDE habitual, pero quieres conservar la validación de Python, la Biblioteca compartida, Tripo, World Labs, Fab, Kimodo y la Caja Negra?

El propio ejecutable de DBV Unreal AI es un *servidor MCP por stdio* (sin abrir puertos de red extra). Ve a #menu("Ajustes", "Agentes (MCP)") para copiar el bloque JSON con la ruta exacta de tu instalación (si la instalaste desde la Microsoft Store, resuelve automáticamente el alias `%LOCALAPPDATA%\Microsoft\WindowsApps\dbv-unreal-ai.exe` para evitar errores de permisos de `WindowsApps`):

```json
{
  "mcpServers": {
    "dbv-unreal-ai": {
      "command": "<ruta-a-tu-ejecutable>/dbv-unreal-ai",
      "args": ["--mcp", "--port", "8000"]
    }
  }
}
```

#captura("12-ajustes-mcp.png", [Ajustes → Agentes (MCP): el bloque listo para copiar, con la ruta de tu instalación.], ancho: 84%)

#atencion[
  *Tras actualizar la aplicación:* si un agente externo (como Claude Desktop) dice que no encuentra el binario, abre #menu("Ajustes", "Agentes (MCP)") y vuelve a copiar el bloque actualizado. La app nunca modifica la configuración de programas de terceros por su cuenta.
]

== Mapa completo de la vista Ajustes

#tabla(
  (1.5fr, 3.8fr),
  [*Pestaña de Ajustes*], [*Qué puedes configurar*],
  [*Inteligencia artificial*], [Abrir «Conectar una IA…», gestionar conexiones locales, agentes ACP y claves API en llavero.],
  [*Proyecto*], [Titular de *Copyright* que la IA pondrá en la cabecera estándar de los nuevos ficheros de tu proyecto (manteniendo la atribución MIT de DBV Unreal AI y `dbv-specs-ops`).],
  [*Tripo*], [Clave de API en llavero del SO y *tope de créditos por sesión* (`0` = sin tope).],
  [*World Labs*], [Clave de API de `platform.worldlabs.ai` y *tope de créditos independiente* por sesión.],
  [*Audio*], [Claves de API de *ElevenLabs SFX* y token de *Freesound*.],
  [*Convai*], [Registro de personajes del Playground (nombre, *Character ID* y notas) y acceso rápido a la guía.],
  [*Biblioteca*], [Cambiar la carpeta física de la biblioteca (con migración opcional) y elegir *Renderizador de Gaussian Splats* (DBV Unreal AI recomendado vs. plugin `GaussianSplat` de Epic en UE 5.9).],
  [*Conocimiento*], [Apuntar a una carpeta local de guías offline de Unreal 5.8 (`index_guides.json` + `guides/*.md` generadas con `dbv-mcp-server`) para consultas sin red con citas de URL.],
  [*Apariencia*], [Temas y colores: los diez temas, el personalizado y los tres botones rápidos (Tema 1).],
  [*Agentes (MCP)*], [Bloque JSON listo para copiar en clientes MCP externos.],
  [*Diagnóstico*], [Botón #boton("Copiar diagnóstico") seguro (sin claves ni prompts) para abrir incidencias en GitHub.],
)

== Atajos de teclado globales

#tabla(
  (1.7fr, 3.6fr),
  [*Atajo*], [*Acción*],
  [#kbd("F1")], [Abrir el Centro de Ayuda integrado (incluye Guía de IAs offline).],
  [#kbd("Ctrl+Mayús+I") / #kbd("Cmd+Shift+I")], [Ir a la Conversación.],
  [#kbd("Ctrl+V") (en Conversación)], [Pegar una captura de pantalla del portapapeles como imagen adjunta.],
  [#kbd("F10") (dentro de Play)], [Marcar un momento exacto durante una grabación de Caja Negra.],
  [#kbd("Esc")], [Cerrar cualquier ventana modal activa.],
  [#kbd("Intro") / #kbd("Mayús+Intro")], [Enviar el mensaje / saltar de línea en la Conversación.],
  [#kbd("@") (en Conversación)], [Mencionar un fichero del proyecto.],
  [#kbd("Ctrl") y #kbd("+") o #kbd("−")], [Agrandar o reducir toda la ventana. #nuevo],
)

== Guía rápida de resolución de problemas frecuentes

#tabla(
  (1.8fr, 1.6fr, 2.2fr),
  [*Síntoma*], [*Causa probable*], [*Solución inmediata*],
  [La app dice «El servidor MCP no responde»], [Editor abierto antes de preparar o puerto ocupado por otro editor], [Cierra Unreal, pulsa *Preparar proyecto* (o cambia al puerto `8001`) y vuelve a abrir Unreal.],
  [Fab dice «Sin sesión de Fab»], [El plugin de Epic aún no inició sesión EOS en este arranque], [Pulsa una vez el botón *Fab* del Content Browser dentro de Unreal Engine.],
  [IA local (`llama.cpp`) no escribe nada pero gasta tokens], [Modelo razonador escribiendo en `reasoning_content` o proveedor puesto en «Ollama»], [Usa proveedor *Compatible con OpenAI* (`/v1`) y arranca con `--reasoning-budget 0`.],
  [Claude Code o Codex fallan al conectar], [Falta Node.js en el `PATH` o no iniciaste sesión antes], [Instala Node.js, abre `claude` o `codex` una vez en terminal para iniciar sesión y reconecta.],
  [GitHub Copilot figura como «no instalado»], [Solo tienes el lanzador `copilot` de VS Code], [Instala la CLI real (`winget install GitHub.Copilot`), inicia sesión en terminal y reabre *Conectar una IA*.],
  [Antigravity dice «sin su servidor ACP»], [Solo tienes la CLI `agy` sin `agy_acp_server`], [Descarga `agy-acp-server` (ver #kbd("F1") → *Guía de IAs*) y descomprímelo en `%LOCALAPPDATA%\agy\acp-server`.],
  [Aviso «Un agente vería el editor dos veces»], [Existe un `.mcp.json` en la carpeta del proyecto apuntando directo a `/mcp`], [Abre ese fichero y elimina la entrada que termina en `/mcp` para no duplicar herramientas.],
  [Kimodo no genera, o tarda mucho la primera vez], [Solicitud de Llama 3 en `PENDING`, falta el token o descarga inicial de 17,5 GB], [Mira la tarjeta de Kimodo en la vista *Proyecto*: dice qué falta. La primera vez, espera a que termine la descarga (Tema 8).],
  [UEFN no aparece en la vista Proyecto], [Está en una carpeta que la app no encuentra], [Pulsa *Elegir la carpeta de UEFN…* y selecciona la de Fortnite. Para un proyecto suelto, *Elegir proyecto…*.],
  [La IA no consigue hacer nada en UEFN], [Hay un diálogo de UEFN abierto, o UEFN acaba de compilar], [Cierra la ventana de UEFN y repite la petición.],
  [«Lore no puede guardar versiones»], [Su copia local está dañada], [Guarda todo, cierra UEFN y pulsa *Reparar Lore* (Tema 2).],
  [Un agente se detiene con un error de su servicio], [Servicio saturado, límite de uso o corte de conexión], [Espera un poco y pulsa *Continuar*, o elige otro modelo.],
  [Audio local muestra «no disponible (puerto 8765)»], [`dbv-audio-service` no está iniciado o falta aceptar licencia en Hugging Face], [Arranca `.\run.bat` / `./start.sh` en `dbv-audio-service` tras aceptar `stabilityai/stable-audio-open-1.0` y pulsar *Comprobar servicio local*.],
)

#guia-formador(titulo: "Hoja de rescate")[
  Imprime o ten abierta en una segunda pestaña la tabla anterior de *Resolución de problemas frecuentes*: cubre la mayoría de las dudas de un taller. Si algo no se resuelve en un minuto, pide a esa persona que pulse #boton("Copiar diagnóstico") en *Ajustes* para revisarlo en el descanso o abrir una *issue* en GitHub.
]
