// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 5: Fab y Biblioteca local 3D
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(5, "Catálogo Fab y Biblioteca local con visor 3D", nivel: "Básico", vistas: ("Fab", "Biblioteca"), version-ue: "UE 5.8.4+ / 5.9")

#objetivo[
  Buscar e instalar assets gratuitos de Fab y Quixel Megascans directamente en Unreal Engine con garantías de compatibilidad, y dominar la Biblioteca compartida entre proyectos y su visor 3D interactivo.
]

== Vista Fab: buscar e instalar con seguridad (sin compras accidentales)

DBV Unreal AI integra el catálogo oficial de *Fab* tanto en la vista dedicada #boton("◈ Fab") como directamente desde la conversación (si pides «quiero un coche» o «busca rocas de Quixel Megascans», la IA muestra cada resultado con su miniatura, vendedor y enlace a `fab.com`).

=== Reglas de seguridad aplicadas en el código (no solo en el prompt)
+ *Nada se compra desde la app:* solo se puede instalar contenido *Gratis* o que *ya esté en tu biblioteca de Fab*. Los productos de pago muestran un enlace a `fab.com` para que los revises tú.
+ *Solo assets compatibles:* la aplicación filtra y comprueba la compatibilidad con tu versión exacta del editor (`UE_5.8` o `UE_5.9`).
+ *Contenido maduro protegido:* siempre exige confirmación explícita antes de abrir o instalar un listado marcado como maduro.
+ *Sin credenciales extra:* la app reutiliza la sesión de Fab que ya abriste en el propio editor de Unreal; tu token EOS nunca abandona el proceso del editor.

#atencion[
  *Requisito imprescindible para instalar desde Fab:* si la vista Fab muestra *Sin sesión de Fab*, abre tu editor de Unreal Engine y *pulsa una vez el botón Fab del Content Browser* en esa sesión del editor. El plugin de Epic solo inicializa la sesión autenticada cuando abres su pestaña.
]

=== Dónde aterriza cada tipo de asset de Fab
- *Modelos `glb`, `gltf` y `fbx`:* se importan en `/Game/Fab/<Título>/` (y si llegan por piezas, en un Blueprint que las agrupa).
- *Packs nativos de Unreal:* se descargan exactamente igual que lo hace el plugin oficial de Epic.
- *Quixel Megascans:* se instalan automáticamente en calidad media sin tener que elegir archivos zip manualmente.
- Todo lo instalado desde Fab queda anotado como *referencia* en tu Biblioteca local para volver a instalarlo en otros proyectos en 1 clic.

== Vista Biblioteca: tu almacén reutilizable entre proyectos

A diferencia del Content Browser de Unreal —que vive aislado dentro de cada proyecto—, la *Biblioteca* de DBV Unreal AI guarda tus modelos, rigs, animaciones, escenarios 3DGS y efectos de sonido en una carpeta compartida (`Documentos/DBV Unreal AI/Library`, configurable en Ajustes y nunca dentro de una carpeta sincronizada por OneDrive por defecto).

#captura("03-biblioteca-objetos.png", [Vista Biblioteca en la pestaña Objetos: cada tarjeta indica el tipo de asset, su origen y acciones rápidas como Riggear, Animar o Enviar a Unreal.])

La biblioteca se divide en cinco pestañas: *Todos*, *Objetos* (modelos, rigs, imágenes, prendas), *Escenarios* (mundos de World Labs y splats), *Sonidos* y *Animaciones*.

=== Acciones disponibles en la Biblioteca

#tabla(
  (1.5fr, 3.8fr),
  [*Botón / Acción*], [*Qué hace*],
  [#boton("Importar…")], [Importa desde tu disco modelos (`.glb`, `.fbx`), Gaussian Splats (`.spz`, `.ply`), manifiestos de World Labs (`.json`), prendas exportadas o imágenes.],
  [#boton("Importar URL…")], [Descarga e importa un asset directamente desde una URL pública (hasta 512 MB).],
  [#boton("Fusionar biblioteca…")], [Combina otra carpeta completa de biblioteca DBV (con `library.json`) o una carpeta entera de generaciones sin duplicar elementos.],
  [Clic en miniatura / #boton("Ver en 3D")], [Abre el *Visor 3D interactivo (Three.js)* con iluminación de estudio a 3 puntos, rotación, zoom y selector de animaciones.],
  [#boton("Enviar a Unreal")], [Importa el asset en `/Game/DBV/Generated` (o su carpeta específica) con materiales y texturas y lo coloca delante de tu cámara en la carpeta `DBV/Generated` del Outliner.],
)

#captura("05-visor-3d.png", [Visor 3D integrado con Three.js: permite inspeccionar geometría, mallas de colisión, rigs y probar animaciones acopladas a cualquier personaje antes de enviarlas al editor.])

#consejo[
  *Acoplar animaciones a personajes en el visor 3D:* al abrir un clip de animación de Tripo en el visor 3D, usa el desplegable *Personaje 3D* para visualizar en tiempo real cómo se mueve cualquiera de tus personajes riggeados antes de importarlo a Unreal.
]

#actividad("Instala un asset de Fab y explora el Visor 3D")[
  + En Unreal Engine, pulsa el botón *Fab* del Content Browser para asegurar que la sesión de Fab esté activa.
  + En DBV Unreal AI, entra en la vista #boton("◈ Fab"), activa el filtro *Solo gratis* y busca en inglés (por ejemplo: `barrel`, `medieval chair` o `rock`).
  + También puedes pedirlo por conversación:
  #prompt[
    Busca en Fab tres rocas o árboles gratuitos de Quixel Megascans compatibles con mi editor y muéstramelos antes de instalar ninguno.
  ]
  4. Instala uno de los resultados gratuitos y comprueba en Unreal que aparece bajo `/Game/Fab/`.
  5. Después, abre la vista #boton("▦ Biblioteca"), haz clic en un modelo (o importa un `.glb` de prueba) para inspeccionarlo en el *Visor 3D* y pulsa #boton("Enviar a Unreal").
]

#guia-formador(titulo: "Fab: el detalle de la sesión")[
  - *Recuerda el requisito técnico:* casi todas las dudas con Fab vienen de no haber pulsado una vez el botón *Fab* dentro del Content Browser de Unreal. Hazlo tú primero en pantalla grande para que todos vean cómo cambia el indicador a *● Sesión de Fab*.
  - *Búsquedas en inglés:* recuerda que el catálogo de Fab devuelve muchos más resultados y mejores en inglés (`sports car`, `medieval lantern`, `pine tree`).
  - *Si vas justo de tiempo:* haz la búsqueda de Fab desde la conversación para que se vean a la vez las tarjetas visuales con miniatura + enlace a `fab.com` + instalación supervisada.
]
