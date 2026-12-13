# Respuestas grabadas del editor real (UE 5.9.0 final)

Grabadas el 2026-12-13 (P-41) contra `PruebaUnreal59`, con la 5.9.0-61469031. Las de la Preview siguen en `ue-5.9/`.

- `list_toolsets`: 147 toolsets (la Preview, 119). Desaparece el plugin `ConsoleToolset`: sus dos toolsets son ahora
  `Engine.ConsoleSubsystem` y `Engine.LogSubsystem`, con las mismas herramientas.
- Nuevos: `Kimodo.KimodoScriptingSubsystem`, `AnimGenOffline.*`, `IKRigEditor.*` y `PerfToolset.MemoryToolset`, entre otros.
- `ShellToolset.ShellToolset` lanza programas y comandos del sistema (`accessMode: execute`): la app siempre lo pregunta,
  salvo en autonomía *Total*.
- Como UEFN 44, rechaza las llamadas («Not run: the Unreal Editor is running a slow task…») mientras está ocupado,
  también `list_toolsets` recién abierto.
