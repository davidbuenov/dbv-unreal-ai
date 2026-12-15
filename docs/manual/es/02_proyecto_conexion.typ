// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 2: Proyecto, diagnóstico y conexión
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(2, "Vista Proyecto: diagnóstico y preparación del editor", nivel: "Básico", vistas: ("Proyecto",), version-ue: "UE 5.8.4+ / 5.9")

#objetivo[
  Conectar tu proyecto de Unreal Engine a DBV Unreal AI mediante el diagnóstico automático y el asistente reversible «Preparar proyecto…», elegir entre la variante Python y la variante C++, y guardar versiones para poder volver atrás.
]

== Qué hace falta para que Unreal Engine hable con la IA

Unreal Engine trae desde la 5.8 un servidor *MCP HTTP* integrado (`127.0.0.1:8000/mcp`), pero un proyecto nuevo no tiene activados todos los plugins de herramientas que hacen falta. En lugar de editar ficheros `.uproject` e `.ini` a mano, la vista #boton("⌂ Proyecto") diagnostica todo automáticamente.

#captura("07-proyecto-diagnostico.png", [Vista Proyecto: el editor abierto y, debajo, el diagnóstico del proyecto seleccionado.])

Cuando seleccionas un proyecto (detectado entre los editores abiertos, en *Proyectos recientes* o con #boton("Elegir proyecto…"), que admite `.uproject` y `.uefnproject`), la aplicación comprueba punto por punto:

+ *Instalación de Unreal Engine 5.8 o posterior:* localiza el motor aunque el `.uproject` use un GUID o un nombre registrado. Si tu motor está en una carpeta personalizada, pulsa #boton("Elegir la carpeta de Unreal…") y selecciona la carpeta que contiene `Engine`.
+ *Plugins del motor activados:* `ModelContextProtocol`, `ToolsetRegistry`, `PythonScriptPlugin`, `EditorToolset`, `AutomationTestToolset` y `SlateInspectorToolset` (en la 5.9, también los toolsets nativos de Epic).
+ *Arranque automático del servidor MCP:* en la 5.8 configura el editor para que el servidor arranque solo al abrir Unreal. En la 5.9 final ya viene activado de fábrica.
+ *Toolset de DBV Unreal AI:* instala nuestro plugin `DBVUnrealAI` (versión 0.9.0 del toolset), que aporta validación estática de Python, referencia de API del motor, importación de GLB, sastre de MetaHumans, Caja Negra y animaciones.

== Preparar un proyecto en 1 clic (y cómo revertirlo)

+ *Cierra el editor de Unreal Engine* si el proyecto está abierto (la aplicación te avisará y no tocará archivos mientras el editor los tenga bloqueados).
+ En la vista *Proyecto*, elige la *Variante del toolset*:
  - *Python (sin compilar):* ideal para empezar en segundos; funciona en cualquier proyecto de Blueprints o C++.
  - *C++ (proyectos con código o Blueprints con binarios precompilados):* añade `DBVUnrealAICpp`, necesario para *Fab en la 5.8.4* y para nuestro renderizador propio de *Gaussian Splats (World Labs)* por GPU. *La app incluye las DLL ya compiladas* para la 5.8 y la 5.9.0 final, junto a su código fuente, así que *no necesitas Visual Studio*, ni siquiera en proyectos de solo Blueprints.
+ Pulsa #boton("Preparar proyecto…"). Se abrirá un modal con el *diff exacto* de cada fichero que se creará o modificará.
+ Pulsa #boton("Aplicar cambios"). Antes de escribir una sola línea, la aplicación guarda una copia de seguridad automática.
+ Pulsa #boton("Abrir en Unreal") y, cuando cargue el editor, pulsa #boton("Conectar"). La píldora superior cambiará a verde indicando el proyecto, la versión de UE y el puerto MCP (por ejemplo, `MiJuego · UE 5.9 · :8000`) y el número de toolsets disponibles (más de 280 herramientas en un proyecto preparado).

#consejo[
  *100 % reversible:* si alguna vez quieres dejar el proyecto exactamente como estaba antes de prepararlo, cierra Unreal y pulsa #boton("Revertir la última preparación"). Los ficheros de *Memoria del proyecto* (`dbv-unreal-ai/`) nunca se borran al revertir.
]

#atencion[
  *Después de actualizar la aplicación,* el diagnóstico puede pedirte #boton("Preparar proyecto…") otra vez: la versión nueva trae un toolset más reciente. *Si tu proyecto viene de la 5.9 Preview,* actualiza el motor a la 5.9 final y vuelve a prepararlo; la app desactiva el plugin `ConsoleToolset`, que la final ya no incluye y que impedía compilar los proyectos con C++.
]

== Guardar versiones del proyecto

#nuevo

Una IA puede cambiar muchas cosas en poco tiempo, y no todo se puede deshacer desde el editor. Por eso la vista *Proyecto* dice si usas Lore, Git, Perforce u otro sistema de control de versiones, y avisa si no tienes ninguno.

#captura("11-control-versiones.png", [Tarjeta «Control de versiones» de un proyecto con Git: rama, último commit y ficheros pendientes.], ancho: 80%)

#tabla(
  (1.2fr, 4fr),
  [*Sistema*], [*Qué puedes hacer desde la aplicación*],
  [*Git*], [#boton("Crear punto de guardado") hace un commit en tu rama con los ficheros que te enseña antes. Se queda en tu equipo: no se sube. Guarda primero en el editor, porque solo entra lo que ya está en disco.],
  [*Lore* (UEFN)], [Es el control de versiones de Epic y viene con UEFN. #boton("Activar Lore") crea el repositorio y #boton("Guardar versión en Lore") sube una versión nueva a los servidores de Epic. Hace falta tener el proyecto abierto en UEFN y conectado. También puedes pedírselo a la IA: «guarda una versión». Nunca lo hace por su cuenta.],
  [*Perforce y otros*], [La aplicación los detecta y te remite al menú *Revision Control* del editor.],
)

Antes de que un agente empiece a trabajar, si hay cambios pendientes o el proyecto no tiene control de versiones, la aplicación te propone guardar una versión. Sale una vez por proyecto cada vez que abres la app y se puede desactivar.

=== Si Lore deja de guardar versiones
La copia local de Lore se puede dañar, y entonces UEFN no guarda ninguna versión más. La vista *Proyecto* lo detecta: guarda todo en UEFN, ciérralo y pulsa #boton("Reparar Lore"). No cambia ningún fichero del proyecto y antes guarda una copia de la carpeta de Lore. Si después UEFN te propone sincronizar o restaurar, *no lo aceptes*: cambiaría tus ficheros.

== Varias versiones del motor, puertos y otros avisos

#tabla(
  (1.5fr, 3.8fr),
  [*Situación*], [*Cómo la resuelve DBV Unreal AI*],
  [Abrir un proyecto 5.8 en UE 5.9], [La app compara la versión del `.uproject` con la del editor abierto y lanza una alerta clara antes de que guardes y conviertas el proyecto de forma irreversible.],
  [Varios editores abiertos a la vez], [Soporta múltiples instancias simultáneas en puertos contiguos (`8000`, `8001`, `8002`…). Si un puerto estaba ocupado al arrancar, la vista Proyecto te ofrece #boton("Preparar con el puerto 8001") automáticamente.],
  [Aviso «Un agente vería el editor dos veces»], [Ocurre si existe un `.mcp.json` en la carpeta del proyecto (creado por Unreal o el asistente *Set Up AI Coding* de Convai) apuntando directo a `/mcp`. Borra esa entrada para que todas las llamadas pasen por las validaciones y permisos de DBV Unreal AI.],
  [Empaquetar para Android / Meta Quest], [Los plugins `DBVUnrealAI` y `DBVUnrealAICpp` están aislados como `Editor` (`TargetAllowList: ["Editor"]`), así que nunca interfieren al empaquetar juegos standalone o APKs.],
  [Pedir soporte técnico], [Pulsa #boton("Copiar diagnóstico"): copia versión, SO, instalaciones de Unreal y editores abiertos *sin incluir claves, nombres de usuario ni prompts*.],
)

#actividad("Prepara y conecta tu primer proyecto")[
  + Crea un proyecto vacío o de tercera persona en Unreal Engine 5.9 (o 5.8.4) y ciérralo.
  + Selecciónalo en la vista *Proyecto* de DBV Unreal AI, elige la variante *C++* (con binarios incluidos) y pulsa #boton("Preparar proyecto…").
  + Revisa el *diff* que te muestra la app y pulsa #boton("Aplicar cambios").
  + Abre el proyecto con #boton("Abrir en Unreal") y comprueba que la píldora superior se pone en verde mostrando el puerto `:8000`.
]

#evidencia[
  La vista *Proyecto* muestra todos los checks en verde («El proyecto está preparado») y el botón indica *Conectado: N toolsets disponibles*.
]

#guia-formador(titulo: "El tropiezo más habitual: proyectos abiertos y versiones")[
  - *Recuerda en voz alta:* «Primero cerrad Unreal, luego pulsad *Preparar proyecto*, luego volved a abrirlo». Siempre hay quien intenta preparar con el editor abierto.
  - *Si alguien tiene Unreal en un disco secundario* (ej. `D:\Epic\UE_5.8`) y la app no lo detecta por registro, enséñales el botón #boton("Elegir la carpeta de Unreal…"): deben seleccionar la carpeta padre que contiene `Engine/`.
  - *Cuidado con mezclar 5.8 y 5.9 en tu demostración:* nunca abras tu proyecto de producción 5.8 con la 5.9 delante del público; ten proyectos separados y con puertos MCP distintos (`8000` y `8001`).
]
