# Respuestas grabadas del editor real (UEFN 44.10)

Grabadas el 2026-12-17 con el protocolo de actualización (`dbv-specs-ops/docs/UPDATE_PROTOCOL.md`), con solo lecturas,
contra una isla abierta. Servidor `6.0.0-61568780`, rama `//Fortnite/Release-44.10`. Sin rutas ni nombres personales.

- `snapshot.json`: foto completa del MCP (106 toolsets, 1663 herramientas) con `scripts/engine-update/mcp_snapshot.py`.
- `CAMBIOS.md`: comparación con `../uefn-44.00/snapshot.json`.
- `list_toolsets.response.json` y `tools_list.response.json`: para el test de que el prompt solo cita toolsets que existen.

Lo que tocó a la app:

- **`ConsoleToolset.LogsToolset` pasa a `Engine.LogSubsystem`**, con las mismas herramientas y parámetros (ya era el
  nombre de UE 5.9.0). La app lo busca con los dos nombres. Además mandaba `category` en vez de `logCategory`: el editor
  lo rechaza («unrecognized parameter(s) [category]», visto en vivo). Arreglado. El diff sigue listándolo como crítico
  porque compara nombres: está resuelto.
- **`EditorToolset.EditorAppToolset.ShowObject`** (nueva): `object.refPath`; encuadra un actor o enseña un asset. La
  usa «Enséñamelo»; los grupos por actor del cálculo de memoria traen esa ruta en `id`.
- **`ValkyrieProjectSize`**: `FetchProjectSizeStats` añade `sizeSource`; nuevas `GetProjectSizeSource` y
  `SetProjectSizeSource` (`Uploaded` por defecto, o `Staged`: lo que mandaría la próxima subida; vuelve a `Uploaded` al
  cerrar el proyecto). No rompe nada.
- El cálculo de memoria se lanza desde el editor sin partida (`Project > Launch Memory Calculation`; también la pestaña
  Map Memory). Corregido el mensaje de la app, que mandaba a subir una versión privada.
- Sin cambios en lo que usa la app: `MemoryCalculationToolset`, `ProfilerToolset`, `SceneCaptureToolset`,
  `AssetToolset`, `VerseSourceEditorSubsystem`, `SessionToolset`. Pruebas en vivo en verde: `uefn_en_vivo`,
  `publicar_en_vivo`, `memoria_en_vivo`, `profiler_en_vivo`, `fuentes_en_vivo`, `imagenes_en_vivo`, `ensenar_en_vivo`.
