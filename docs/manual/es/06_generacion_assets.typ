// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 6: Generación 3D, Mundos y Audio
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(6, "Generación de modelos 3D, mundos 3DGS y sonido", nivel: "Intermedio", vistas: ("Generar", "Biblioteca"), version-ue: "Tripo · World Labs · SFX")

#objetivo[
  Generar modelos 3D optimizados con Tripo (con rigging y animaciones), escenarios fotorrealistas caminables con World Labs Marble (Gaussian Splatting) y efectos de sonido SFX locales o en la nube, controlando siempre el presupuesto.
]

#figura("flujo_generacion_biblioteca.svg", [Flujo completo de creación de contenido: desde las distintas fuentes generativas hasta la colocación sincronizada en Unreal Engine.])

== La vista Generar y el botón «✨ Mejorar con IA»

La vista #boton("◆ Generar") centraliza cuatro modos de creación en pestañas claras: *Texto*, *Imagen de referencia*, *Escenario 3D* y *Sonidos (SFX)*.

#captura("06-generar-modelos.png", [Vista Generar de DBV Unreal AI: descripción, «Mejorar con IA», calidad de textura, estimación de créditos y la lista de trabajos de la sesión.])

Antes de gastar un solo crédito, puedes escribir una idea breve en español («cofre pirata desgastado con herrajes de latón») y pulsar #boton("✨ Mejorar con IA"): tu IA conectada convierte esa idea en una descripción técnica detallada en inglés adaptada al servicio elegido. *No lanza ninguna generación hasta que revisas el texto y pulsas Generar.*

== 1. Modelos 3D, rigging y animaciones con Tripo 3D (v3)

*Requisitos:* cuenta en #link("https://www.tripo3d.ai")[tripo3d.ai] y tu API Key guardada en #menu("Ajustes", "Tripo") (donde también puedes fijar un tope máximo de créditos por sesión).

=== Flujo completo con Tripo
+ *Texto o Imagen a 3D:* elige entre 1 y 4 variantes, fija un límite aproximado de triángulos o activa *Low poly inteligente*, y selecciona la calidad de textura (*Estándar*, *Alta* o *8K*).
+ *Confirmación de coste:* antes de enviar nada, una tarjeta muestra el precio exacto estimado según la tabla oficial de Tripo, tu gasto acumulado en la sesión y la petición exacta.
+ *Auto-Rigging y Animación desde la Biblioteca:* una vez descargado el `.glb`, pulsa #boton("Riggear…") sobre un personaje humanoide y luego #boton("Animar…") para añadir hasta 5 clips de animación de una sola vez (básicas, bailes, combate, emociones, deportes…).
+ *Enviar a Unreal:* importa el modelo en `/Game/DBV/Generated` como `StaticMesh` o `SkeletalMesh` con sus materiales, texturas y `Animation Sequence`, colocándolo delante de tu cámara (si lleva animaciones, llega ya en movimiento).

#consejo[
  *Truco para personajes riggeables:* describe siempre al personaje de pie, de frente, en *A-pose* (brazos ligeramente separados del cuerpo) y con fondo limpio. Evita capas largas pegadas a las piernas si quieres un buen auto-rigging.
]

== 2. Mundos fotorrealistas con World Labs Marble (3D Gaussian Splatting)

*Requisitos:* clave de API de #link("https://platform.worldlabs.ai")[platform.worldlabs.ai] en #menu("Ajustes", "World Labs") (los créditos de la API son independientes de la app web de Marble) y tu proyecto preparado con la variante *C++* (`DBVUnrealAICpp`).

#captura("04-biblioteca-escenarios.png", [Pestaña Escenarios de la Biblioteca: mundos generados con World Labs Marble y archivos Gaussian Splat (.spz / .ply) listos para enviar a Unreal.])

=== Dos modelos disponibles
- *`marble-1.1` (completo · 1.580 créditos):* calidad fotorrealista para escenarios finales.
- *`marble-1.0-draft` (borrador · 230 créditos):* ideal para probar encuadres e ideas gastando casi 7 veces menos.

=== Qué ocurre al pulsar «Enviar a Unreal»
La generación tarda unos 5 minutos y *es tolerante a cierres*: si cierras la app con un mundo en curso, al volver a abrirla se reanuda y descarga automáticamente. Cada mundo contiene un archivo de Gaussian Splatting (`.spz`) para el render fotorrealista y una malla de colisión (`.glb`) para la física.

Al enviarlo al editor, DBV Unreal AI:
- Coloca el splat a *escala métrica* con el suelo en $Z = 0$, corregido sin efecto espejo y con armónicos esféricos (color según el ángulo de visión).
- Alinea la malla de colisión física y eleva automáticamente el `PlayerStart` si quedaba debajo del terreno.
- Usa por defecto nuestro componente nativo C++ libre `UDbvGaussianSplatComponent` (GPU, funciona en UE 5.8.4 y 5.9 a unos 70 FPS sin plugins comerciales). En UE 5.9 también puedes elegir en #menu("Ajustes", "Biblioteca") el plugin `GaussianSplat` de Epic.

== 3. Efectos de sonido, música y audio (SFX)

En la pestaña *Sonidos (SFX)* dispones de tres proveedores distintos:

#tabla(
  (1.4fr, 2.5fr, 1.5fr),
  [*Proveedor*], [*Características principales*], [*Coste / Configuración*],
  [*Local* (`dbv-audio-service`)], [Ejecuta *Stable Audio Open 1.0* en tu propia GPU NVIDIA CUDA o CPU (`127.0.0.1:8765`). Genera SFX, ambientes y pasajes musicales en estéreo (44,1 kHz, 16-bit WAV, hasta 47 s) con presets para videojuegos, prompt negativo y control de *Steps*, *CFG* y *Seed*.], [100 % gratis y offline (`Saldo local: ∞`). Ver instalación abajo.],
  [*ElevenLabs SFX*], [Efectos de sonido ultrarrealistas de 0,5 a 30 s con opción *En bucle (loop)*. Muestra saldo de caracteres en vivo.], [Plan gratuito de 10.000 caracteres/mes. Clave `sk_` en *Ajustes → Audio*.],
  [*Freesound*], [Búsqueda directa de grabaciones reales con licencias libres (CC0 / CC-BY) y preescucha HTML5 antes de añadir a la biblioteca.], [Cuenta gratuita y token API en *Ajustes → Audio*.],
)

Al pulsar #boton("Enviar a Unreal") sobre un sonido en la Biblioteca (o al pedir a la IA `unreal_import_sound`), se importa en `/Game/DBV/Audio/` como `USoundWave` (o `SoundCue` si tiene bucle activado).

=== Cómo instalar el generador de audio y música en local (`dbv-audio-service`)

Para mantener ligera a DBV Unreal AI (sin empaquetar unos 4 GB de PyTorch y CUDA dentro del instalador de la Microsoft Store), la generación local de sonidos y música funciona mediante el microservicio hermano de código abierto *DBV Audio Service*:

- *Repositorio oficial en GitHub:* #link("https://github.com/davidbuenov/dbv-audio-service")[github.com/davidbuenov/dbv-audio-service]
- *Modelo abierto utilizado:* #link("https://huggingface.co/stabilityai/stable-audio-open-1.0")[stabilityai/stable-audio-open-1.0] (Stability AI)

El servicio normaliza automáticamente el audio a `-1.0 dBFS` con *fade-out* de `25 ms` (listo para Unreal Engine), arranca en modo *offline-first* (`local_files_only=True`) una vez descargados los pesos y además ofrece su propia consola web interactiva en `http://127.0.0.1:8765/`.

#captura("dbv-audio-service1.png", [Consola Web de DBV Audio Service (http://127.0.0.1:8765) mostrando telemetría CUDA/VRAM en vivo, presets para videojuegos, parámetros de síntesis e historial local.], ancho: 74%)

==== Instalación y puesta en marcha paso a paso

1. *Acepta la licencia en Hugging Face y guarda tu token (una sola vez):*
  Con sesión iniciada en `huggingface.co`, entra en #link("https://huggingface.co/stabilityai/stable-audio-open-1.0")[stabilityai/stable-audio-open-1.0] y acepta los términos comunitarios de Stability AI. Después autentícate en tu terminal con `huggingface-cli login` (o define la variable de entorno `HF_TOKEN`). Tras la primera descarga en caché (`~/.cache/huggingface`), el servicio trabaja *100 % sin conexión*.

2. *Clona el repositorio de GitHub:*
  ```bash
  git clone https://github.com/davidbuenov/dbv-audio-service.git
  cd dbv-audio-service
  ```

3. *Arranca el servicio («cero configuración»):*
  En *Windows* (recomendado), el lanzador crea automáticamente el entorno `.venv` e instala PyTorch con soporte CUDA 12.x y todas las dependencias (`diffusers`, `torchsde`, `fastapi`, etc.) en la primera ejecución:
  ```powershell
  .\run.bat        # o .\start.cmd para iniciar en http://127.0.0.1:8765
  .\stop.cmd       # para detener el servicio cuando termines
  ```
  En *macOS o Linux*:
  ```bash
  ./start.sh       # crea/activa .venv e inicia el servidor en :8765
  ./stop.sh        # detiene el servicio
  ```
  Si prefieres *instalación manual con `uv`* (Python 3.12+ y CUDA 12.4+):
  ```bash
  uv venv .venv --python 3.12
  uv pip install torch torchaudio --index-url https://download.pytorch.org/whl/cu124
  uv pip install -r pyproject.toml
  uv run server.py
  ```

4. *Conecta y verifica desde DBV Unreal AI:*
  Con el microservicio en marcha, abre DBV Unreal AI → #menu("Generar", "Sonidos (SFX)"), elige el proveedor *Local (Stable Audio Open 1.0)* y pulsa #boton("Comprobar servicio local"). Verás el estado verde `Servicio local activo (cuda)` (o `cpu` si no tienes GPU NVIDIA) y el distintivo `Saldo local: ∞ créditos`.

==== Parámetros clave y fórmula de las 4 capas para mejores sonidos

#tabla(
  (1.2fr, 1.5fr, 2.8fr),
  [*Parámetro*], [*Rango óptimo*], [*Para qué sirve*],
  [*Steps* (Pasos)], [`25–35` boceto · `40–50` óptimo · `55–80` alta fidelidad], [Iteraciones de difusión. Más pasos limpian artefactos metálicos y perfilan mejor el ataque y la reverberación.],
  [*CFG Scale*], [`4.5–6` orgánico · `6.5–8.5` SFX · `9–11` sci-fi/UI], [Fidelidad al texto. Evita superar `11–12` para no saturar ni metalizar los agudos.],
  [*Seed* (Semilla)], [Vacío (aleatoria) o número fijo], [Fija la semilla cuando encuentres una envolvente buena para iterar detalles conservando la estructura del sonido.],
  [*Prompt negativo*], [Chips rápidos incluidos en la app], [Excluye música no deseada (`music, melody, vocals`), ruido (`noise, distortion`) o reverb (`reverb` para espacializar en UE5).],
)

#consejo[
  *Fórmula de las 4 capas (en inglés) para Stable Audio Open 1.0:* combina *[1. Perspectiva]* + *[2. Fuente y material]* + *[3. Evolución temporal (`followed by`)]* + *[4. Acústica]*. Para efectos que van a sonar en 3D dentro de Unreal Engine, pide siempre sonido seco (`dry studio recording, no reverb`) para que sea el motor quien calcule la reverberación real de la sala.
]

#prompt(titulo: "Ejemplo de prompt profesional para dbv-audio-service (4 capas)")[
  - *SFX de puerta pesada (6 s, Steps 55, CFG 7.5):* `"Massive industrial airlock blast door unsealing, pressurized pneumatic steam hiss, heavy rusted gears grinding and a deep metallic locking thud in a concrete bunker"`
  - *Ambiente musical / atmósfera de nivel (12 s, Steps 60, CFG 6.0):* `"Immersive stereo field recording of steady rain falling on metallic rooftops and puddles, distant neon sign electric buzz and low futuristic city atmospheric drone"`
]

#actividad("Genera o integra un escenario caminable con ambiente sonoro")[
  + *Opción con claves:* en *Generar → Texto*, escribe «farol medieval de hierro forjado», pulsa #boton("✨ Mejorar con IA"), revisa la estimación de créditos y lánzalo. En *Sonidos*, genera un efecto con *Local (`dbv-audio-service`)* o busca «medieval wind» en Freesound.
  + *Opción sin claves (gratuita):* importa un `.glb` o un `.spz` que ya tengas con #boton("Importar…") en la vista Biblioteca.
  + Envía un escenario de World Labs al nivel (o usa la receta *Caminar por un mundo de World Labs*), pulsa *Play* en Unreal Engine y recorre el entorno fotorrealista a pie.
]

#guia-formador(titulo: "Demostración de World Labs, audio local y control de créditos")[
  - *No esperes 5 minutos en silencio:* lanza una generación de borrador (`marble-1.0-draft`, 230 créditos) o explica la vista Generar, pero *ten ya un mundo pre-generado en tu Biblioteca* para pulsar #boton("Enviar a Unreal") y caminar por él en Play al instante.
  - *Demostración gratuita con `dbv-audio-service`:* ten `.\start.cmd` arrancado antes de empezar (con el modelo ya en caché) y genera en directo un efecto con el preset *Puerta Hidráulica* o *Trueno y Tormenta* en unos 5–7 segundos con tu GPU. Además puedes enseñar la consola web en `http://127.0.0.1:8765/` para ver la VRAM y el espectro en vivo.
  - *Enseña el Visor 3D en Escenarios:* muestra el conmutador entre *Ver Malla 3D* (acabado arcilla del colisionador físico) y *Ver Render Fotorrealista* para explicar cómo conviven la física y los Gaussian Splats.
  - *Recuerda los topes de seguridad:* muestra en *Ajustes → Tripo / World Labs* cómo fijar un presupuesto máximo por sesión para evitar sustos cuando un agente autónomo tiene acceso a las herramientas.
]
