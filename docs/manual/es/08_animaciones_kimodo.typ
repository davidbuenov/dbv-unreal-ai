// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 8: Animaciones con Kimodo
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(8, "Animaciones a partir de texto con Kimodo", nivel: "Intermedio", vistas: ("Proyecto", "Conversación", "Biblioteca"), version-ue: "UE 5.9 → 5.8.4 / 5.9")

#objetivo[
  Configurar el generador *Kimodo* de Epic en Unreal Engine 5.9, generar animaciones humanoides en unos 10 segundos desde una frase en español, guardarlas en la Biblioteca como FBX y reutilizarlas con *IK Retargeter* en cualquier proyecto UE 5.8.4 o 5.9 (incluidos MetaHumans).
]

== De una frase a una animación, en tu editor

DBV Unreal AI aprovecha los plugins experimentales `Kimodo` y `AnimGenOffline` incluidos en *Unreal Engine 5.9* (basados en el modelo abierto NVIDIA Kimodo-SOMA-RP) para crear animaciones esqueléticas directamente desde el chat — sin servicios externos de pago y sin salir del ecosistema de Unreal.

#figura("flujo_kimodo_59_58.svg", [Flujo completo de Kimodo: generar en UE 5.9 con horneado de root motion, almacenar en la Biblioteca y llevar a UE 5.8.4 o MetaHumans mediante IK Retargeter.])

== Configuración única de Kimodo (en Unreal Engine 5.9)

La vista *Proyecto* incorpora una tarjeta dedicada (*Animaciones a partir de texto · Kimodo*) que comprueba los plugins y el token, con el botón #boton("Preparar con Kimodo") y la guía *Cómo configurar Kimodo*. Con el editor abierto y conectado, el estado sale del propio editor.

#captura("10-kimodo-guia.png", [Tarjeta de Kimodo en la vista Proyecto: aquí falta el token, y la guía dice cómo conseguirlo.], ancho: 84%)

La configuración son cuatro pasos y se hace una sola vez:

1. *Pide acceso a Llama 3 en Hugging Face (una sola vez):* con sesión iniciada en `huggingface.co`, solicita acceso a `meta-llama/Meta-Llama-3-8B-Instruct` y acepta también `nvidia/Kimodo-SOMA-RP-v1.1` si lo requiere. La aprobación de Meta suele tardar entre unos minutos y unas horas (mientras aparezca como `PENDING`, Kimodo no podrá descargar el codificador).
2. *Crea un token de lectura (`Read`):* en Hugging Face → *Settings → Tokens*. Si eliges un token *Fine-grained*, marca *Read access to contents of all public gated repos you can access*.
3. *Configúralo en Unreal Engine 5.9:* ve a #menu("Edit", "Editor Preferences", "Plugins", "Kimodo", "Hugging Face Token") y pega tu token (si ya hiciste `huggingface-cli login`, puedes dejarlo vacío). *DBV Unreal AI nunca te pide el token ni lo guarda.*
4. *La primera generación tarda:* el plugin de Epic descarga unos 17,5 GB de pesos en `~/.cache/huggingface/hub` (unos 15 minutos con buena conexión). A partir de ahí, *cada animación tarda unos 10 segundos* y usa poca memoria de vídeo.

#consejo[
  *Acelerar la codificación de prompts según tu GPU:* en #menu("Edit", "Editor Preferences", "Plugins", "Kimodo"), los valores por defecto son `Model Placement = GPU (CUDA)` y `Text Encoder Placement = CPU (encode on CPU) (4 bit NF4)` (pensados para gráficas de 12 GB). Si dispones de suficiente VRAM, cambiar *Text Encoder Placement* a `GPU (VRAM)` o `System RAM (encode on GPU)` codifica cada nuevo prompt mucho más rápido que en CPU.
]

== Cómo pedir buenas animaciones a la IA

En un proyecto UE 5.9 conectado y listo, escribe en la conversación tu petición natural en español:

#prompt(titulo: "Prompts efectivos para Kimodo")[
  - «Haz que Manny camine hacia delante, se detenga y salude con la mano derecha (4 segundos).»
  - «Genera una animación de un personaje agachándose para recoger algo del suelo y levantándose despacio.»
  - «Crea una animación de 5 segundos de una persona mirando a izquierda y derecha como buscando a alguien.»
]

*Qué hace DBV Unreal AI entre bastidores:*
- La IA traduce tu idea a inglés y en *tercera persona* (por ejemplo, `"A person walks forward and waves with the right hand."`), separando la duración en el parámetro `duration_s` y conservando tu frase original en los metadatos.
- Desactiva temporalmente `UnrealCanvas.ThrottleInBackground` para que la generación no se ralentice mientras Unreal está en segundo plano, y lo restaura al acabar.
- Hornea la animación preservando el *root motion* (desplazamiento real del actor) y la guarda en la pestaña *Animaciones* de la Biblioteca como archivo `.fbx` junto a su texto, semilla y número de fotogramas.
- Antes de darla por buena, la IA reproduce el clip en el personaje y revisa el movimiento real. Si no se ajusta a lo pedido, puede probar otra *semilla* antes de cambiar el texto.

== Usar las animaciones en Unreal Engine 5.8.4 (y en MetaHumans)

¿Tu proyecto principal está en *Unreal Engine 5.8.4*? Ningún problema:

+ Genera la animación en un pequeño proyecto «fábrica» de *UE 5.9* (queda guardada automáticamente en tu Biblioteca compartida).
+ Abre tu proyecto de *UE 5.8.4*, ve a #menu("Biblioteca", "Animaciones") y pulsa #boton("Enviar a Unreal") (o pídeselo a la IA con `unreal_import_animation`).
+ La aplicación detecta el esqueleto compatible por sus huesos (avisándote de los 20 huesos correctivos extra de Manny 5.9 si aplica). Si le dices a la IA en qué personaje la quieres, la importa sobre su esqueleto sin preguntar cuál. Para llevarla a otro personaje con otro esqueleto —por ejemplo, de Manny a un *MetaHuman*—, la IA usa `unreal_retarget_animation` con el *IK Retargeter* nativo del motor.
+ Usa el botón #boton("Copiar texto") en la tarjeta de la Biblioteca para repetir o crear variaciones de una animación exitosa.

#atencion[
  Si intentas pedir una generación de Kimodo estando conectado a *UE 5.8.4*, la aplicación bloquea la llamada en código (`NO_KIMODO_HERE`) para evitar que la IA invente scripts inútiles, y te explica directamente cómo generarla en 5.9 e importarla desde la Biblioteca.
]

#guia-formador(titulo: "Enseñar Kimodo sin sorpresas")[
  - *Imprescindible antes del evento:* comprueba que el token de Hugging Face funciona y que los 17,5 GB de pesos ya están en `~/.cache/huggingface/hub`. Nunca hagas la primera descarga en directo.
  - *Avisa sobre Meta Llama 3:* quien quiera probar Kimodo en casa tiene que pedir acceso al repositorio gated de Hugging Face cuanto antes porque la aprobación puede tardar horas.
]
