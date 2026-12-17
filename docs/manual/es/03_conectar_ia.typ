// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 3: Conectar una IA
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(3, "Conectar tu Inteligencia Artificial", nivel: "Básico", vistas: ("Conversación", "Ajustes"), version-ue: "Local / ACP / Cloud")

#objetivo[
  Elegir la vía de IA que mejor encaja con tu equipo y presupuesto (local, suscripción o clave de API), conectarla sin errores habituales y saber cómo se protegen tus datos y credenciales.
]

== Tres formas de conectar una IA

El asistente de IA es opcional: sin configurar nada puedes usar Fab, la Biblioteca, el visor 3D y el diagnóstico de proyectos. Para conversar y actuar sobre Unreal Engine, abre #boton("Conectar una IA") desde la vista *Conversación* o desde #menu("Ajustes", "Inteligencia artificial"). Al abrir esa pantalla, la aplicación *detecta automáticamente* qué servidores locales y agentes CLI tienes instalados y los marca con `✓`.

#figura("tres_vias_ia.svg", [Las tres vías: IA local, suscripción mediante un agente y API en la nube.])

#atencion[
  *Una suscripción no es una clave de API.* Pagar Claude Pro, ChatGPT Plus o Gemini Advanced no incluye una clave de API (se facturan aparte). Si tienes suscripción, usa la segunda vía: *IAs por Suscripción (Agentes CLI)*.
]

== Vía 1 · IA local (privacidad total, coste 0 €)

Ideal para aprender, trabajar sin conexión o proteger proyectos confidenciales. Nada sale de tu ordenador.

#atencion[
  *No recomendamos los modelos locales pequeños para trabajo real.* Un modelo como `qwen3:8b` sirve para consultas, recetas sencillas y Fab, pero no supera nuestras pruebas escribiendo Verse y se queda corto en tareas largas, en C++ y al preparar la publicación de una isla. Para eso, usa un agente por suscripción o un modelo en la nube. Además, con Unreal o una partida de UEFN abiertos la tarjeta gráfica suele estar llena, y el modelo local tarda minutos en cargar o no llega a hacerlo.
]

=== Ollama (puerto `11434`) — la opción más sencilla
+ Instala Ollama desde #link("https://ollama.com/download")[ollama.com/download].
+ Abre una terminal y descarga un modelo con buen soporte de herramientas (ej. `qwen3:8b` si tienes ≥ 8 GB de VRAM, o `qwen2.5:3b` en portátiles modestos):
```bash
ollama pull qwen3:8b
ollama list
```
3. En DBV Unreal AI abre #boton("Conectar una IA"), localiza *Ollama* (`✓`), pulsa #boton("Usar"), elige tu modelo, pulsa #boton("Probar conexión") y #boton("Guardar"). La app habla con Ollama por su API nativa (`/api/chat`) y ajusta automáticamente la ventana de contexto para evitar recortes silenciosos.

=== LM Studio (puerto `1234`) y servidores propios (`llama.cpp`, `vLLM`, Jan)
- En *LM Studio*, descarga un modelo y arranca su servidor local (*Developer / Local Server*); la app lo detecta automáticamente.
- En *llama-server* (`llama.cpp`), añade la conexión eligiendo el proveedor *Servidor compatible con OpenAI (local o propio)* (nunca «Ollama»), con la dirección terminada en `/v1` (p. ej. `http://127.0.0.1:8080/v1`).

#consejo[
  *Tres trucos vitales para `llama.cpp`:* (1) el contexto real es tu flag `-c`, no `n_ctx_train`; (2) usa `-np 1` para no dividir el contexto entre slots; (3) si un modelo razonador devuelve respuestas vacías mientras consume tokens en `reasoning_content`, arráncalo con `--reasoning-budget 0`. Ejemplo:
  `llama-server -m modelo.gguf -c 32768 -np 1 --reasoning-budget 0 --port 8080`
]

== Vía 2 · Tu suscripción habitual (Agentes ACP)

Si ya pagas una suscripción de IA, DBV Unreal AI se conecta a su agente oficial mediante el estándar abierto *ACP (Agent Client Protocol)*. La aplicación *no ve ni guarda tu contraseña*: el inicio de sesión lo gestiona el propio agente.

#tabla(
  (1.4fr, 2.2fr, 2.0fr),
  [*Agente*], [*Requisitos previos*], [*Cómo lo lanza la app*],
  [*Claude Code*], [Claude Code + Node.js (`npx`)], [`npx -y @agentclientprotocol/claude-agent-acp`],
  [*Codex (OpenAI)*], [Codex + Node.js (`npx`)], [`npx -y @agentclientprotocol/codex-acp`],
  [*Google Antigravity*], [`agy` CLI + `agy_acp_server` (ver abajo)], [`agy_acp_server`],
  [*GitHub Copilot*], [Copilot CLI real (`winget install GitHub.Copilot`), *no* el lanzador de VS Code], [`copilot --acp`],
  [*Gemini CLI*], [Gemini CLI (acceso de pago / cuenta configurada)], [`gemini --acp`],
  [*Cursor / OpenCode*], [Binario CLI instalado en el `PATH`], [Adaptador ACP directo],
)

*Pasos rápidos para cualquier agente:*
+ Instala el agente en tu `PATH` y ábrelo *una vez en una terminal* para iniciar sesión.
+ Abre #boton("Conectar una IA") en DBV Unreal AI y pulsa #boton("Conectar") junto al agente detectado.
+ Pulsa el icono #boton("⚙️") junto al agente conectado para elegir el *modelo exacto* y el *nivel de razonamiento*.
+ Cada conversación nueva abre una sesión limpia y aislada del agente: no arrastra el contexto de otra ni gasta cuota de más.

Si el agente retira el modelo que tenías guardado, la aplicación lo marca como no disponible y te dice cuál se está usando.

=== Qué puede hacer un agente sin preguntarte
Cada mensaje se envía en el modo que corresponde a tu nivel de autonomía (Tema 4): uno que no edita en *Solo lectura* y uno que pide permiso en los demás. Si el agente no tiene un modo de solo lectura, el mensaje no se envía y se explica; si no tiene uno que pregunte, se avisa.

=== Nota sobre Google Antigravity (`agy_acp_server`)
La CLI `agy` necesita su servidor ACP oficial (`agy_acp_server`), que se descomprime en `%LOCALAPPDATA%\agy\acp-server` (Windows) o `~/.local/share/agy-acp-server` (macOS/Linux). La guía integrada (#kbd("F1") → *Guía de IAs*) incluye los enlaces exactos y el comando de PowerShell listo para copiar.

== Vía 3 · En la nube con clave de API

Compatible con *Anthropic (Claude)*, *OpenAI*, *Google AI Studio (Gemini)* y *OpenRouter*. Pulsa #boton("Añadir una IA en la nube (clave de API)…"), selecciona el proveedor, pega tu clave, pulsa #boton("Probar conexión"), elige modelo y guarda.

- *Seguridad:* las claves se almacenan exclusivamente en el *Administrador de credenciales de Windows*, *Llavero de macOS* o *Secret Service de Linux*, nunca en archivos de texto ni en `localStorage`.
- *Consentimiento:* la primera vez que vas a enviar contexto de un proyecto a un proveedor en la nube, la app te pide confirmación explícita.

#actividad("Conecta tu primera IA y verifica herramientas")[
  + Abre #boton("Conectar una IA") y conecta tu opción preferida (Ollama local, un agente por suscripción o una clave de API).
  + Ve a la vista *Conversación* y escribe una consulta de solo lectura para comprobar que el puente hacia Unreal responde:
  #prompt[
    ¿Qué actores hay ahora mismo en el nivel abierto y cuántas luces tiene la escena?
  ]
  3. Observa que la respuesta incluye al pie el resumen de consumo (`Herramientas: N llamadas · X KB (~Y tokens, aprox.)`).
]

#guia-formador(titulo: "Elegir IA con un grupo")[
  - *Expectativas realistas con modelos locales:* si alguien usa un modelo muy pequeño (`3B`), explica que responde muy bien para consultas, recetas simples y Fab (porque las reglas de seguridad viven en el código), pero para refactorizaciones complejas de C++ o Verse un agente con modelo grande (Claude/Gemini/Codex) marca una diferencia enorme.
  - *Error típico con Copilot:* mucha gente tiene el comando `copilot` de VS Code en el `PATH` y se sorprende de que aparezca como *no instalado*. Es solo un lanzador: hace falta `winget install GitHub.Copilot`.
  - *Si alguien no tiene ninguna IA instalada hoy:* puede crear una clave gratuita en Google AI Studio en 2 minutos, o trabajar en pareja con quien ya la tenga.
]
