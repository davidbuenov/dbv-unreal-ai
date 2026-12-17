// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 11: Publicar una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-156, REQ-157
#import "../styles.typ": *

#tema(11, "Publicar tu isla de UEFN", nivel: "Intermedio", version-ue: "UEFN 44 (Windows)")

#objetivo[
  Comprobar que tu isla está lista, medir su memoria y su rendimiento, subir una versión privada, entender el *Publishing Report* y enviarla a revisión desde el *Creator Portal*.
]

Publicar es un proceso de UEFN y del Creator Portal, y lo haces tú: *DBV Unreal AI no sube ni publica la isla*. Lo que sí hace es comprobar lo que puede, medir la isla, preparar la ficha y las imágenes, y guiarte paso a paso.

== #nuevo Con DBV Unreal AI: «Preparar publicación»

Con tu proyecto UEFN conectado, pulsa #boton("Preparar publicación") en la vista *Proyecto*. Se abre una tarjeta con todo lo de este tema:

#tabla(
  (1.3fr, 3.7fr),
  [*Parte*], [*Qué hace*],
  [*Revisión*], [Comprueba Verse, las API experimentales, la memoria, el tamaño, los ficheros, los assets, las texturas, los restos de pruebas y si has guardado una versión. Primero sale lo que bloquea. Si UEFN tiene una ventana abierta, te pide cerrarla y pulsar #boton("Reintentar").],
  [*Tamaño*], [#boton("Calcular el tamaño del proyecto") puede tardar minutos. Con #boton("Dejar de esperar") sigues trabajando: el resultado se guarda y sale en la siguiente revisión.],
  [*Memoria*], [El último cálculo de UEFN con su barra («82 MiB de 300»), lo que más ocupa y la fecha.],
  [*Eficiencia*], [Lo medido por el *Spatial Profiler* y #boton("Empezar prueba de eficiencia"): activa las métricas mínimas, recorres la isla unos 2 minutos y #boton("Terminar prueba") enseña la tabla. Al terminar deja el profiler como estaba, *Monitor Performance* incluido, y nunca borra muestras.],
  [*Ficha*], [Los textos de `dbv-unreal-ai/publish/ficha.md`, con #boton("Copiar") en cada campo.],
  [*Imágenes*], [La lista de tomas, el estado de cada imagen y el recorte con vista previa (más abajo).],
  [*Pasos*], [Los 8 pasos hasta enviar la isla. La app marca sola la revisión y las medidas; los demás los marcas tú. Si cambias la isla, los pasos 1 a 4 se marcan para repetir.],
)

Cada problema tiene #boton("Pedir a la IA que lo arregle"): el texto queda en la conversación, con los datos, *sin enviarse*. La app solo lee; lo que cambie algo pasa por tu permiso. Y nunca dice que la isla esté lista: con todo en verde dice «Sin problemas en lo que la app puede comprobar», porque lo deciden el *Publishing Report* y Epic.

La IA tiene las mismas herramientas (`uefn_publish_check`, `uefn_publish_memory`, `uefn_publish_profile`, `uefn_publish_images`…) y las usa antes de opinar sobre tu isla.

#atencion[
  Las pantallas, los límites y los requisitos de este tema se comprobaron el *15 de diciembre de 2026 con UEFN 44.00*. Epic los cambia: si algo no coincide, vale lo que diga UEFN o el Creator Portal.
]

== El recorrido completo

#tabla(
  (0.35fr, 1.7fr, 3.4fr),
  [*N.º*], [*Paso*], [*Dónde y para qué*],
  [1], [*Revisar el proyecto*], [En UEFN: compila sin errores, sin restos de pruebas ni marcas de terceros.],
  [2], [*Guardar una versión*], [En la vista *Proyecto* de DBV Unreal AI o en el menú *Revision Control* de UEFN (Tema 2).],
  [3], [*Subir una versión privada y medir la memoria*], [#menu("Project", "Launch Memory Calculation"), con la opción de subir una versión privada.],
  [4], [*Medir el rendimiento*], [#menu("Project", "Spatial Profiler"), jugando la isla.],
  [5], [*Publishing Report*], [#menu("Tools", "Publishing Report"). Solo comprueba algo después de subir la versión privada.],
  [6], [*Probar la versión privada*], [En Fortnite, con su código, y mejor con más gente y en otros equipos.],
  [7], [*Creator Portal*], [En `create.fortnite.com`: validación, ficha, imágenes, edades y envío a revisión.],
)

Si cambias la isla, *sube otra versión privada* y repite los pasos 3 a 6: el informe y el portal miran la versión subida, no la que tienes abierta.

== 1. Revisar el proyecto antes de subir nada

- *Verse compila* y Map Check no da errores.
- *Sin funciones experimentales:* con ellas, la isla no se puede publicar.
- *Sin restos de pruebas:* actores `zz_`, mensajes `ZZTEST` y dispositivos que ya no se usan.
- *Sin marcas ajenas:* los logotipos de *Unreal Engine*, *Epic Games* y *UEFN Pro Bootcamp* no se pueden usar en la isla; nos lo confirmó Epic. Tampoco personajes ni marcas de terceros sin permiso. Mira también las texturas de los proyectos de ejemplo de los que partiste.
- *Licencias anotadas:* apunta de dónde sale cada modelo, sonido o textura. La ficha tiene un apartado para ello.

#prompt(titulo: "Pídele a la IA una revisión previa")[
  Voy a publicar esta isla. Compila Verse y, sin cambiar nada, dime qué actores o ficheros parecen restos de pruebas, qué API experimentales uso y qué texturas podrían llevar logotipos o marcas.
]

== 2. Memoria: el cálculo y cómo leerlo

La isla tiene un límite de memoria, *300 MiB* en la fecha de este tema. UEFN la mide en muchos puntos del mapa, y cuenta el peor.

+ Elige #menu("Project", "Launch Memory Calculation") y acepta subir una versión privada. Subirla no la hace pública.
+ Espera a que termine: puede tardar varios minutos.
+ Abre el resultado. Arriba sale la memoria del peor punto frente al límite.

#captura("uefn_memory_calculation.png", [Resultado del cálculo: 79,64 MiB de 300 en el peor punto. A la izquierda, qué tipo de asset ocupa la memoria; a la derecha, los puntos medidos.])

*Cómo leerlo:*
- *Worst location* enseña lo que hay cargado en el peor punto. Es la vista que importa para publicar.
- *Asset Type* agrupa por tipo, de mayor a menor. Empieza por el primero de la lista.
- *Jump to Worst* te lleva a ese punto del mapa.
- El *mapa de calor* enseña qué zonas se acercan al límite.

*Si te pasas,* por este orden:
+ Quita lo que no se usa y reutiliza los mismos modelos y materiales en vez de tener muchos distintos.
+ Baja la resolución de las texturas grandes.
+ Reparte el contenido: con *World Partition*, lo que está lejos no se carga.
+ Reduce la variedad de dispositivos y de animaciones.

La herramienta *Memory Snapshot* de UEFN completa el cálculo: analiza lo que hay cargado de verdad mientras juegas, pero solo con el cliente de PC lanzado en tu equipo.

== 3. Rendimiento: Spatial Profiler

La memoria no dice nada de la fluidez. El *Spatial Profiler* mide la isla mientras la recorres y pinta los resultados sobre el mapa.

+ Comprueba que *Monitor Performance* está activado (lo está de fábrica) y lanza una sesión.
+ Abre #menu("Project", "Spatial Profiler") y elige como fuente tu cliente conectado.
+ Recorre *toda* la isla, también las zonas con más efectos, más jugadores o más objetos a la vista.
+ Revisa cada métrica y las zonas marcadas en color.

#captura("uefn_spatial_profiler.png", [Spatial Profiler tras un recorrido: las métricas frente a su presupuesto, el camino recorrido y el histograma de la métrica elegida.])

#tabla(
  (1.5fr, 3.6fr),
  [*Métrica*], [*Qué te dice*],
  [*Frame Time*], [Lo que tarda cada fotograma. Para ir a 60 FPS, como máximo 16,7 ms.],
  [*Game Update Time*], [Si es lo más alto, el coste está en la lógica: Verse, dispositivos o física.],
  [*Render Time* y *Draw Call Count*], [Si suben, hay demasiados objetos distintos a la vista.],
  [*GPU Time*], [Si es lo más alto, revisa efectos, luces y materiales.],
  [*Memory Usage*], [La memoria real durante la partida.],
  [*Actor Count*], [Cuántos actores hay cargados. Afecta también a la red.],
)

#atencion[
  *Todo en verde no significa que no haya tirones.* El color sale de la *mediana*. En una isla de prueba, _Frame Time_ estaba en verde con una mediana de 11,8 ms y, aun así, 240 de 8.244 muestras pasaban de 16,7 ms, con un pico de 104 ms. Mira siempre el valor *Max* del histograma.
]

Lo medido vale para *tu* equipo. Antes de publicar, prueba en un ordenador modesto y en móvil. Para mejorar: menos objetos únicos, mallas con varios niveles de detalle (LOD), *Nanite* donde se pueda y menos efectos a la vez.

== 4. Publishing Report: las cinco comprobaciones

Abre #menu("Tools", "Publishing Report"). Si aún no has subido ninguna versión, solo verás *Awaiting Upload*: no es un error.

#grid(
  columns: (1fr, 1fr),
  gutter: 10pt,
  captura("uefn_publishing_report_sin_subir.png", [Antes de subir: «Awaiting Upload».], ancho: 100%),
  captura("uefn_publishing_report_correcto.png", [Después: todo correcto. El código privado está tapado.], ancho: 100%),
)

#tabla(
  (1.4fr, 2fr, 2.6fr),
  [*Comprobación*], [*Qué mira*], [*Si falla*],
  [*Experimental Features*], [Que no uses funciones experimentales.], [Quítalas del código y de los ajustes del proyecto.],
  [*Memory Usage*], [La memoria del peor punto frente al límite.], [Vuelve al apartado 2.],
  [*Download Size*], [Lo que descarga cada jugador. El límite era de 400 MiB.], [Usa texturas y sonidos más pequeños y borra los assets sin usar.],
  [*Asset Status*], [Que ningún asset tenga problemas conocidos.], [Abre el asset señalado y corrígelo, o cámbialo por otro.],
  [*Cooked for Platforms*], [Que la versión se haya preparado para cada plataforma.], [Lee el mensaje, corrige y vuelve a subir la versión.],
)

Para pedir ayuda, pega una captura del informe en la conversación con #kbd("Ctrl+V"). *Tapa antes el código privado:* quien lo tenga puede entrar en tu isla.

También hay límites de subida, que casi nunca se alcanzan: 4 GiB en total y 20.480 ficheros.

== 5. Creator Portal: validar, rellenar y enviar

=== Qué necesita tu cuenta
Para publicar hay que estar en el *Fortnite Developer Program*, que pide ser mayor de 18 años y tener actividad de compra en la cuenta. Los datos fiscales solo hacen falta para cobrar.

#atencion[
  *La ruta de Verse es para siempre.* La ruta del proyecto (`/tu-nombre@fortnite.com/NombreDelProyecto`) se puede cambiar en UEFN *hasta que se aprueba el primer lanzamiento*. Después es *permanente*. Si tu proyecto se llama «Prueba2», cámbiala ahora.
]

=== Iniciar el lanzamiento
+ Entra en #link("https://create.fortnite.com")[create.fortnite.com], abre tu proyecto y busca la versión privada que has probado.
+ Pulsa #boton("Iniciar lanzamiento"). El portal valida la versión: además de lo que mira el *Publishing Report*, comprueba que los datos guardados de los jugadores sean compatibles y las transacciones de la isla.
+ Espera a que todo esté en verde. Tarda unos minutos, y hasta entonces #boton("Continuar") está apagado.

#grid(
  columns: (1fr, 1fr),
  gutter: 10pt,
  captura("creator_portal_validacion_en_curso.png", [Validación en curso: dos comprobaciones pendientes.], ancho: 100%),
  captura("creator_portal_validacion_correcta.png", [Todo correcto: ya se puede continuar.], ancho: 100%),
)

=== La ficha de la isla
#tabla(
  (1.1fr, 3.9fr),
  [*Apartado*], [*Qué tener preparado*],
  [*Textos*], [Título, descripción, etiquetas e instrucciones de juego. Describe lo que de verdad se puede hacer en la isla.],
  [*Edades (IARC)*], [Un cuestionario sobre el contenido, del que sale la clasificación por edades. Contéstalo tú y con la verdad.],
  [*Atribuciones*], [De cada recurso ajeno: título y URL de origen, autoría y su URL, y licencia y su URL. Se ven en la página de la isla. Declara la licencia que tienes de verdad: un modelo generado con un plan de pago no es «CC BY».],
  [*Imágenes*], [Ver la tabla siguiente.],
)

#tabla(
  (1.2fr, 1.2fr, 2.8fr),
  [*Imagen*], [*Tamaño*], [*Notas*],
  [Horizontal], [1920 × 1080], [Obligatoria. PNG o JPG, hasta 5 MB. Se piden dos: con logotipo y solo con la ilustración.],
  [Vertical], [1440 × 1920], [Obligatoria. Igual que la anterior.],
  [Logotipo], [1440 × 608], [PNG con fondo transparente.],
  [De partida], [—], [Opcionales, hasta tres. Capturas reales del juego.],
  [Fondo de la sala], [2048 × 1024], [Opcional. Hasta 10 MB.],
)

*En las imágenes, evita* marcadores y botones de la interfaz, monedas o paVos, promesas de XP, logotipos de Epic, marcas y personajes ajenos (también en los trajes y accesorios que salgan en la captura), fotos de personas reales, sangre y armas que apunten a quien mira. No copies la miniatura de otra isla.

#prompt(titulo: "Pídele a la IA los textos")[
  Lee la memoria del proyecto y propón para la ficha de la isla un título, una descripción corta, hasta cuatro etiquetas y las instrucciones de juego, en español y en inglés. No describas nada que la isla no tenga todavía. Guárdalo en dbv-unreal-ai/publish/ficha.md.
]

Elige bien el *género*: después de publicar no se puede volver a cambiar en 30 días. #nuevo La vista de publicación lee `ficha.md` por campos, avisa de lo que falta y de más de 4 etiquetas, y lista las atribuciones de lo que pasó por la Biblioteca o Fab (puede faltar alguno).

=== #nuevo Preparar las imágenes con la app

Todo vive en `dbv-unreal-ai/publish/`: tus tomas originales en `capturas/`, que la app nunca modifica, y las listas para subir en `imagenes/`, una por tipo (`horizontal.png`, `vertical.png`, `logotipo.png`…).

+ *Lista de tomas.* Pulsa #boton("Pedir a la IA la lista de tomas"). La IA propone, a partir de tu isla, qué escena capturar para cada imagen, desde dónde y qué no debe salir, y la guarda en `publish/capturas.md`.
+ *Capturar.* Juega y captura sin interfaz, y guarda las tomas en `publish/capturas/`. O usa #boton("Capturar la vista del editor"), que la saca a 3840 × 2160, aunque *el editor no enseña la partida* (jugadores, efectos, interfaz).
+ *Recortar.* En la tabla de imágenes, #boton("Preparar"), elige la toma y mueve el recuadro: arrástralo o usa las flechas (#kbd("Mayús") para ir más rápido). Tiene siempre la proporción exacta. La app nunca estira y nunca añade bandas. Amplía *como mucho un 1 %*, lo justo para una captura de pantalla a la que le faltan unos píxeles (1915 × 1070 para 1920 × 1080); una toma más pequeña no sirve.
+ *Mirarla en pequeño.* La horizontal se ve también a unos 320 px, como una tarjeta de Discover.
+ *Logotipo.* Con un `logotipo.png` correcto, #boton("Poner el logotipo") lo coloca sobre la horizontal y la vertical, donde y del tamaño que elijas.

Si pesa más de la cuenta, la app la guarda en JPG con la calidad justa; el logotipo siempre en PNG.

*El logotipo y las ilustraciones.* Si tu IA puede generar imágenes, como Antigravity, te lo ofrece y solo lo hace si aceptas. Si no puede, te da un prompt para un generador externo con las medidas exactas y fondo transparente. Lo generado tiene que reflejar la isla de verdad.

#consejo[
  *Cómo es una buena miniatura:* un solo punto focal, mucho contraste, que se lea en pequeño, que enseñe lo que vas a *ser* o a *vencer* y que la isla lo cumpla en los primeros segundos.
]

#atencion[
  *Las imágenes que uses dentro del juego* (carteles, interfaz, materiales) van a medidas potencia de 2: 512, 1024, 2048… Las imágenes generadas suelen salir a 1376 × 768 o 1264 × 848 y UEFN las deja sin _mipmaps_: había que arreglarlas a mano en el editor. Pide a la IA que las importe a potencia de 2 o con *Power Of Two Mode* en _Stretch To Power Of Two_. La revisión avisa de las que faltan. Las imágenes de la ficha no se importan al proyecto.
]

=== Enviar y esperar la revisión
Al enviar, la isla pasa por dos revisiones: la de los textos e imágenes, y la de lo que ocurre dentro. Si rechazan algo, corrígelo y vuelve a enviarla. Si el cambio es dentro de la isla, sube antes una versión privada nueva.

#consejo[
  *¿«Propuesta para publicación rechazada» nada más subir una imagen?* Si el mensaje incluye `media_upload_failed`, no te han rechazado la isla: ha fallado la subida del archivo. Vuelve a intentarlo, prueba en PNG o en otro navegador, o deja fuera las imágenes opcionales y añádelas después.
]

=== Actualizar una isla ya publicada
El camino es el mismo, con una versión privada nueva. Si guardas datos de los jugadores con Verse, en esas clases solo puedes *añadir* campos compatibles: cambiar o quitar los que ya existen hace fallar la validación. #nuevo Desde la 44.10, si los datos guardados de un jugador no cargan, *ese jugador no puede entrar* en la partida: prueba la actualización en una versión privada con una partida que ya tenga datos guardados.

== #nuevo Después de publicar

Publicar no es el final. Cuando la isla tenga jugadores:

- *Arregla tu métrica más floja, no tu función favorita.* Mira en las estadísticas del Creator Portal qué falla más (que entren desde la miniatura, que se queden los primeros minutos, que vuelvan) y empieza por ahí antes de añadir cosas.
- *Cambia una sola cosa cada vez* (la miniatura, el principio de la partida) y compara antes y después.
- *Al actualizar*, recuerda la regla de los datos guardados con Verse del apartado anterior.
- *Si rechazan una revisión*, el Creator Portal te deja valorar si la explicación te ha servido (desde la 44.10). Tu valoración no cambia la decisión.

#evidencia[
  Los criterios de la miniatura y este apartado se apoyan en la guía *«Fix your weakest metric — not your favorite feature»* (_UEFN Creator Guide to Data Driven Game Development_), de *Nikola Adamovic* (\@celesticgames), con diseño de *Nikita Kulchitskiy* (\@truekit3d), Serbian Games Association y Epic Games. La app y su ayuda también se apoyan en ella para sus recomendaciones.
]

== Lista para imprimir

#block(breakable: false, width: 100%)[
  #set list(marker: text(size: 12pt, font: "Segoe UI Symbol")[☐])
  - Verse compila y Map Check no da errores.
  - No uso funciones experimentales.
  - He quitado los restos de pruebas y las marcas ajenas.
  - He guardado una versión del proyecto.
  - La ruta de Verse es la definitiva.
  - He subido una versión privada con los últimos cambios.
  - La memoria del peor punto está por debajo del límite.
  - He recorrido toda la isla con el Spatial Profiler y he mirado los picos.
  - El Publishing Report tiene sus cinco comprobaciones en verde.
  - He jugado la versión privada con su código, también en otro equipo o en móvil.
  - Tengo los textos, las imágenes y las atribuciones.
  - Las imágenes del juego son potencia de 2 o tienen _Stretch To Power Of Two_.
  - He contestado el cuestionario de edades.
]

#profundiza[
  Documentación oficial de Epic (en inglés):
  - #link("https://dev.epicgames.com/documentation/en-us/fortnite/publishing-projects-in-unreal-editor-for-fortnite")[Publicar proyectos de UEFN] · #link("https://dev.epicgames.com/documentation/en-us/fortnite/publishing-from-the-creator-portal-in-fortnite-creative")[Publicar desde el Creator Portal]
  - #link("https://dev.epicgames.com/documentation/en-us/fortnite/memory-management-in-unreal-editor-for-fortnite")[Gestión de la memoria] · #link("https://dev.epicgames.com/documentation/fortnite/memory-snapshot-in-unreal-editor-for-fortnite")[Memory Snapshot] · #link("https://dev.epicgames.com/documentation/en-us/fortnite/spatial-profiler-in-unreal-editor-for-fortnite")[Spatial Profiler]
  - #link("https://dev.epicgames.com/documentation/fortnite/fortnite-developer-program")[Fortnite Developer Program]
]

#guia-formador(titulo: "Actividad de 30 minutos")[
  - *10 min:* cada persona pasa la lista anterior por su isla y apunta lo que falla.
  - *10 min:* enseña en pantalla un cálculo de memoria ya hecho y pregunta qué quitarían primero. Lanzarlo en directo tarda demasiado.
  - *10 min:* recorrido de dos minutos con el Spatial Profiler y búsqueda del peor pico.
  - No publiques en directo ni proyectes códigos privados. Avisa de que los requisitos de edad y de compras pueden dejar a parte del grupo sin publicar.
]
