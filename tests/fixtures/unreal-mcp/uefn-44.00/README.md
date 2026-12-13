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
