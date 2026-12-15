// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 1: Instalación y requisitos
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(1, "Instalación, requisitos y primer arranque", nivel: "Básico", version-ue: "Win / macOS / Linux")

#objetivo[
  Instalar DBV Unreal AI en tu sistema operativo sin herramientas de programación previas, comprobar los requisitos de Unreal Engine y familiarizarte con la barra superior y el Centro de Ayuda (#kbd("F1")).
]

== Requisitos del sistema

*No necesitas instalar Rust, Node.js ni compilar nada* para usar DBV Unreal AI (salvo que más adelante quieras conectar Claude Code o Codex por suscripción, que usan `npx`).

#tabla(
  (1.5fr, 3.8fr),
  [*Componente*], [*Requisito*],
  [Sistema operativo], [Windows 10/11 (64 bits), macOS (Intel y Apple Silicon, binario universal) o Linux x86\_64 (`.deb`, `.rpm`, `.AppImage`).],
  [Motor Unreal Engine], [*Unreal Engine 5.9* (recomendado) o *5.8.4* (instalado desde Epic Games Launcher o compilado desde fuente). El servidor MCP nativo del motor existe a partir de UE 5.8.],
  [UEFN (opcional)], [Unreal Editor for Fortnite en Windows, con su servidor MCP activado en preferencias. Funciona con la 43 y la 44 (ver Tema 10).],
  [Kimodo (opcional)], [Unreal Engine 5.9 con plugins experimentales `Kimodo` y `AnimGenOffline` y cuenta gratuita de Hugging Face (ver Tema 8).],
  [IA y generadores], [Opcionales: Ollama/LM Studio, suscripción (Claude/ChatGPT/Gemini/Copilot) o clave de API. Claves de Tripo, World Labs, ElevenLabs o Freesound solo si vas a generar con esos servicios.],
)

== Instalación paso a paso según tu sistema

=== Windows 10 y 11 — Microsoft Store

En Windows, la aplicación se instala solo desde la Microsoft Store: el paquete va firmado por Microsoft, no da avisos de SmartScreen y se actualiza solo. Los antiguos instaladores `.exe` y `.msi` de GitHub se han retirado. Una versión nueva puede tardar unos días en aparecer en la Store, mientras Microsoft la revisa.

+ Abre la Microsoft Store o visita #link("https://apps.microsoft.com/detail/9n5ls7zkgth5?hl=es-ES&gl=ES")[DBV Unreal AI en Microsoft Store].
+ Pulsa #boton("Obtener") / #boton("Instalar") (es 100 % gratuita).
+ Ábrela desde el menú Inicio. La aplicación registra automáticamente el alias `dbv-unreal-ai` para que agentes externos puedan invocar su servidor MCP.

=== macOS (Apple Silicon e Intel)

+ Descarga `DBV.Unreal.AI_x.y.z_universal.dmg` desde GitHub Releases y arrastra *DBV Unreal AI* a *Aplicaciones*.
+ Al no estar notarizada con cuenta de pago de Apple Developer, la primera vez macOS bloqueará la apertura. Haz clic derecho (o #kbd("Ctrl") + clic) sobre la app en Aplicaciones → #boton("Abrir") → confirma. También puedes ejecutar una sola vez en Terminal:

```bash
xattr -cr "/Applications/DBV Unreal AI.app"
```

=== Linux (Debian/Ubuntu, Fedora/openSUSE y AppImage)

Descarga el paquete de tu distribución desde GitHub Releases:

```bash
# Debian / Ubuntu / Linux Mint (.deb)
sudo apt install ./DBV.Unreal.AI_x.y.z_amd64.deb

# Fedora / RHEL (.rpm)
sudo dnf install ./DBV.Unreal.AI-x.y.z-1.x86_64.rpm

# Portátil para cualquier distribución (.AppImage)
chmod +x DBV.Unreal.AI_x.y.z_amd64.AppImage && ./DBV.Unreal.AI_x.y.z_amd64.AppImage
```

#consejo[
  *Actualizar sin perder nada:* en Windows actualiza la Microsoft Store; en macOS y Linux, descarga e instala la versión nueva desde Releases. Tu Biblioteca de assets, tus conexiones de IA, tus preferencias y las claves guardadas en el llavero del sistema se conservan intactas.
]

== Primer vistazo a la interfaz y barra superior

Al abrir la aplicación encontrarás una barra superior muy limpia con controles siempre accesibles:

#tabla(
  (1.5fr, 3.8fr),
  [*Control*], [*Función*],
  [Píldora de estado], [Muestra `Sin editor`, `{proyecto} · necesita preparación` o `{proyecto} · UE 5.8 · :8000` en verde cuando está conectado.],
  [Indicador de créditos], [Aparece cuando generas en la sesión e indica los créditos consumidos en Tripo o World Labs.],
  [#boton("☰") Registro], [Despliega el registro completo de acciones ejecutadas y permite copiarlo como Markdown.],
  [Temas rápidos], [Tres botones para cambiar de tema al instante. De fábrica son *Claro*, *Oscuro* y *Sepia*; puedes elegir otros.],
  [#boton("🎨") Temas y colores], [Abre los diez temas y el personalizado (ver abajo).],
  [Idioma], [Cambia al instante toda la interfaz, la ayuda y el idioma de respuesta de la IA entre `ES`, `EN` y `中文`.],
  [Chincheta], [Activa *Mantener la ventana encima* sobre las demás: muy útil para tener DBV Unreal AI delante de Unreal Engine con un solo monitor.],
  [#boton("?") Ayuda / #boton("ⓘ")], [Abre el Centro de Ayuda integrado (atajo #kbd("F1")) y el modal «Acerca de» con la versión y los datos de tu plataforma.],
)

== Temas, colores y accesibilidad

El botón #boton("🎨") de la cabecera, o #menu("Ajustes", "Apariencia"), abre *Temas y colores*:

#captura("09-temas-colores.png", [Menú «Temas y colores»: diez temas, los tres botones rápidos de la cabecera y el tema personalizado.], ancho: 80%)

- *Diez temas:* Claro, Oscuro, Sepia, Alto contraste, Nord, Dracula, Catppuccin Mocha, Catppuccin Latte, Solarized Dark y Gruvbox Dark.
- *Uno a tu medida:* copia la paleta de cualquiera y cambia sus 18 colores. La aplicación avisa si el texto queda con poco contraste.
- *Botones rápidos:* tú eliges qué tres temas tienes a mano en la cabecera.

Los temas incluidos mantienen un contraste de al menos 4,5:1 en textos, avisos y botones. El foco del teclado siempre se ve, y los diálogos lo recogen al abrirse y lo devuelven al cerrarse. Además:

- #nuevo Con #kbd("Ctrl") y #kbd("+") o #kbd("−") (#kbd("Cmd") en Mac) agrandas o reduces toda la ventana.
- #nuevo Si el sistema pide menos movimiento, la aplicación quita las animaciones.

#actividad("Primer arranque")[
  + Instala y abre DBV Unreal AI.
  + Pulsa #kbd("F1") para abrir el Centro de Ayuda y echa un vistazo a las pestañas (*Unreal*, *Guía de IAs*, *Tripo 3D*, *World Labs*, *Sonidos y SFX*, *Convai*, *Atajos* y *Enlaces*).
  + Activa el botón de fijar ventana encima y elige tu tema en #boton("🎨").
]

#guia-formador(titulo: "Evitar atascos al empezar")[
  - *Microsoft Store:* comprueba antes que los equipos del aula pueden instalar desde ella. En Windows no hay otro instalador.
  - *UE 5.7 o anterior:* si alguien trae Unreal Engine 5.6 o 5.7, explica con claridad que el servidor MCP HTTP de Epic se introdujo en *UE 5.8*. Esa persona podrá seguir las partes de Biblioteca, Visor 3D, Generación y búsqueda en Fab, pero no la conexión en vivo hasta instalar UE 5.8.4+.
  - *Truco de proyección:* si trabajas en un solo monitor conectado al proyector, activa *Mantener la ventana encima* y usa el tema *Claro* para que se lea bien desde las últimas filas.
]
