# Protocolo de actualización: Unreal Engine, UEFN y Epic Games Launcher

*Pedido por el usuario el 2026-12-17, antes de la 44.10 de UEFN:* cada vez que se actualiza Unreal Engine, UEFN o el
Launcher, se hace una revisión profunda y siempre igual. Se buscan las novedades, las llamadas del MCP que antes
funcionaban y ya no, y las llamadas nuevas. Así no se improvisa.

**Regla:** no se publica una versión de la app sobre un editor actualizado sin haber pasado este protocolo con esa
versión. El resultado se apunta en `task.md`.

## 0. Cuándo se aplica

| Se ha actualizado… | Cómo se nota | Pasos |
| --- | --- | --- |
| **UEFN** (cada versión de Fortnite: 44.00, 44.10…; también los parches sin número nuevo) | Parada de servidores; el Launcher actualiza Fortnite; cambia `serverInfo.version` o `engineBranch` en `initialize` | Todos |
| **Unreal Engine** (5.x, también las previews) | El Launcher instala la versión nueva | Todos, contra cada versión que la app soporte |
| **Epic Games Launcher** | El propio Launcher se actualiza | 1, 4 (solo descubrimiento) y 6 |

Un parche dentro de la misma versión también cuenta. El 2026-12-17, la 44.00 ya había pasado de `61384392` a
`61638074` sin cambiar de número.

## 1. Leer las novedades

| Producto | Dónde |
| --- | --- |
| UEFN | Lista: `https://dev.epicgames.com/documentation/fortnite/whats-new-in-unreal-editor-for-fortnite`. Notas de cada versión: `https://dev.epicgames.com/documentation/fortnite/<NN-NN>-fortnite-ecosystem-updates-and-release-notes` (por ejemplo `44-10-…`). |
| Unreal Engine | `https://dev.epicgames.com/documentation/unreal-engine/unreal-engine-<X>-<Y>-release-notes` y el foro de anuncios. |
| Parada y fecha | Las noticias de la parada de servidores; la hora oficial, en los avisos de Epic. |

Hay que buscar en las notas y apuntar en `task.md`, con un enlace, lo que toque a la app:
- **MCP:** toolsets nuevos, herramientas que cambian, metaherramientas (`describe_toolsets`…).
- **IA:** Unreal Assistant, ACP, agentes. Se compara con `memory`: [Solape con UE 5.9].
- **Verse y Scene Graph:** lo que cambie en lo que escribe la IA o en lo que dicen las recetas.
- **Publicación:** Creator Portal, cálculo de memoria, Spatial Profiler, tamaño del proyecto, imágenes.
- **Python** (Unreal Engine): la API que valida `unreal_run_python`.
- **Lo que se quita o pasa a experimental.**

Las notas largas pueden llegar cortadas. Lo que no se haya leído literal se marca «sin verificar», y se comprueba en el
paso 3 o en el editor.

## 2. Foto del MCP, antes y después

La foto solo lee. Se guarda en `tests/fixtures/unreal-mcp/<producto>-<versión>/snapshot.json`.

```
python -I scripts/engine-update/mcp_snapshot.py snapshot tests/fixtures/unreal-mcp/uefn-44.10/snapshot.json --port 8000
```

- **Antes de actualizar**, si da tiempo, se hace la foto de la versión que se va. Si no, vale la anterior que haya, o
  una foto parcial de lo grabado: `baseline <carpeta de fixtures> <salida.json>`.
- Con Unreal Engine, una foto por versión soportada. El puerto es el de cada editor.
- La foto incluye `processId` e `instanceId` del editor, pero ninguna ruta del usuario. Se revisa antes de subirla.

## 3. Comparar

```
python -I scripts/engine-update/mcp_snapshot.py diff tests/fixtures/unreal-mcp/uefn-44.00/snapshot.json tests/fixtures/unreal-mcp/uefn-44.10/snapshot.json --out tests/fixtures/unreal-mcp/uefn-44.10/CAMBIOS.md
```

El informe busca en el código de la app qué toolsets y herramientas usa. Termina con código 1 si hay algo crítico.

| Sección del informe | Qué se hace |
| --- | --- |
| **Crítico: lo usa la app** (desaparece, cambia de tipo, pasa a obligatorio, cambia la respuesta) | Bloquea la publicación. Se corrige en `/build` con un test que lo reproduzca; si cambia un supuesto, va a `memory.md` (Lecciones). |
| Otros cambios | Se repasan: puede afectar a la IA aunque la app no lo llame (recetas, prompts). |
| **Nuevo** | Candidatos para la siguiente versión. Se apuntan en `SPECIFICATIONS.md` como pregunta (P-NN), sin construirlos aún. |
| Solo descripciones | Se leen las de las herramientas que usa la app: a veces dicen una regla nueva («Monitor Performance must still be on…»). |

La búsqueda en el código es aproximada: compara nombres entre comillas. Ante la duda, se busca con `Grep`.

## 4. Pruebas en vivo

Primero las que solo leen y después las que cambian algo, estas siempre en el proyecto de pruebas.

| Prueba (`cargo test --lib <nombre> -- --ignored --nocapture`) | Qué comprueba | Dónde |
| --- | --- | --- |
| `uefn_en_vivo` | Descubrir UEFN, su versión y el Launcher | Cualquier equipo con UEFN (también tras actualizar el Launcher) |
| `en_vivo_lista_toolsets_y_lee_actores` (`DBV_UNREAL_MCP_PORT`) | MCP de Unreal Engine | Cualquier proyecto de UE |
| `en_vivo_captura_el_viewport_y_describe_un_toolset` | Captura en UE | Cualquier proyecto de UE |
| `versiones_en_vivo` (`DBV_PROJECT`) | Control de versiones | Solo lee |
| `publicar_en_vivo` (`DBV_UEFN_PROJECT`) | Revisión de publicación completa | Solo lee; vale la isla del usuario |
| `memoria_en_vivo`, `profiler_en_vivo`, `fuentes_en_vivo` | Memoria y profiler | Solo leen |
| `imagenes_en_vivo` (`DBV_UEFN_PROJECT`) | Imágenes de la ficha | Solo lee |
| `prueba_guiada_en_vivo` (`DBV_PROFILER_PHASE`, `DBV_PROFILER_PROJECT`) | Prueba guiada del profiler, que restaura el estado | `DBVUnrealAITest`, u otro proyecto **con permiso** |
| `verse_en_vivo` | Escribe, compila y borra Verse | **Solo `DBVUnrealAITest`** |
| `generacion_en_vivo_en_prueba_unreal_59` | Kimodo | **Solo el proyecto de prueba de UE** |
| `lore_en_vivo` (`DBV_LORE_COPY`) | Reparar Lore | **Solo sobre una copia** |

Después:
- `npx vitest run` (la suite entera).
- `cargo test --lib`.
- Las evals con un modelo si ha cambiado algo que lea la IA (`scripts/eval/*`).
- Para la versión que sale, una prueba de humo en la app real: conectar, una receta y la vista Preparar publicación.

## 5. Volver a grabar lo que cambia

- Las respuestas que cambian se graban en una carpeta nueva, `tests/fixtures/unreal-mcp/<producto>-<versión>/`; la
  anterior se conserva. Se graban con solo lecturas, con `scripts/spikes/uefn-publish/record.py` o con el script de
  cada área.
- Se **anonimizan** antes de copiarlas: la isla pasa a `TestIsland`/`TestLevel`, el creador a `creator` y el jugador a
  `Player1`. No se guardan rutas personales ni nombres reales de jugadores.
- El README de la carpeta dice qué cambió respecto a la versión anterior, como el de `uefn-44.00`.
- Si cambian las definiciones de la app, se regeneran con `UPDATE_FIXTURES=1 cargo test --lib`: el fixture de las evals
  y el catálogo del manual.

## 6. Documentación y decisión

- Versiones probadas en `README.md`, `README.en.md` y el manual (temas de instalación y UEFN), en los dos idiomas donde
  los haya.
- `CHANGELOG.md` y `CHANGELOG.en.md` en [Sin publicar] si la app cambia.
- Una entrada en `task.md` con la plantilla de abajo.
- **Decisión:**
  - con algo crítico sin arreglar, no se publica;
  - si no hay nada crítico, se sigue con `/test` → `/code-simplify` → `/ship`.

### Plantilla para `task.md`

```
- **Actualización <producto> <versión> (<fecha>):** notas leídas (<enlace>); foto <ruta>, comparada con <anterior>:
  crítico <n>, otros <n>, nuevos <n>. En vivo: <pruebas> en <proyecto>. Grabado de nuevo: <ficheros>. Decisión: <…>.
  Nuevos para especificar: <P-NN>.
```
