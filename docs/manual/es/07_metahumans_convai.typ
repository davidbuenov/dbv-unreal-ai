// =============================================================================
// DBV Unreal AI — Manual de usuario (ES) · Tema 7: MetaHumans (Ropa) y Convai
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
#import "../styles.typ": *

#tema(7, "MetaHumans: vestimenta procedural y voz con Convai", nivel: "Avanzado", vistas: ("Conversación", "Generar", "Ajustes"), version-ue: "UE 5.8.4+ / 5.9")

#objetivo[
  Vestir personajes MetaHuman con prendas generadas en Tripo (incluyendo simulación de tela Chaos Cloth para vestidos y faldas) y darles conversación por voz, movimiento y conocimiento espacial del nivel con Convai.
]

== Parte 1 · Vestir un MetaHuman desde la app (el «sastre»)

Uno de los elementos diferenciadores de DBV Unreal AI frente a herramientas genéricas es su pipeline determinista para vestir MetaHumans (`unreal_dress_metahuman`), evitando que la IA improvise scripts frágiles.

=== Cómo generar una prenda compatible
En la vista *Generar → Texto* (Tripo), marca la casilla #boton("Prenda para MetaHuman (+10 quads)") y elige:
- *Tipo de prenda:* `top` (camisa/chaqueta), `pants` (pantalón), `skirt` (falda con tela), `dress` (vestido con tela) o `shoes` (calzado).
- *Corte:* mujer, hombre, neutro o sin indicar.

La aplicación fuerza la generación en A-pose de 45° y encadena la retopología en *quads* para que la malla se deforme limpiamente.

=== Qué hace el pipeline de 5 pasos al equipar
Cuando pulsas #boton("Enviar a Unreal") sobre una prenda en la Biblioteca o se lo pides a la IA:
+ *Destino explícito:* la app nunca elige un personaje a ciegas; te pregunta exactamente qué MetaHuman del nivel quieres vestir (si no hay ninguno, solo importa la prenda).
+ *Copia segura:* trabaja sobre una copia del Blueprint (`BP_<Nombre>_DBV`) para dejar tu MetaHuman original intacto, y hace *rollback* automático si algún paso falla.
+ *Reglas de ranura y orientación:* retira prendas que colisionan (por ejemplo, oculta `Legs` con un vestido largo), elimina tapas interiores del modelo macizo de Tripo y orienta el frente automáticamente por la silueta.
+ *Ajuste y física:*
  - *Vestidos y faldas:* ajusta el talle al cuerpo y construye el activo de tela física con *Chaos Cloth* para que la falda caiga y se mueva al caminar.
  - *Camisetas, pantalones y calzado:* deforma la prenda conservando su malla, sus UV y su material original, transfiere pesos de huesos y configura materiales a doble cara (`two_sided`) y 4 niveles de LOD.
+ *Validación real con capturas:* mide la holgura real entre tela y piel, comprueba que nada atraviese el cuerpo y toma capturas en 3 ángulos. Si un vestido saliera girado, la IA puede reintentar con `flip_orientation`.

=== Guardar y reutilizar prendas ya ajustadas
Con `unreal_export_outfit` puedes devolver una prenda ya ajustada a tu *Biblioteca* (con su manifiesto `outfit_metadata.json` y complexión, p. ej. `m_tal_nrw`). Al ponérsela después a otro MetaHuman de la misma complexión, se reutiliza directamente sin recalcular deformaciones.

#atencion[
  *Límites honestos de esta versión:* los vestidos y prendas holgadas con Chaos Cloth funcionan muy bien; las camisetas y pantalones muy ceñidos siguen en fase *experimental* (pueden requerir retoque manual en algunos cuerpos). Además, la simulación de Chaos Cloth exige activar los plugins de tela en tiempo de ejecución si vas a empaquetar el juego.
]

== Parte 2 · Convai: MetaHumans que hablan y recorren el nivel

Con el plugin de *Convai* (gratuito desde Fab para UE 5.8+), un MetaHuman de tu nivel puede hablar contigo por micrófono o texto, sincronizar labios (*lip-sync*) y ejecutar acciones físicas: seguirte, ir a un lugar concreto o guiarte hasta allí.

=== Requisitos previos
+ Proyecto de Unreal 5.8+ preparado con DBV Unreal AI.
+ *Plugin Convai* instalado desde Fab, activado en #menu("Edit", "Plugins") y con la *sesión iniciada dentro de su ventana en el editor* (DBV Unreal AI nunca te pide tu clave de Convai).
+ Un personaje creado en el #link("https://convai.com")[Playground de Convai] (personalidad, voz e idioma) y su *Character ID*.
+ El Blueprint del MetaHuman ensamblado colocado en el nivel (`/Game/MetaHumans/<Nombre>/BP_<Nombre>`, *no* el asset `MetaHumanCharacter`).

=== Flujo paso a paso
+ En #menu("Ajustes", "Convai"), registra el personaje indicando su nombre y su *Character ID*. Comprueba en la vista *Proyecto* que la sección *Convai* marca todo en verde (la app también te avisa si `Config/DefaultEngine.ini`, donde el plugin guarda tu clave, está rastreado por Git).
+ En la conversación, usa la receta *MetaHuman que habla con Convai* o escribe:
#prompt[
  Haz que BP_VictoriaNew sea Victoria con Convai y prepara el jugador y la NavMesh para hablar con ella.
]
3. A continuación, dale conciencia espacial del escenario pidiendo *Zonas del nivel*:
#prompt[
  Define las zonas de este nivel (entrada, mirador norte y taller) para que Victoria pueda guiarme a ellas.
]
La app te enseña las zonas propuestas en una tarjeta editable y, al aceptar, las crea en `DBV/Zones` del Outliner.
4. Guarda el nivel, pulsa *Play* en Unreal Engine y habla por el micrófono (o pulsa #kbd("Intro") para escribir): prueba *«Sígueme»*, *«Ve al mirador norte»* o *«Llévame a la entrada»*.

#consejo[
  *Solución rápida a los 2 fallos clásicos de Convai:* (1) Si los brazos o piernas del MetaHuman salen estirados, abre `metahuman_base_skel`, activa *Show Retargeting Options*, clic derecho en `root` → *Recursively Set Translation Retargeting Skeleton*, pon `pelvis` en *Animation Scaled* y guarda. (2) Si vuelves a ensamblar el MetaHuman, su Blueprint se regenera y tendrás que repetir la configuración de Convai.
]

#guia-formador(titulo: "MetaHumans, mejor como demostración")[
  - *Hazlo como demostración en vivo de 8–10 minutos:* instalar el plugin de Convai o crear un MetaHuman desde cero tarda demasiado para 30 personas a la vez.
  - Ten preparado un nivel con un MetaHuman ensamblado (`BP_...`) y una prenda de vestido ya descargada en la Biblioteca. Enseña en vivo cómo `unreal_dress_metahuman` crea la copia segura y muestra el informe de holgura, y/o conversa 30 segundos por micrófono en *Play* con un personaje Convai pidiéndole que te lleve a una zona del nivel.
]
