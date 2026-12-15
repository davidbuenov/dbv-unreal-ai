// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 13: Referencia
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(13, "Referencia: peticiones de ejemplo, práctica y glosario", nivel: "Básico")

#objetivo[
  Tener a mano ejemplos de peticiones que funcionan, un pequeño proyecto opcional para practicar y el significado de cada término.
]

== Peticiones de ejemplo

Guarda estos ejemplos como punto de partida y adáptalos a tu proyecto:

#grid(
  columns: (1fr, 1fr),
  gutter: 10pt,
  prompt(titulo: "Explorar y auditar escena")[
    «Lista las luces y los StaticMesh del nivel abierto ordenados por carpeta del Outliner y dime si falta algún PlayerStart o NavMesh.»
  ],
  prompt(titulo: "Construir y ajustar nivel")[
    «Crea una zona de pruebas en DBV/Pruebas con 5 plataformas a distintas alturas, separa cada una 200 cm y comprueba el resultado con una captura del viewport.»
  ],
  prompt(titulo: "Buscar en Fab con filtro")[
    «Busca en Fab tres coches o bancos medievales gratuitos compatibles con mi versión de Unreal y muéstrame sus miniaturas antes de instalar.»
  ],
  prompt(titulo: "Animar con Kimodo (UE 5.9)")[
    «Genera con Kimodo una animación de 4 segundos donde Manny camine hacia delante, se detenga y haga un gesto de saludo con la mano derecha.»
  ],
  prompt(titulo: "Diagnosticar con Caja Negra")[
    «Cuando corro y giro rápido la cámara noto tirones. Propón un plan de Caja Negra para grabar mientras juego y analizar mis marcas de F10.»
  ],
  prompt(titulo: "Organizar Memoria y Plan")[
    «Activa la memoria del proyecto, guarda que todos los Blueprints nuevos van en /Game/DBV/Blueprints y propón un plan de 4 tareas para añadir un sistema de puertas.»
  ],
)

== Proyecto de práctica: tu primera escena con IA

#actividad("De un nivel vacío a una escena jugable")[
  Es opcional. Combina lo esencial de la aplicación en una escena pequeña:
  + *Base:* ejecuta la receta *Nivel de prueba*, o abre un escenario de World Labs desde la Biblioteca, y comprueba que el informe final sale en verde.
  + *Contenido:* pide a la IA que busque en *Fab* dos assets gratuitos, revísalos e instálalos.
  + *Ambiente:* ajusta la iluminación (atardecer, niebla suave o noche) y añade un sonido desde *Generar → Sonidos*.
  + *Revisión:* pulsa #boton("📷 Capturar viewport"), pide una crítica de la composición y guarda dos decisiones de estilo en la *Memoria del proyecto*.
  + *Prueba:* entra en *Play*, o graba una *Caja Negra* breve, y recorre la escena sin errores.
]

== Glosario rápido

#tabla(
  (1.5fr, 3.8fr),
  [*Término*], [*Qué significa en DBV Unreal AI*],
  [*MCP*], [*Model Context Protocol*: protocolo estándar mediante el cual la IA descubre y ejecuta herramientas en Unreal Engine (`127.0.0.1:8000/mcp`) o en clientes externos (`--mcp`).],
  [*ACP*], [*Agent Client Protocol*: protocolo abierto que permite conectar agentes por suscripción (Claude Code, Antigravity, Codex, Copilot, Gemini) sin exponer tus contraseñas.],
  [*Toolset*], [Conjunto de herramientas expuestas por el editor de Unreal Engine o por nuestro plugin `DBVUnrealAI` (más de 280 en un proyecto preparado).],
  [*Gaussian Splatting (3DGS)*], [Técnica de renderizado fotorrealista por nubes de elipsoides en GPU (`.spz`, `.ply`). DBV Unreal AI trae un componente C++ libre y abierto (`UDbvGaussianSplatComponent`).],
  [*Caja Negra*], [Sistema de grabación de telemetría en PIE sin modificar el proyecto para diagnosticar fallos en ejecución cruzando tus marcas #kbd("F10") con datos medidos.],
  [*Kimodo*], [Modelo abierto de texto a animación de NVIDIA integrado como plugin experimental en UE 5.9 que DBV Unreal AI orquesta para generar y exportar animaciones FBX.],
  [*Nivel de autonomía*], [Cuánto puede hacer la IA sin preguntarte, de *Preguntar todo* a *Total*.],
  [*Versión privada (UEFN)*], [Copia de tu isla subida a Epic que solo se juega con su código. Hace falta para el *Publishing Report* y para publicar.],
  [*Lore*], [Control de versiones de Epic, incluido en UEFN.],
  [*Scene Graph (UEFN)*], [Arquitectura moderna basada en entidades y componentes de UEFN y Verse que DBV Unreal AI prioriza frente a `creative_device`.],
)

== Participa, comparte y traduce este manual

*DBV Unreal AI* es y seguirá siendo *100 % gratuito y de código abierto (Licencia MIT)*. Si te ahorra horas de trabajo:

- Deja una estrella en #link("https://github.com/davidbuenov/dbv-unreal-ai")[github.com/davidbuenov/dbv-unreal-ai] y comparte tus escenas con la comunidad *Unreal Dev Community Málaga*.
- Visita la web oficial en #link("https://davidbuenov.github.io/dbv-unreal-ai/")[davidbuenov.github.io/dbv-unreal-ai] y la ficha de la #link("https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=es-ES&gl=ES")[Microsoft Store].
- Cuenta tus ideas y problemas en #link("https://github.com/davidbuenov/dbv-unreal-ai/issues")[Issues], con lo que copia #boton("Copiar diagnóstico").
- *Traduce el manual:* está escrito en Typst, en `docs/manual/`, y por ahora solo en español. Los estilos ya están preparados para inglés y chino; las aportaciones por *Pull Request* son bienvenidas.
