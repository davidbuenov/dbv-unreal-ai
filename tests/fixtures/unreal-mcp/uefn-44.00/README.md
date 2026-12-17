# Respuestas grabadas del editor real (UEFN 44.00)

Grabadas el 2026-12-13 (P-40) contra `DBVUnrealAITest`, en `127.0.0.1:8000/mcp`. Son la entrada de los tests de REQ-142.

- `initialize.response.json`: a diferencia de la 43.10, `serverInfo` trae versión (`6.0.0-61384392`) y `_meta` dice la
  rama (`//Fortnite/Release-44.00`).
- `tools_list.response.json`: metaherramientas en plural, como en UE 5.9 (`describe_toolsets`, `describe_tools`).
- `list_toolsets.response.json`: los 97 toolsets. Ya no están `VerseToolset`, `EntityToolset`, `PrefabToolset` ni
  `DeviceToolset`; los sustituyen `SolarisEditor.VerseSourceEditorSubsystem`, `EntityEditor.SceneGraphEditorSubsystem` y
  `CreativeDeviceTools.CreativeDeviceSubsystem`. Este último ya no coloca dispositivos: se hace con
  `LevelToolset.AddToSceneFromAsset`.
- `call_tool.VerseSourceEditorSubsystem.*`: las mismas herramientas, argumentos y respuestas que `VerseToolset` en la
  43.10 (`BuildAll` devuelve una lista; vacía = compila).
- `call_tool.VerseSourceEditorSubsystem.BuildAll.busy`: **nuevo**. Tras una compilación, el editor rechaza las llamadas
  durante unos segundos (hasta 35 s en la prueba): «Not run: the Unreal Editor is running a slow task…». Dice que no ha
  cambiado nada, así que se reintenta.

Rutas y carpetas del usuario anonimizadas. No contienen claves ni datos personales.

## Publicación de islas (S193, P-43 y P-44, 2026-12-17)

Grabadas contra la isla del usuario con solo lecturas (`scripts/spikes/uefn-publish/record.py`), anonimizadas: la isla
pasa a `TestIsland`/`TestLevel`, el creador a `creator` y el jugador a `Player1`. Son la entrada de REQ-152, REQ-153 y REQ-157.

- `describe_toolsets.*` (con esquemas): `ValkyrieProjectSize`, `MemoryCalculationToolset`, `ProfilerToolset`,
  `AssetToolset` y `SceneCaptureToolset`.
- `FetchProjectLimits`: tamaños en bytes salvo `individualFileSizeKb`.
- `ListResults` / `GetSummary`: un resultado por versión, el más nuevo primero, con `resultTime`, `bWithinBudget` y
  `bIsRecalculating`. `ListSamples` da los peores puntos con `location`; `ListPackageGroups` agrupa por `Actor` o
  `AssetType`. **`exclusiveBytes` sale 0** en los grupos de la prueba: lo que se liberaría no siempre se sabe.
- `FetchProjectSizeStats` (sin `bRefresh`): responde al momento con el último cálculo, `lastUploaded` y un módulo por
  proyecto o dependencia. El tamaño se cuenta por paquetes de contenido: `dbv-unreal-ai/` no entra (P-44.5).
- Profiler: `GetSamplingStatus`, `GetMonitorPerformanceEnabled` (**estaba activo**), `ListSources` (dos fuentes: la
  captura de la publicación, local y sin vida, y un cliente remoto con 3 de 18 métricas activas), `ListMetrics`,
  `GetMetricStats` (mediana 11,3 ms pero 3.196 de 8.744 muestras fuera de 16,7 ms y un máximo de 1,43 s) y
  `GetMetricHotspots` (una sola celda: el jugador no se movió; `sampledBounds` de 100 cm).
- `ValidateAssets` del nivel: sin errores. `DescribeMode` usa `mode`, no `name` (la respuesta de error no se grabó).
- `ListEditorViewports`: el viewport mide **1282×554**. `CaptureEditorViewport` captura a ese tamaño, así que para la
  ficha se usa `CaptureActiveEditorView` con `options.width`/`height`, limitado por `r.SceneCaptureToolset.MaxResolution`.
- `call_tool.SceneCaptureToolset.CaptureActiveEditorView.4k`: pedida a 3840×2160 en modo `Lit`, **sale a 3840×2160**
  (`metadata.path: Offscreen`), en PNG RGBA de 16,7 MB, sin iconos ni rejilla del editor. La imagen real se ha
  sustituido por un PNG de 1×1: los tests no deben fiarse del tamaño de los bytes, sino de `width`/`height`.
- `ValidateAssets` **no acepta carpetas** (`.folder`: «Asset or folder does not exist»): hay que listar antes con
  `FindAssets` (`.all`, 81 assets de la isla, rutas `/<isla>/<nombre>.<nombre>`) y validar la lista (`.project`, 3,6 s):
  un aviso real de carga en el nivel `Race` (`HotfixVolumePlacement` con comillas tipográficas).
- `call_tool.NoToolset.Foo.missing`: texto de UEFN con un toolset que no existe («Toolset '…' not found»).
- `FindAssets.textures` (filtro `assetType` `/Script/Engine.Texture2D`, 30 texturas) y `GetAssetTags.logo`: la textura
  trae `Dimensions` (`1440x608`), `PowerOfTwoMode` (`None`), `MipGenSettings` (`TMGS_NoMipmaps`) y en
  `AssetImportData` el fichero de origen (aquí, el logotipo de la ficha en `dbv-unreal-ai/publish/`, importado al
  juego). En la isla del usuario, 23 de 30 no eran potencia de 2: 22 con `StretchToPowerOfTwo` (el *Fix* que hizo a
  mano) y esta sin arreglar.
