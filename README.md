<p align="center"><img src="src/assets/logo.png" alt="Unreal Dev Community Málaga" width="128" height="128"></p>

# DBV Unreal AI

**🇪🇸 Español · [🇬🇧 English](./README.en.md)**

[![Sitio Web](https://img.shields.io/badge/Sitio_Web-davidbuenov.github.io%2Fdbv--unreal--ai-0969da?style=flat&logo=googlechrome&logoColor=white)](https://davidbuenov.github.io/dbv-unreal-ai/)
[![Releases v0.10.0](https://img.shields.io/badge/Releases-v0.10.0-2ea44f?style=flat&logo=github&logoColor=white)](https://github.com/davidbuenov/dbv-unreal-ai/releases)
[![Microsoft Store](https://img.shields.io/badge/Microsoft_Store-9N5LS7ZKGTH5-0078D7?style=flat&logo=windows&logoColor=white)](https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=es-ES&gl=ES)
[![status](https://img.shields.io/badge/status-estable_%7C_v0.10.0-brightgreen?style=flat)](https://github.com/davidbuenov/dbv-unreal-ai/releases/tag/v0.10.0)
[![License MIT](https://img.shields.io/badge/License-MIT-green.svg?style=flat)](./LICENSE)
[![Windows](https://img.shields.io/badge/Windows-10_%2F_11_(Microsoft_Store)-0078D7?style=flat&logo=windows&logoColor=white)](https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=es-ES&gl=ES)
[![macOS](https://img.shields.io/badge/macOS-Universal_(.dmg)-000000?style=flat&logo=apple&logoColor=white)](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)
[![Linux](https://img.shields.io/badge/Linux-AppImage_%7C_.deb-E95420?style=flat&logo=linux&logoColor=white)](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)
[![Rust](https://img.shields.io/badge/Rust-1.80+-b7410e?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-FFC131?style=flat&logo=tauri&logoColor=black)](https://v2.tauri.app)
[![Unreal Engine](https://img.shields.io/badge/Unreal_Engine-5.8+-0E1128?style=flat&logo=unrealengine&logoColor=white)](https://www.unrealengine.com)
[![World Labs](https://img.shields.io/badge/World_Labs-Marble_3DGS-1A1A1A?style=flat&logoColor=white)](https://www.worldlabs.ai)
[![Tripo 3D](https://img.shields.io/badge/Tripo_3D-v3.1_AI-6366F1?style=flat&logoColor=white)](https://www.tripo3d.ai)
[![Python](https://img.shields.io/badge/Python-3.11+-3776AB?style=flat&logo=python&logoColor=white)](https://www.python.org)
[![Three.js](https://img.shields.io/badge/Three.js-Visor_3D-000000?style=flat&logo=threedotjs&logoColor=white)](https://threejs.org)
[![framework](https://img.shields.io/badge/framework-dbv--specs--ops-24292e?style=flat&logo=github&logoColor=white)](https://github.com/davidbuenov/dbv-specs-ops)

> Copiloto de IA nativo para Unreal Engine 5.9 y 5.8.4, y para UEFN con Verse: conecta cualquier IA (local o en la nube) a tu proyecto abierto, lo prepara si hace falta y genera assets con Tripo y World Labs, y animaciones a partir de texto con Kimodo, directamente en el editor.
>
> 🌐 **Sitio web oficial:** https://davidbuenov.github.io/dbv-unreal-ai/

## 📑 Índice

- [Descárgalo e instálalo](#install)
  - [Microsoft Store (Windows)](#install-msstore)
  - [macOS](#install-macos)
  - [Linux](#install-linux)
  - [Próximamente: Homebrew y Uptodown](#install-soon)
- [Sobre el proyecto](#about)
- [Aplicaciones compatibles y ecosistema](#ecosystem)
- [Estado](#status)
- [Cómo funciona](#how)
- [Animaciones a partir de texto (Kimodo)](#animations)
- [Accesibilidad](#accessibility)
- [Requisitos](#requirements)
- [Para desarrolladores](#usage)
- [Usarlo desde otros agentes (MCP)](#mcp)
- [Qué IA usar](./docs/IA.md)
- [📘 Manual de usuario (PDF)](https://davidbuenov.github.io/dbv-unreal-ai/manual/DBV-Unreal-AI-Manual-ES.pdf)
- [Tests](#tests)
- [Estructura del proyecto](#structure)
- [Changelog](#changelog)
- [Agradecimientos](#thanks)
- [Apoyar el proyecto](#support)
- [Licencia](#license)

---

<a name="install"></a>

## 🚀 Descárgalo e instálalo

**No necesitas Rust, Node.js ni ninguna herramienta de programación.** En **Windows** se instala desde la **[Microsoft Store](#install-msstore)**. Para **macOS** (Intel y Apple Silicon) y **Linux**, descarga el instalador desde la **[última Release de GitHub](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)**.

Solo necesitas **Unreal Engine 5.9** (o 5.8.4) para trabajar con un proyecto y, si quieres conversar, una IA (local, con clave de API o tu suscripción): la guía [`docs/IA.md`](./docs/IA.md) explica cada opción. Las claves de [Tripo](https://www.tripo3d.ai) y [World Labs](https://platform.worldlabs.ai) son opcionales y solo hacen falta para generar modelos y mundos 3D.

> **Actualizaciones:** en Windows las gestiona la Microsoft Store; una versión nueva puede tardar unos días en aparecer allí, mientras Microsoft la revisa. En macOS y Linux la app no se actualiza sola: descarga e instala la versión nueva desde Releases. La biblioteca, las conexiones y las claves se conservan.

<a name="install-msstore"></a>
<a name="install-windows"></a>

### 🪟 Windows (Microsoft Store)

Instala **DBV Unreal AI** (Windows 10 y 11, 64 bits) de forma gratuita desde la Microsoft Store, con paquete firmado oficialmente por Microsoft, sin advertencias de SmartScreen y con actualizaciones automáticas:

<p align="center">
  <a href="https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=es-ES&gl=ES" target="_blank">
    <img src="https://get.microsoft.com/images/es-es%20dark.svg" alt="Descarga e instalación gratuitas en Windows | Microsoft Store" height="56">
  </a>
</p>

- 🇪🇸 **Español:** [DBV Unreal AI: descarga e instalación gratuitas en Windows | Microsoft Store](https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=es-ES&gl=ES)
- 🇬🇧 **English:** [dbv-unreal-ai - Free download and install on Windows | Microsoft Store](https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=en-EN&gl=EN)

<a name="install-macos"></a>

### 🍎 macOS

**[⬇️ Descarga `DBV.Unreal.AI_x.y.z_universal.dmg` desde Releases](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)** — un único binario universal para Intel y Apple Silicon. Ábrelo y arrastra **DBV Unreal AI** a **Aplicaciones**.

No está firmado ni notarizado (requiere el Apple Developer Program, de pago), así que macOS lo bloquea la primera vez («no se puede abrir porque su desarrollador no puede verificarse»). Para abrirlo:

- Clic derecho (o `Ctrl` + clic) sobre **DBV Unreal AI** en Aplicaciones → **Abrir** → confirma en el diálogo. Solo hace falta la primera vez.
- O, desde la Terminal: `xattr -cr "/Applications/DBV Unreal AI.app"` antes de abrirlo.

El fichero `DBV.Unreal.AI_universal.app.tar.gz` de la Release es la misma app comprimida; para instalar basta con el `.dmg`.

<a name="install-linux"></a>

### 🐧 Linux

**[⬇️ Descarga desde Releases](https://github.com/davidbuenov/dbv-unreal-ai/releases/latest)** el paquete de tu distribución (x86_64):

- **`.deb` (Debian, Ubuntu, Linux Mint y derivadas):** `sudo apt install ./DBV.Unreal.AI_x.y.z_amd64.deb` (o doble clic desde el gestor de archivos). Instala también las dependencias que falten, como WebKitGTK.
- **`.rpm` (Fedora, openSUSE, RHEL y derivadas):** `sudo dnf install ./DBV.Unreal.AI-x.y.z-1.x86_64.rpm` (en openSUSE, `sudo zypper install`).
- **`.AppImage` (cualquier distribución):** dale permisos de ejecución (`chmod +x DBV.Unreal.AI_x.y.z_amd64.AppImage`) y ejecútalo. Es portátil, no necesita instalación.

<a name="install-soon"></a>

### 🔜 Próximamente

Estos canales aún no están disponibles; llegarán en una próxima versión. Mientras tanto, usa la Microsoft Store (Windows) o los instaladores de Releases (macOS y Linux).

- **🍺 Homebrew (macOS):** `brew install --cask` desde un tap propio que se actualice solo con cada Release.
- **🟢 Uptodown:** descarga directa de la última versión para macOS.

---

<a name="about"></a>

## 📌 Sobre el proyecto

**DBV Unreal AI** (`dbv-unreal-ai`) es una aplicación de escritorio nativa (Windows, macOS y Linux) que conversa contigo y actúa sobre el proyecto de Unreal Engine 5.9 o 5.8.4 que tengas abierto. Usa la IA que prefieras —un modelo local (Ollama, LM Studio), una API en la nube o tu suscripción de Claude Code, Codex o Copilot (Gemini CLI, con acceso de pago)— y la conecta con el editor a través de su servidor MCP integrado. Si el proyecto aún no está preparado, la aplicación lo prepara por ti. Genera modelos 3D con Tripo y mundos fotorrealistas con World Labs Marble, los guarda en una biblioteca local y los lleva al editor con un clic.

**Construido con:** Rust, Tauri v2, HTML/CSS/JavaScript sin bundler, Unreal Engine 5.9 y 5.8.4 (MCP + Python + C++).

---

<a name="ecosystem"></a>

## 🔗 Aplicaciones compatibles y ecosistema conectado

**DBV Unreal AI** actúa como puente nativo y centro de control entre tu entorno de desarrollo y los principales estándares de generación espacial y modelado 3D por IA:

| Icono | Aplicación / Plataforma | Tipo de Conexión en DBV Unreal AI | Capacidades integradas |
| :---: | :--- | :--- | :--- |
| <a href="https://www.unrealengine.com"><img src="docs/assets/unreal-engine.svg" width="40" height="40" alt="Unreal Engine 5.9"></a> | **[Unreal Engine 5.9 y 5.8.4](https://www.unrealengine.com)** | **Nativa (Local)**<br>MCP HTTP en puerto 8000+ & Python/C++ | • Conexión bidireccional y auto-diagnóstico del editor en tiempo real.<br>• Validación estática de Python con diff y aprobación previa obligatoria.<br>• Componente nativo C++ libre `UDbvGaussianSplatComponent` para 3DGS.<br>• Soporte multi-instancia y reversión de transacciones por turno en 1 clic. |
| <a href="https://www.worldlabs.ai"><img src="docs/assets/world-labs.svg" width="40" height="40" alt="World Labs"></a> | **[World Labs (Marble)](https://www.worldlabs.ai)** | **API Cloud / Llavero seguro**<br>Key en almacén de credenciales del SO | • Generación de mundos fotorrealistas persistentes con modelos `marble-1.1`.<br>• Descarga de Gaussian Splats (`.spz`) y mallas físicas con colisión (`.glb`).<br>• Inspección previa en visor 3D local con Three.js.<br>• Botón «Enviar a Unreal» para colocación instantánea sincronizada. |
| <a href="https://www.tripo3d.ai"><img src="docs/assets/tripo3d.svg" width="40" height="40" alt="Tripo3D"></a> | **[Tripo3D](https://www.tripo3d.ai)** | **API Cloud / Llavero seguro**<br>Superficie completa de 18 operaciones | • Generación de mallas 3D desde descripciones de texto o imágenes.<br>• Saldo visible de créditos y optimización poligonal inteligente.<br>• Auto-rigging esquelético y aplicación de clips de animación dinámicos.<br>• Importación directa como Static Mesh, Skeletal Mesh y Animation Sequence. |

---

<a name="status"></a>

## 🚧 Estado

**v0.10.0** (2026-12-17). **Prepara la publicación de tu isla de UEFN con la IA** (REQ-146..REQ-160):

- **«Preparar publicación»:** con la isla abierta en UEFN, la app revisa Verse, las API experimentales, la memoria, el tamaño, los assets y los cambios sin guardar, y dice qué bloquea y cómo arreglarlo. Solo lee, y nunca dice que la isla esté lista: eso lo deciden el *Publishing Report* y Epic.
- **Rendimiento de verdad:** una prueba guiada con el Spatial Profiler enseña los tirones que UEFN esconde, con su zona del mapa, y deja el profiler como estaba.
- **Ficha e imágenes:** la IA redacta la ficha en español e inglés, y la app recorta tus capturas al tamaño exacto del Creator Portal sin estirarlas.
- **Al día con UEFN 44.10:** «Enséñamelo» encuadra en UEFN el actor que más memoria ocupa, y la revisión entiende el tamaño *Staged*.
- **Escribe a la IA mientras trabaja** y ve en todo momento qué hace.
- **Control de versiones:** Lore, Git o Perforce; guarda una versión desde la app y repara Lore si se daña.
- **[Manual de usuario en PDF](https://davidbuenov.github.io/dbv-unreal-ai/manual/DBV-Unreal-AI-Manual-ES.pdf).**
- **El toolset sigue en la 0.9.0:** no hace falta «Preparar» de nuevo.

**v0.9.0** (2026-12-13). **Al día con UE 5.9 final, UEFN 44 y el nuevo Epic Games Launcher** (REQ-138..REQ-145):

- **UEFN y tus proyectos vuelven a aparecer** con el Launcher nuevo, y puedes elegir a mano la carpeta de UEFN o el proyecto.
- **UEFN 44:** la IA escribe y compila Verse en la 43 y en la 44, aunque Epic haya cambiado el nombre de las herramientas.
- **UE 5.9 final como referencia:** plugin recompilado y app revisada en ella. «Preparar» arregla los proyectos que vienen de la Preview.
- **Temas y accesibilidad:** diez temas y uno a tu medida, con contraste comprobado y diálogos que se manejan con el teclado.
- **Agentes con permisos claros:** cada mensaje se envía en el modo que corresponde a tu nivel de autonomía.
- **Actualiza el toolset:** pasa a la versión 0.9.0; en los proyectos ya preparados, el diagnóstico propone «Preparar» de nuevo.

**v0.8.0** (2026-11-30). **Animaciones a partir de texto con el Kimodo de Epic** (REQ-132..REQ-137):

- **Generar desde una frase en la UE 5.9:** pide a la IA «haz que Manny camine y salude». Escribe el texto para Kimodo en inglés, lo lanza en segundo plano, hornea la animación con su root motion y la guarda en la Biblioteca como FBX con sus metadatos. El ciclo dura unos 10 segundos.
- **Usarla en la 5.8.4 o en la 5.9:** «Enviar a Unreal» o la IA la importan sobre un esqueleto que ya exista, elegido por sus huesos, y la llevan a otro personaje (también a un MetaHuman) con el IK Retargeter del motor.
- **Kimodo en la vista Proyecto:** estado de los plugins y del token (sin su valor), la guía «Cómo configurar Kimodo» y «Preparar con Kimodo». En la 5.8.4 la app no deja generar y explica cómo hacerlo en la 5.9 e importarlo.
- **Pestaña «Animaciones» en la Biblioteca**, con el texto enviado y «Copiar texto» para repetirla o variarla.
- **Actualiza el toolset:** pasa a la versión 0.8.0; en los proyectos ya preparados, el diagnóstico propone «Preparar» de nuevo.

**v0.7.0** (2026-11-20). **UEFN y Verse** (REQ-122..REQ-131):

- **UEFN en la vista Proyecto:** la app encuentra UEFN, su versión real (aunque el Launcher vaya por detrás tras un parche) y tus proyectos `.uefnproject`, con el que tiene abierto el editor primero. Con UEFN cerrado, «Abrir UEFN» lo arranca a través del Epic Games Launcher. La app **nunca lee la línea de comandos de UEFN**, que lleva tu código de acceso de Epic.
- **Diagnóstico y conexión:** 7 comprobaciones solo de UEFN (instalado, abierto, proyecto, Python opcional, servidor MCP, herramientas y skill de Verse), cada una con su solución, y «Conectar con UEFN». Detecta el puerto 8000 ocupado aunque UEFN diga «Running».
- **La IA sabe Verse con cualquier modelo:** prompt propio de Verse con *Scene Graph* primero, `verse_reference` (la skill de Verse de Epic, que se descarga de GitHub y no se incluye) y `verse_api_search`, que busca la API real de tu versión en los digests del proyecto y nunca inventa firmas.
- **Editar y compilar Verse en bucle:** la IA propone cambios en los `.verse` de `Content/`; con UEFN abierto se escriben por el propio UEFN y la app compila con `BuildAll`. Cada error vuelve a la IA como `fichero:línea · código · mensaje`, hasta 5 intentos y con tu aprobación en cada uno. «Compila» solo se dice si `BuildAll` no da errores.
- **Probar en una sesión de UEFN:** arrancar la sesión, enviar los cambios, empezar y parar la partida y leer la salida de Verse con fichero y línea.
- **Recetas de UEFN y UEFNKit:** cuatro recetas con *Scene Graph* (zona de puntuación, jugadores que entran tarde, temporizador, traer un `.glb` de la Biblioteca) y la tarjeta «Proyecto UEFN» para hacer una copia de pruebas, instalar un ejemplo de Epic o exportar para compartir. UEFNKit se descarga fijado a una versión revisada y se comprueba su `sha256` antes de ejecutarlo.
- **Corregido: «Preparar» copia siempre el código del plugin C++.** Con la instalación de la Microsoft Store, el proyecto se quedaba sin `Source/` del plugin `DBVUnrealAICpp`; ahora va junto a las DLL.

**v0.6.2** (2026-11-15). Arreglo urgente de la v0.6.1:

- **Claude Code y Codex vuelven a arrancar con Node.js en su carpeta por defecto:** con Node en `C:\Program Files\nodejs`, la v0.6.1 fallaba al conectar con «"C:\Program" no se reconoce como un comando interno o externo». Si te pasó, basta con actualizar.
- **Si tu agente (Claude Desktop, Cursor…) no encuentra la app tras actualizar,** copia otra vez el bloque de Ajustes: ver [Usarlo desde otros agentes](#mcp).

**v0.6.1** (2026-11-15). Lo nuevo:

- **Fab en Unreal Engine 5.8.4 (REQ-101..REQ-108, REQ-117):** pides «quiero un coche» y la conversación enseña cada producto con su **miniatura, vendedor y enlace a fab.com** antes de instalarlo. También desde la nueva **vista Fab** de la barra lateral, con pestañas Catálogo y Mi biblioteca. Usa la sesión de Fab que ya tienes en el editor: pulsa el botón **Fab** del Content Browser.
- **Solo lo que puedes instalar:** lo **gratuito o lo que ya tienes**, porque nada se compra desde la app, y solo lo **compatible con tu versión del editor**, comprobado en el código y no solo en el prompt. Los `glb`, `gltf` y `fbx` se importan en `/Game/Fab/<Título>/` y, si llegan por piezas, en un Blueprint que las junta. Los packs de Unreal se descargan como lo hace Epic. Los **Quixel Megascans**, ahora gratis, se instalan en calidad media sin elegir zip. Lo instalado queda como **referencia en la Biblioteca**.
- **Para equipos sin nuestras herramientas (REQ-118..REQ-121):** la app **encuentra el motor** aunque el proyecto diga un GUID o un nombre registrado, deja **elegir su carpeta** si no lo encuentra, trae el **plugin C++ ya compilado** para la 5.8 y la 5.9 (Fab y splats sin Visual Studio, también en proyectos de solo Blueprints) y explica cada paso de la vista Proyecto con su solución, con un **«Copiar diagnóstico»** sin claves ni tu nombre de usuario.

**v0.6.0** (2026-11-14). Lo nuevo:

- **Unreal Engine 5.8.4 y 5.9 con la misma app y el mismo plugin (REQ-109..REQ-112, REQ-116):** la app detecta la versión del editor conectado, avisa si abres un proyecto con otro motor, prepara cada uno a su manera y la IA usa las herramientas nativas de la 5.9 (Blueprints, PIE, captura, consola, rendimiento…);
- **Lo del asistente de la 5.9, desde la app (REQ-113..REQ-115):** agentes **Cursor** y **OpenCode**; **niveles de autonomía** (de *Preguntar todo* a *Total*; gastar créditos siempre pregunta); **aviso** con parpadeo y sonido cuando la IA espera tu aprobación; las **herramientas de Unreal Canvas** (splats, recortes, anotaciones, render y vídeo); las **instrucciones del MCP del editor** y la **Knowledge Base**;
- **Splats sin espejo y renderizador a elegir (REQ-18, REQ-114):** los mundos de World Labs se veían volteados de izquierda a derecha con nuestro renderizador; ya no. En 5.9 puedes cargarlos con el plugin GaussianSplat de Epic (Ajustes › Biblioteca); por defecto, el nuestro, que no pide activar nada.;
- **Correcciones:** «os error 17» al conectar una IA en la versión de la Microsoft Store; los mundos enviados desde la ventana no se colocaban a su escala; la lista de toolsets de 5.9 se recortaba y mostraba toolsets que no existían.

**v0.5.1** (2026-11-12). Lo nuevo:

- **Vestidos con tela de verdad (REQ-87..REQ-89):** «Enviar a Unreal» o `unreal_dress_metahuman` con un vestido de Tripo lo ajustan al cuerpo del MetaHuman (talle ceñido, mangas en los brazos, sin tapas del modelo), lo orientan por la silueta y montan la tela con Chaos Cloth: el talle sigue al cuerpo y la falda se mueve suelta. La validación mide la holgura de verdad y da `ok` solo si nada atraviesa la piel. Si un vestido sale girado, la IA puede reintentar con `flip_orientation`;
- **Guardar en la Biblioteca una prenda ya ajustada (REQ-100)** y volver a ponérsela a otro personaje de la misma complexión sin reajustarla;
- **El «sastre» para camisetas y pantalones (REQ-98):** deforma la prenda de Tripo sobre el cuerpo conservando su malla, sus UV y su material;
- **Correcciones del pipeline de vestir:** faldas y vestidos no se podían equipar, un fallo podía borrar prendas anteriores y algunos fallos devolvían éxito. Las faldas aún se montan sin ajuste.

**v0.5.0** (2026-11-10). Lo nuevo:

- **Caja negra: depurar lo que ocurre mientras juegas (REQ-91..REQ-97):** el botón **⏺ Caja negra** junto a «Probar en Play» graba el juego **sin tocar el proyecto** (tu personaje, la cámara, objetos concretos, variables de Blueprint, FPS y eventos como pausa o modo de movimiento), te deja **marcar momentos con una tecla dentro del juego (F10)** y, al terminar, la IA analiza con datos y te responde en «lo que notaste / lo que dicen los datos / conclusión». Antes de fiarse, `gaps` comprueba si la propia medición es fiable (FPS bajos, tirones, tramos sin medir). Un panel de grabación con «Marcar momento» y «Terminar», diez herramientas `session_*` también para agentes por MCP y 50 sesiones seguidas comprobadas sin nada enganchado. Mientras graba quita «Usar menos CPU en segundo plano» para que el editor no se frene al perder el foco. Guía en [`docs/IA.md`](./docs/IA.md);
- **Vestir un MetaHuman desde la app (REQ-83..REQ-89):** una herramienta determinista en vez de código inventado, elegir a quién se viste, cinco tipos de prenda (`top`, `pants`, `skirt`, `dress`, `shoes`), copia segura del personaje, piel limpia, tela con Chaos Cloth para faldas y vestidos y validación con capturas. **Las camisetas y pantalones ceñidos son experimentales** (la carcasa mide bien pero no siempre se ve bien); faldas, vestidos y prendas holgadas funcionan mejor;
- **`unreal_playtest` ya arranca Play en UE 5.8.2 (REQ-82):** mandaba un argumento que el motor rechaza; ahora también recoge el log;
- **Seguridad:** el nombre de una sesión de la caja negra no puede salirse de su carpeta, y un plan no puede pedir grabar sin fin.

**Se queda para la v0.5.1:** el visor VR con marca desde el mando, aislar un sistema para probar y comparar dos grabaciones, el informe de memoria gráfica y el ajuste de la tecla de marca en Ajustes.

**v0.4.1** (2026-11-07). Saldo de ElevenLabs en vivo, controles avanzados de audio local con presets para videojuegos y prompt negativo, plugins aislados como «solo Editor» para empaquetar juegos para Android y Meta Quest, y resiliencia del adaptador de Claude Code en Windows.

**v0.4.0** (2026-11-04). Efectos de sonido (SFX) con un microservicio local (Stable Audio Open), ElevenLabs y Freesound, importación de audio a Unreal, «📷 Capturar viewport» para que la IA vea el editor, copyright personalizable y autodetección del puerto MCP.

**v0.3.1** (2026-11-03). Lo nuevo:

- **Cada conversación con un agente, aislada (REQ-67):** crear, cambiar o borrar una conversación abre una sesión limpia del agente, así que una conversación nueva ya no arrastra el contexto de otra ni gasta su cuota. El modelo que ves seleccionado es el que se usa de verdad (antes un agente podía caer en el de su configuración global) y el contador de tokens es de cada conversación;
- **Pegar y soltar imágenes (REQ-68):** `Ctrl+V` con una captura, o arrastrar imágenes y documentos de texto a la conversación; salen con su miniatura y la IA las ve (si el modelo tiene visión) y puede usarlas con Tripo;
- **La IA también edita los `.md` (REQ-22):** el `README.md` y demás `.md` de la raíz del proyecto de Unreal y la documentación de `dbv-unreal-ai/docs/` y `docs/` (también manuales en Typst), con el mismo diff que revisas antes de escribir;
- **Cabecera estándar de DBV (REQ-69):** todos los ficheros de la app y del plugin C++ la llevan, y la IA la pone en los ficheros nuevos que cree en tu proyecto;
- **Los mundos de World Labs no se pierden (REQ-70):** si cierras la app con un mundo a medias, se reanuda y se descarga al volver a abrirla.

**v0.3.0** (2026-11-01). Lo nuevo:

- **Gaussian Splatting por GPU, propio y sin plugins de terceros (REQ-61..REQ-63):** splats de 10 millones con color según el ángulo (armónicos esféricos), sin parpadeo en Play y a unos 70 fps;
- **Mundos de World Labs caminables (REQ-18):** a escala métrica, con el suelo en Z = 0, la colisión alineada y el `PlayerStart` sobre el terreno;
- **La IA edita y compila el código del proyecto (REQ-22):** propone cambios en `Source/`, `Content/Python/` y `Config/*.ini` como diffs que revisas; al aceptarlos compila con Live Coding o, si cambian cabeceras, te pide cerrar el editor, compila con UnrealBuildTool y lo reabre; los errores vuelven a la IA;
- **Chino simplificado (REQ-64):** interfaz, ayuda y conversación en 中文, además de español e inglés;
- **Guías de Unreal sin red (REQ-25):** con una copia local de las guías (Ajustes → Conocimiento), la IA busca en ellas sin conexión y cita la URL de cada fragmento;
- **Recetas guiadas (REQ-23):** «📋 Recetas» en la conversación: nivel de prueba, personaje de Tripo con animaciones, caminar por un mundo de World Labs y MetaHuman con Convai; la IA las hace paso a paso y al final comprueba el resultado en el editor; los agentes las ven como Agent Skills;
- **«Mejorar con IA» en Generar (REQ-66):** convierte una idea corta («ciudad bonita») en un prompt elaborado para Tripo o World Labs, sin gastar créditos hasta que pulses Generar; y cada pestaña lleva el logo de su servicio (REQ-65);
- **Menos permisos y mucho menos contexto con los agentes (REQ-12, REQ-51):** las consultas no piden aprobación y las respuestas de las herramientas pesan menos de la mitad;
- **Convai y zonas del nivel (REQ-55..REQ-59):** personajes que hablan con voz preparados desde la conversación, y lugares con nombre en el nivel para que la IA sepa dónde poner las cosas;
- **World Labs con su propia cuenta (REQ-18):** su clave, su tope de créditos y su saldo, también para los agentes (`worldlabs_balance`).

**v0.2.3** (2026-10-29). La conexión a IAs y su guía pasan a ser las mismas de todas las apps DBV ([`dbv-tauri-starter`](https://github.com/davidbuenov/dbv-tauri-starter), donde se probaron agente por agente):

- **Todos los agentes por suscripción funcionan (REQ-49):** Google Antigravity con su servidor oficial `agy_acp_server` e inicio de sesión con tu cuenta de Google, Codex con el adaptador actual (adiós al «Internal error»), GitHub Copilot distinguiendo su CLI del lanzador de VS Code, y Claude Code;
- **Guía de IAs completa dentro de la app (REQ-48):** en `F1` → *Guía de IAs* y desde «Conectar una IA», sin conexión y con botón *Copiar* para cada orden de instalación; es la misma que [`docs/IA.md`](./docs/IA.md).

<p align="center"><img src="docs/assets/demoseleccionIA.gif" alt="Conectar una IA en DBV Unreal AI: detección, agentes por suscripción y elección de modelo y razonamiento" width="820"></p>

**v0.2.1** (2026-10-28). Versión menor centrada en usabilidad, claridad de conexión a IAs, ayuda integrada y preparación para tiendas:

- **Clasificación clara en «Conectar una IA» (REQ-43):** tres categorías semánticas jerarquizadas (IAs Locales 100% offline, IAs por Suscripción mediante agentes CLI e IAs en la nube con API key) con distintivos de estado dinámicos en vivo (`✓ Activa` / `✓ Conectada`);
- **Soporte oficial de Google Antigravity CLI (REQ-44):** integración de `agy` para suscripciones Pro, Plus y Google One / Gemini Advanced sin claves de API;
- **Centro de Ayuda integrado (REQ-46):** acceso rápido desde la cabecera (?) o con el atajo global **`F1`**, con guías de Unreal Engine 5.8, tabla comparativa de IAs y atajos;
- **Modal «Acerca de» renovado (REQ-45):** ficha técnica de entorno, enlaces de proyecto y telemetría de plataforma con el diseño refinado de DBV Typst Editor;
- **Empaquetado para Microsoft Store:** configuración MSIX completa con `@choochmeque/tauri-windows-bundle` y verificación de assets anti-placeholder;
- **Generación de mundos fotorrealistas con World Labs Marble (REQ-18):** generación desde texto o imagen (`marble-1.1`), cálculo de créditos, descarga automática de splats gaussianos `.spz`, mallas físicas `.glb` y metadatos de escala a la biblioteca;
- **Componente nativo C++ de 3D Gaussian Splatting (REQ-41, REQ-42):** módulo `DBVUnrealAICpp` con `UDbvGaussianSplatComponent` y colocación sincronizada de splats `.spz` y mallas en el nivel mediante «Enviar a Unreal»;
- **Deshacer turno con un clic (REQ-40):** botón «↩️ Deshacer este turno» en la conversación que revierte en bloque las transacciones en Unreal Engine vía Slate post-tick callback;
- **Múltiples instancias de Unreal (REQ-07):** detección y gestión de editores concurrentes en puertos contiguos (8000, 8001…) con verificación de identidad y selector dinámico;
- **Selector y acoplamiento interactivo de personajes en animaciones (REQ-16, REQ-31):** el visor 3D enlaza en tiempo real los tracks de animación del clip seleccionado al rig de cualquier personaje de la biblioteca;
- **Memoria persistente y planificación interactiva (REQ-34..REQ-37):** gestión de `dbv-unreal-ai/memory.md` y `task.md` con comprobación de criterios de «hecho» en el editor y vista interactiva Plan;
- **Captura visual del viewport (REQ-13):** `unreal_capture_viewport` para modelos multimodales con rejilla en metros y etiquetado;
- **Tripo verificado en vivo (REQ-15, REQ-16):** modelos, rigs y animaciones comprobados contra la API real de Tripo y colocados en el editor como Skeletal Mesh y Animation Sequence;
- conexión con el editor por MCP, diagnóstico y preparación del proyecto con diff y «Revertir»;
- conversación con IA local, en la nube o agentes de suscripción, con aprobación explícita de modificaciones y validación previa de Python;
- servidor MCP propio (`dbv-unreal-ai --mcp`) para usar todas las herramientas desde agentes externos.

Hoja de ruta en [`SPECIFICATIONS.md`](./dbv-specs-ops/docs/SPECIFICATIONS.md).

---

<a name="how"></a>

## 🧭 Cómo funciona

1. **Proyecto.** La app detecta los editores de Unreal abiertos y se conecta sola al servidor MCP del editor (`127.0.0.1:8000/mcp`). Si al proyecto le falta algo, el diagnóstico lo dice punto por punto.
2. **Preparar.** «Preparar proyecto…» enseña el diff de cada fichero antes de tocarlo y guarda una copia de seguridad: activa los plugins `ModelContextProtocol`, `ToolsetRegistry`, `PythonScriptPlugin`, `EditorToolset`, `AutomationTestToolset` y `SlateInspectorToolset`, enciende el arranque automático del servidor MCP e instala el **toolset de DBV Unreal AI** (un plugin de solo contenido en Python: no hay que compilar). Con el editor cerrado; al abrirlo de nuevo, queda conectado.
3. **Conversación.** La IA descubre las herramientas del editor (más de 280 en un proyecto preparado), consulta la escena y actúa. Las consultas se ejecutan solas; lo que modifica el proyecto aparece en una tarjeta con el detalle completo y espera tu «Permitir». El Python se valida antes contra la API real de tu versión del motor: si usa algo que no existe o está obsoleto, la IA lo corrige sin molestarte. Todo queda en el registro de acciones (exportable a Markdown).
4. **Generar.** Describe un objeto o elige una imagen de referencia, pide de 1 a 4 variantes y acepta el coste: la tarjeta da el total según la tabla de precios de Tripo y enseña exactamente lo que se envía. Cada trabajo tiene su consola y su progreso; el modelo se descarga a la biblioteca.
5. **Biblioteca.** Cada asset dice qué es y de cuál sale. Un modelo se puede **riggear**, un rig se puede **animar** (hasta 5 animaciones de una vez) y todo se ve en 3D. «Enviar a Unreal» lo importa en `/Game/DBV/Generated` con su material y textura y lo coloca delante de la cámara, en la carpeta `DBV/Generated` del Outliner; un personaje llega como Skeletal Mesh moviéndose. Puedes importar tus propios modelos y elegir dónde vive la biblioteca.

---

<a name="animations"></a>

## 🎬 Animaciones a partir de texto (Kimodo)

Pide «que Manny camine hacia delante y salude» y la IA genera la animación con el **Kimodo de Epic**, que viene como plugin experimental en **Unreal Engine 5.9**. La animación se guarda en la Biblioteca como FBX y se usa en cualquier proyecto **5.8.4 o 5.9**: en la 5.8.4 no se genera, se importa. La app elige el esqueleto que encaja y, si hace falta, la lleva a otro personaje (por ejemplo, de Manny a un MetaHuman) con el IK Retargeter del motor.

**Generar en la 5.9 y usar en la 5.8.4** (lo recomendado si tu proyecto es de la 5.8.4):

1. Abre un proyecto de la **5.9** preparado con Kimodo y pide la animación a la IA (o hazla en Sequencer).
2. La app la guarda sola en la **Biblioteca**, pestaña «Animaciones», como FBX con sus datos (texto, semilla, esqueleto, frames…).
3. Abre tu proyecto de la **5.8.4** y pulsa **«Enviar a Unreal»** en esa animación, o pide a la IA que la importe. Si ningún esqueleto encaja, la app la lleva a tu personaje con el IK Retargeter.

En la 5.8.4 la app no deja generar: si la IA lo intenta por otro camino, la llamada no llega al editor y la IA te explica estos pasos.

**Cómo configurar Kimodo** (una sola vez; la vista Proyecto te guía y comprueba cada paso):

1. **Pide acceso a Llama 3.** Con tu sesión iniciada en huggingface.co, abre [Meta-Llama-3-8B-Instruct](https://huggingface.co/meta-llama/Meta-Llama-3-8B-Instruct), rellena el formulario de la licencia de Meta y envíalo. Abre también [Kimodo-SOMA-RP-v1.1](https://huggingface.co/nvidia/Kimodo-SOMA-RP-v1.1) y acepta la licencia de NVIDIA si la pide. La solicitud queda como **PENDING** en [tus solicitudes](https://huggingface.co/settings/gated-repos) hasta que Meta la aprueba, lo que puede tardar de minutos a horas.
2. **Crea un token** de tipo **Read** en [Hugging Face → Tokens](https://huggingface.co/settings/tokens). Si es *Fine-grained*, marca «Read access to contents of all public gated repos you can access».
3. **Dáselo a Kimodo:** *Edit → Editor Preferences → Plugins → Kimodo → Hugging Face Token*. Si ya hiciste `huggingface-cli login` con la misma cuenta, puedes dejarlo vacío. **La app nunca te pide el token ni lo guarda.**
4. **La primera vez tarda:** se descargan unos 17,5 GB del codificador de texto. En la prueba fueron unos 13 minutos. Después, cada animación tarda unos 10 s y el modelo usa poco más de 1 GB de memoria de vídeo (RTX 4070 Ti de 12 GB).

Licencias de los pesos: [NVIDIA Open Model License](https://www.nvidia.com/en-us/agreements/enterprise-software/nvidia-open-model-license/) y la de Meta Llama 3. Los descarga el plugin de Epic con tu cuenta; la app no los incluye ni los redistribuye.

---

<a name="accessibility"></a>

## ♿ Accesibilidad

Revisamos la app y la web con las pautas WCAG 2.2, nivel AA, como referencia:

- **Contraste:** los 10 temas incluidos, entre ellos uno de alto contraste, mantienen al menos 4,5:1 en textos, avisos y botones. Un test lo comprueba en cada cambio.
- **Teclado:** el foco siempre se ve, y los diálogos lo recogen al abrirse y lo devuelven al cerrarse.
- **Lectores de pantalla:** los botones de icono tienen nombre y las respuestas de la IA se anuncian.
- **Menos movimiento:** se respeta el ajuste del sistema que reduce las animaciones.

La revisión de la v0.10.0 pasó axe-core sin fallos, también en la vista nueva «Preparar publicación», pero un auditor automático no lo detecta todo. Si algo te dificulta el uso, [cuéntanoslo](https://github.com/davidbuenov/dbv-unreal-ai/issues).

<a name="requirements"></a>

## 🧰 Requisitos

- **Unreal Engine 5.9** (la versión de referencia) o **5.8.4**, que sigue siendo compatible pero ya no recibe novedades. Instalado con el Epic Games Launcher o compilado.
- Opcional, para generar animaciones a partir de texto: la **5.9** con los plugins Kimodo y AnimGenOffline de Epic y un token de lectura de [Hugging Face](https://huggingface.co) con acceso a Llama 3 (ver «Cómo configurar Kimodo»).
- Opcional: **UEFN** (Unreal Editor for Fortnite) en Windows, con su servidor MCP activado en *Edit → Editor Preferences → Agentic Workflows → Model Context Protocol*.
- Para desarrollar (no hace falta para usar los instaladores de [Releases](#install)): [Rust](https://rustup.rs) (stable), Node.js 20+ y las dependencias de sistema de Tauri v2 (WebView2 en Windows, WebKitGTK en Linux). Python 3.10+ para los tests del toolset.
- Opcional: una IA (Ollama/LM Studio, una clave de API o un agente de suscripción) y una clave de API de [Tripo](https://www.tripo3d.ai) para generar modelos. Las claves se guardan en el almacén de credenciales del sistema, nunca en ficheros.

---

<a name="usage"></a>

## 🧑‍💻 Para desarrolladores

Para ejecutar la app desde el código fuente (si solo quieres usarla, mejor el [instalador](#install)):

```bash
npm install
npm run tauri dev
```

Instaladores (en `src-tauri/target/release/bundle/`):

```bash
npm run tauri build
```

Al subir un tag `vX.Y.Z`, GitHub Actions compila macOS (universal) y Linux y los adjunta a una Release en borrador, que se publica a mano. El paquete de Windows se genera en local con `npm run tauri:windows:build` y se envía a la Microsoft Store.

---

¿Qué IA conectar (local, con clave de API o tu suscripción) y qué necesitas para cada una? Lo explica la guía [`docs/IA.md`](./docs/IA.md).

Para todo lo demás, el **[manual de usuario (PDF)](https://davidbuenov.github.io/dbv-unreal-ai/manual/DBV-Unreal-AI-Manual-ES.pdf)**; sus fuentes están en [`docs/manual/`](./docs/manual/README.md).

---

<a name="mcp"></a>

## 🔌 Usarlo desde otros agentes (MCP)

El propio ejecutable es un servidor MCP por stdio (sin puerto de red). En Claude Code, Cursor o Gemini CLI:

```json
{
  "mcpServers": {
    "dbv-unreal-ai": { "command": "<ruta>/dbv-unreal-ai", "args": ["--mcp", "--port", "8000"] }
  }
}
```

La vista **Ajustes** te da este bloque con la ruta exacta. Ofrece el puente al editor (con la validación del Python), la biblioteca (listar, importar, renombrar, «Enviar a Unreal») y **toda la API de Tripo**: `generate_3d_model`, `image_to_3d_model`, `rig_model`, `animate_model`, `tripo_run` (cualquier otra operación), `tripo_operations` (catálogo con precios), `tripo_balance` y `generation_jobs`. Lo que cuesta créditos exige `confirm_cost: true` tras decirle el precio al usuario; los trabajos corren en segundo plano y la app enseña su progreso.

**Si el agente deja de encontrar la app después de actualizarla** (por ejemplo, Claude Desktop dice que el ejecutable no existe), su configuración guarda la ruta de la instalación anterior. La app no escribe la configuración de otros programas: copia otra vez el bloque de **Ajustes** y sustituye el antiguo.

---

<a name="tests"></a>

## 🧪 Tests

```bash
npm run test:all     # Rust + Vitest + toolset Python + linter
npm run test:e2e     # interfaz en Edge headless (el motor de WebView2), con el backend simulado
```

Contra un editor real abierto (solo lectura): `DBV_UNREAL_MCP_PORT=8000 cargo test --manifest-path src-tauri/Cargo.toml --lib -- --ignored en_vivo`.

---

<a name="structure"></a>

## 📂 Estructura del proyecto

```text
/
├── src/                     # Interfaz (HTML/CSS/JS sin bundler)
│   ├── app/                 #   vistas: Proyecto, Generar, Biblioteca, Ajustes, registro
│   ├── unreal/              #   herramientas de Unreal para la IA, permisos, tarjeta de aprobación, envío
│   ├── generation/          #   herramientas de generación y biblioteca para la IA
│   └── ai/                  #   asistente de IA de tres niveles (de dbv-tauri-starter)
├── src-tauri/src/           # Backend en Rust
│   ├── unreal/              #   descubrimiento, cliente MCP del editor, preparación
│   ├── generation/          #   cliente de Tripo v3 y trabajos de generación
│   ├── library/             #   biblioteca local de assets
│   ├── mcp_server.rs        #   servidor MCP propio (--mcp)
│   └── ai/                  #   proveedores, ACP, llavero del sistema
├── unreal-plugin/           # Toolset que se instala en el proyecto (Python; plantilla C++)
├── tests/                   # Vitest, tests del toolset en Python y respuestas reales del editor
├── scripts/e2e/             # Banco de interfaz
└── dbv-specs-ops/           # Especificaciones, arquitectura, task.md y memory.md
```

---

<a name="changelog"></a>

## 📋 Changelog

Ver [CHANGELOG.md](./CHANGELOG.md).

Las notas de cada versión están en dos ficheros, [`dbv-specs-ops/releases/vX.Y.Z.md`](./dbv-specs-ops/releases/) (español) y `vX.Y.Z.en.md` (inglés), y la Release de GitHub las lleva las dos.

---

<a name="thanks"></a>

## 🙏 Agradecimientos

- **Victor Osuna**, por las pruebas: probó la v0.6.1 nada más salir en la Microsoft Store y detectó los dos problemas que resuelve la v0.6.2.
- **Rafael Rodríguez Camero**, por su aportación a la v0.9.0: propuso poder elegir a mano la carpeta de Fortnite/UEFN o el `.uefnproject` cuando la app no los encuentra.
- **Epic Games**, por la [skill de Verse](https://github.com/magnusenebakk-epic/verse-skill) de Magnus Enebakk y por [UEFNKit](https://github.com/magnusenebakk-epic/UEFNKit): la app los descarga de sus repositorios y no los incluye.
- **Epic Games**, por Kimodo y el plugin AnimGenOffline de la UE 5.9, que la app usa desde el propio editor para generar animaciones a partir de texto.

---

<a name="support"></a>

## ☕ ¿Te ha ahorrado horas de trabajo?

Esta aplicación es y seguirá siendo **100 % gratuita y de código abierto**. Si te ha resultado útil, ayudas muchísimo dejando una **⭐ estrella en GitHub** o compartiéndola con alguien a quien le venga bien.

Y si sientes que has encontrado el copiloto de IA de tu vida para Unreal Engine, te está ahorrando muchas horas de trabajo, estás deseando agradecérselo al programador… y no puedes evitar pulsarlo 😄:

[![Donar con PayPal](https://img.shields.io/badge/Donar-PayPal-00457C?style=flat&logo=paypal&logoColor=white)](https://www.paypal.com/donate?hosted_button_id=J5DXQN5VCBTVE)

---

<a name="license"></a>

## 📄 Licencia

MIT — ver [LICENSE](./LICENSE).

Copyright (c) 2026 David Bueno Vallejo y David Bueno Carmona

---

> 🛠️ Construido con **[dbv-specs-ops](https://github.com/davidbuenov/dbv-specs-ops)** — el framework SDD para desarrollo asistido por IA.
> Creado por [David Bueno Vallejo](https://github.com/davidbuenov) — libre y gratuito.
