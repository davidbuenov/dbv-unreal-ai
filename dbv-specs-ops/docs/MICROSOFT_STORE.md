# 🏬 Publicación en Microsoft Store: DBV Unreal AI

> **Estado:** ⏳ `v0.10.0` preparada para enviar (§16); `v0.9.0` publicada el 2026-12-13 (§15).  
> **Versión base:** `v0.10.0`  
> **Última revisión:** 2026-12-17  

Documento operativo: checklist accionable para empaquetar y publicar **DBV Unreal AI** en la **Microsoft Store** mediante paquetes MSIX auto-firmados por la tienda, siguiendo las lecciones y estándares de `MARKETPLACE_PUBLISHING.md`.

---

## 1. Vía elegida: MSIX subido directamente a Partner Center

Tauri v2 no genera MSIX nativamente. Se utiliza la herramienta auditada `@choochmeque/tauri-windows-bundle` integrada en el proyecto.

- **Firma de código:** La Microsoft Store firma el paquete automáticamente tras pasar la certificación. No se requiere comprar certificados comerciales Authenticode.
- **Empaquetado:** `npm run tauri:windows:build` compila la app y empaqueta el `.msixbundle` / `.msix` en `src-tauri/target/msix/`.
- **Canal único en Windows (2026-12-13):** por decisión del usuario, la Store es el único canal de Windows. La Release de GitHub solo lleva macOS y Linux, y `release.yml` ya no compila Windows.

---

## 2. Configuración e Identidad del Paquete

Archivos versionados en el repositorio:
- `src-tauri/gen/windows/bundle.config.json`
- `src-tauri/gen/windows/AppxManifest.xml.template`
- `src-tauri/gen/windows/Assets/` (Square150x150, Square44x44, StoreLogo, Wide310x150)

Identidad en `bundle.config.json`:
```json
{
  "identifier": "davidbuenov.DBVUnrealAI",
  "displayName": "dbv-unreal-ai",
  "publisher": "CN=13EE2A5D-F49E-48C9-8873-941069B15D63",
  "publisherDisplayName": "davidbuenov",
  "capabilities": {
    "general": ["internetClient"]
  }
}
```
> **Nota técnica crítica:** `displayName` se mantiene como `"dbv-unreal-ai"` para que coincida exactamente con el nombre de ejecutable producido por Cargo (`dbv-unreal-ai.exe`), evitando el error de empaquetado `Executable not found`.

---

## 3. Checklist de Envío en Partner Center

1. **Reservar nombre:** En Partner Center, crear nuevo envío como producto MSIX (nombre recomendado: *DBV Unreal AI*).
2. **Identidad del producto:** Confirmar que `Package/Identity/Name` (`davidbuenov.DBVUnrealAI`) y `Publisher` coinciden con `bundle.config.json`.
3. **Generación del paquete:**
   ```bash
   npm run tauri:windows:build
   ```
4. **Verificación de Assets (Regla Anti-Placeholder):**
   - Ejecutar `python scripts/generate-store-assets.py` para asegurar que ningún asset en `src-tauri/gen/windows/Assets/` sea un rectángulo sólido.
5. **Política de Privacidad:** Enlazar a `https://davidbuenov.github.io/dbv-unreal-ai/privacidad.html`.
6. **Ficha de Store:**
   - Copiar textos de `descripcionStore_es.md` (Español), `descripcionStore_en.md` (Inglés) y `descripcionStore_zh.md` (Chino simplificado, desde la v0.3.0). Cada idioma de la ficha necesita al menos una captura: valen las mismas de `docs/screenshots/`.
7. **Notas para la certificación:** Indicar que la conexión a Unreal Engine usa el servidor MCP local en `localhost:8000` y que la IA externa es completamente opcional y desactivada por defecto.
8. **Subir paquete y enviar a certificación.**

---

## 4. Envío de la v0.2.3 (actualización, 2026-10-29)

**Paquete generado** con `npm run tauri:windows:build`:

| Fichero | Uso |
| --- | --- |
| `src-tauri/target/msix/dbv-unreal-ai_0.2.3.0.msixbundle` | **El que se sube** a Partner Center (Paquetes) |
| `src-tauri/target/msix/dbv-unreal-ai_0.2.3.0_x64.msix` | El paquete x64 que va dentro del bundle |

**Comprobado antes de subir:**

- `Identity`: `Name="davidbuenov.DBVUnrealAI"`, `Publisher="CN=13EE2A5D-F49E-48C9-8873-941069B15D63"`, `Version="0.2.3.0"`, `x64` (coinciden con `bundle.config.json` y con el producto de Partner Center).
- Capacidades: `internetClient` y `runFullTrust` (necesaria para lanzar los agentes de IA y el `--mcp` como procesos).
- Assets de `src-tauri/gen/windows/Assets/` sin rectángulos de relleno (entre 471 y 998 colores cada uno).
- Tests: Vitest 294, Rust 177, Python y banco e2e en verde.

---

## 5. Envío de la v0.2.4 (mantenimiento y fix MCP, 2026-10-29)

**Paquete generado** con `npm run tauri:windows:build`:

| Fichero | Uso |
| --- | --- |
| `src-tauri/target/msix/dbv-unreal-ai_0.2.4.0.msixbundle` | **El que se sube** a Partner Center (Paquetes) |
| `src-tauri/target/msix/dbv-unreal-ai_0.2.4.0_x64.msix` | El paquete x64 que va dentro del bundle |

**Comprobado antes de subir:**

- `Identity`: `Name="davidbuenov.DBVUnrealAI"`, `Publisher="CN=13EE2A5D-F49E-48C9-8873-941069B15D63"`, `Version="0.2.4.0"`, `x64`.
- **Extensiones:** añadido `uap3:AppExecutionAlias` (`alias="dbv-unreal-ai"`) en `bundle.config.json` para que los agentes externos puedan arrancar el subproceso MCP vía `%LOCALAPPDATA%\Microsoft\WindowsApps\dbv-unreal-ai.exe` sin error de acceso denegado en `WindowsApps`.
- Tests: Vitest 294, Rust 179 pasando al 100%.

**Pasos en Partner Center**:
1. **Paquetes:** subir `dbv-unreal-ai_0.2.4.0.msixbundle` y retirar del envío el anterior.
2. **Novedades de esta versión:** «Corrección en la inicialización del servidor MCP propio al conectar agentes externos de IA».
3. **Enviar a certificación.**

---

## 6. Envío de la v0.3.0 (2026-11-01)

**Paquete generado** con `npm run tauri:windows:build`:

| Fichero | Uso |
| --- | --- |
| `src-tauri/target/msix/dbv-unreal-ai_0.3.0.0.msixbundle` | **El que se sube** a Partner Center (Paquetes) |
| `src-tauri/target/msix/dbv-unreal-ai_0.3.0.0_x64.msix` | El paquete x64 que va dentro del bundle |

**Comprobado antes de subir** (leyendo el `AppxManifest.xml` del `.msix`):

- `Identity`: `Name="davidbuenov.DBVUnrealAI"`, `Publisher="CN=13EE2A5D-F49E-48C9-8873-941069B15D63"`, `Version="0.3.0.0"`, `x64`.
- Capacidades `runFullTrust` e `internetClient`; alias `dbv-unreal-ai.exe` para que los agentes lancen el `--mcp`. La v0.3.0 no necesita capacidades nuevas: compilar (Live Coding, UBT) y abrir el editor son procesos que ya cubre `runFullTrust`.
- Assets sin rectángulos de relleno (`python scripts/generate-store-assets.py`: entre 471 y 998 colores).
- Tests: Rust 233, Vitest 366, Python 47, `dbv-lint`, clippy y banco e2e en verde.

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.3.0.0.msixbundle` y retirar del envío el de la 0.2.4.
2. **Fichas de Store:** actualizar español e inglés (descripción, *Novedades de esta versión* y características) y **añadir el idioma Chino (simplificado)** con `descripcionStore_zh.md` y las capturas.
3. **Notas para la certificación:** las de `descripcionStore_en.md`, que ahora explican la compilación con las herramientas de Unreal y la biblioteca en Documentos.
4. **Enviar a certificación.**

---

## 7. Envío de la v0.3.1 (2026-11-03)

**Paquete generado** con `npm run tauri:windows:build`:

| Fichero | Uso |
| --- | --- |
| `src-tauri/target/msix/dbv-unreal-ai_0.3.1.0.msixbundle` | **El que se sube** a Partner Center (Paquetes) |
| `src-tauri/target/msix/dbv-unreal-ai_0.3.1.0_x64.msix` | El paquete x64 que va dentro del bundle |

**Comprobado antes de subir** (ver el resultado real en el resumen de `/ship`):

- `Identity`: `Name="davidbuenov.DBVUnrealAI"`, `Publisher="CN=13EE2A5D-F49E-48C9-8873-941069B15D63"`, `Version="0.3.1.0"`, `x64`.
- Capacidades `runFullTrust` e `internetClient` y alias `dbv-unreal-ai.exe`, como en la 0.3.0. La 0.3.1 no declara capacidades nuevas: las imágenes pegadas se escriben en la carpeta temporal del usuario (`%TEMP%\dbv-unreal-ai-clipboard`, hasta 20 ficheros).
- Assets sin rectángulos de relleno (`python scripts/generate-store-assets.py`: entre 471 y 998 colores).
- Tests: Rust 235, Vitest 371, Python y banco e2e en verde, clippy limpio.
- **Sin probar en la ventana real del MSIX:** (1) arrastrar y soltar ficheros sobre la conversación (la 0.3.1 desactiva `dragDropEnabled` de Tauri para que llegue el `drop` HTML5); (2) pegar una imagen con `Ctrl+V` y comprobar que se guarda en la carpeta temporal y que Tripo puede usarla (el MSIX virtualiza algunas escrituras en `AppData`; ver REJECTED-06). Conviene probar las dos con el MSIX instalado antes de enviar.

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.3.1.0.msixbundle` y retirar del envío el de la 0.3.0.
2. **Fichas de Store:** actualizar *Novedades de esta versión* en español (`descripcionStore_es.md`), inglés (`descripcionStore_en.md`) y chino simplificado (`descripcionStore_zh.md`), y la característica 17 y la viñeta de pegar imágenes. Las capturas no cambian.
3. **Notas para la certificación:** las de `descripcionStore_en.md`, que ahora explican también dónde se guardan las imágenes pegadas.
4. **Enviar a certificación.**

---

## 8. Envío de la v0.5.0 (2026-11-10)

> ⚠️ **REQ-90 sigue abierto.** La spec dice que la v0.5.0 no se publica en la Store sin la matriz de 12 casos de ropa ejecutada con la app instalada (MSIX), un juego empaquetado y un vídeo de pasarela. **No se ha ejecutado.** El paquete y la ficha están preparados, pero enviar a certificación es una decisión de la persona responsable sabiendo que ese criterio sigue sin cumplirse (las camisetas y pantalones ceñidos son experimentales y la ficha lo dice).

**Paquete:** `npm run tauri:windows:build` genera `src-tauri/target/msix/dbv-unreal-ai_0.5.0.0.msixbundle` (el que se sube a Partner Center) y el `.msix` x64 que lleva dentro. Antes de subirlo: comprobar `Identity` (`davidbuenov.DBVUnrealAI`, `CN=13EE2A5D-F49E-48C9-8873-941069B15D63`, `Version="0.5.0.0"`, `x64`) y `python scripts/generate-store-assets.py` (assets sin rectángulos de relleno).

**Capacidades:** sin cambios (`runFullTrust` e `internetClient`). La caja negra solo lee el juego del usuario y escribe en `Saved/DBVUnrealAI/Sessions/` de su proyecto de Unreal, sin red.

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.5.0.0.msixbundle` y retirar del envío el de la 0.3.1 (o el último enviado).
2. **Fichas de Store:** pegar *Novedades de esta versión*, la descripción, las características y las notas para la certificación de `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md` (ya actualizadas a la v0.5.0).
3. **Capturas:** conviene añadir una de la caja negra (botón y panel de grabación) y renovar las que muestren la versión anterior.
4. **Enviar a certificación.**

## 9. Envío de la v0.5.1 (2026-11-12)

> ⚠️ **REQ-90 sigue abierto**, igual que en la v0.5.0: la matriz de 12 casos de ropa con la app instalada no se ha ejecutado. En vivo solo se ha probado un vestido sobre `f_med_nrw` (Victoria). Enviar es decisión de la persona responsable sabiendo que ese criterio sigue sin cumplirse.

**Paquete:** `src-tauri/target/msix/dbv-unreal-ai_0.5.1.0.msixbundle` (generado con `npm run tauri:windows:build`). Identidad comprobada: `davidbuenov.DBVUnrealAI`, `CN=13EE2A5D-F49E-48C9-8873-941069B15D63`, `Version="0.5.1.0"`, `x64`; capacidades sin cambios (`runFullTrust`, `internetClient`).

**Fichas:** `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md` tienen ahora cada campo en su propio bloque de código (las 20 características y las 7 palabras clave, una por bloque), con el número de caracteres y el límite del formulario al lado. Abiertas en DBV MD Reader, se copian con el botón del bloque. Cambian *Novedades de esta versión*, la característica de MetaHumans de la descripción y una nota nueva para la certificación (vestir crea assets en el proyecto del usuario y una copia del Blueprint, todo local).

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.5.1.0.msixbundle` y retirar del envío el anterior.
2. **Fichas de Store** (español, inglés y chino): pegar *Novedades de esta versión* y la *Descripción*. El resto de campos no cambia, salvo que se quiera repasar.
3. **Notas para la certificación:** pegar las de `descripcionStore_en.md` (un solo campo por envío).
4. **Capturas (opcional):** una del vestido sobre un MetaHuman.
5. **Enviar a certificación.**

## 10. Envío de la v0.6.0 (2026-11-14)

> ⚠️ **REQ-90 sigue abierto** (la matriz de ropa con la app instalada no se ha ejecutado). Esta versión corrige además el `os error 17` que un usuario de la Store tenía al conectar una IA: conviene enviarla para que le llegue.

**Paquete:** `src-tauri/target/msix/dbv-unreal-ai_0.6.0.0.msixbundle` (generado con `npm run tauri:windows:build`). Identidad comprobada en el `AppxManifest.xml`: `davidbuenov.DBVUnrealAI`, `CN=13EE2A5D-F49E-48C9-8873-941069B15D63`, `Version="0.6.0.0"`, `x64`; capacidades sin cambios (`runFullTrust`, `internetClient`).

**Fichas:** en `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md` cambian *Novedades de esta versión* (v0.6.0), la *Descripción* (UE 5.8 y 5.9, Cursor y OpenCode, autonomía, splats con el plugin de Epic), las características 1, 3 y la de Gaussian Splatting, la *Descripción corta* y una nota nueva para la certificación (en 5.9 la app usa las herramientas que publica el propio editor, también las de Unreal Canvas, sin generar contenido a través de Canvas). Todo va en bloques de código con su recuento de caracteres.

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.6.0.0.msixbundle` y retirar del envío el anterior.
2. **Fichas de Store** (español, inglés y chino): pegar *Novedades de esta versión*, la *Descripción*, la *Descripción corta* y las características 1, 3 y 6.
3. **Notas para la certificación:** pegar las de `descripcionStore_en.md` (un solo campo por envío).
4. **Enviar a certificación.**

## 11. Envío de la v0.6.1 (2026-11-15)

> ⚠️ **REQ-90 sigue abierto** (la matriz de ropa con la app instalada). Esta versión es la que necesitaba el amigo del usuario: con la v0.6.0, un proyecto asociado a un motor por GUID decía «no hay una instalación de Unreal {GUID}» sin salida.

**Paquete:** `src-tauri/target/msix/dbv-unreal-ai_0.6.1.0.msixbundle` (9,57 MB, generado con `npm run tauri:windows:build`). Identidad comprobada en el `AppxManifest.xml`: `davidbuenov.DBVUnrealAI`, `CN=13EE2A5D-F49E-48C9-8873-941069B15D63`, `Version="0.6.1.0"`, `x64`; capacidades sin cambios (`runFullTrust`, `internetClient`). Lleva `unreal-plugin-bin/5.8` y `5.9` (las DLL del plugin C++; el paquete crece 0,9 MB).

**Fichas:** en `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md` cambian:

- *Novedades de esta versión* (v0.6.1);
- una línea de Fab en la *Descripción*;
- la característica 15 («Contenido de Fab con miniatura y enlace, solo gratis o tuyo», en lugar de los atajos);
- tres puntos nuevos en las *Notas para la certificación*: la sesión de Fab es la del editor y nunca se compra nada, el registro de Windows solo se lee, y «Preparar» copia DLL del plugin en el proyecto del usuario.

Todo va en bloques de código con su recuento de caracteres, recalculado.

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.6.1.0.msixbundle` y retirar del envío el anterior.
2. **Fichas de Store** (español, inglés y chino): pegar *Novedades de esta versión*, la *Descripción* y la característica 15.
3. **Notas para la certificación:** pegar las de `descripcionStore_en.md` (un solo campo por envío; ahora tienen 3.504 caracteres).
4. **Enviar a certificación.**

## 12. Envío de la v0.6.2 (2026-11-15)

> ⚠️ **Arreglo urgente de la v0.6.1.** Con la v0.6.1 de la Store, Claude Code y Codex no arrancan en los equipos con Node.js en su carpeta por defecto (`C:\Program Files\nodejs`): «"C:\Program" no se reconoce como un comando interno o externo». Lo detectó Victor Osuna con la versión recién aprobada. **REQ-90 sigue abierto.**

**Paquete:** `src-tauri/target/msix/dbv-unreal-ai_0.6.2.0.msixbundle` (9,59 MB, generado con `npm run tauri:windows:build`). Identidad comprobada en el `AppxManifest.xml`: `davidbuenov.DBVUnrealAI`, `CN=13EE2A5D-F49E-48C9-8873-941069B15D63`, `Version="0.6.2.0"`, `x64`; capacidades sin cambios (`runFullTrust`, `internetClient`). Lleva los mismos `unreal-plugin-bin/5.8` y `5.9`; los plugins de Unreal siguen en `0.6.1`.

**Fichas:** en `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md` solo cambia *Novedades de esta versión*: una línea de la v0.6.2 delante de las de la v0.6.1, con el recuento recalculado. La descripción, las características y las notas para la certificación no cambian.

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.6.2.0.msixbundle` y retirar del envío el anterior.
2. **Fichas de Store** (español, inglés y chino): pegar *Novedades de esta versión*.
3. **Enviar a certificación.**

## 13. Envío de la v0.7.0 (2026-11-20)

> ⚠️ **REQ-90 sigue abierto** (la matriz de ropa con la app instalada). Esta versión trae **UEFN y Verse** y corrige que «Preparar» dejara el proyecto sin el código del plugin C++ con la instalación de la Store (lo vio el usuario en otros equipos).

**Paquete:** `src-tauri/target/msix/dbv-unreal-ai_0.7.0.0.msixbundle` (9,41 MB, generado con `npm run tauri:windows:build`). Identidad comprobada en el `AppxManifest.xml` del `.msix`: `davidbuenov.DBVUnrealAI`, `CN=13EE2A5D-F49E-48C9-8873-941069B15D63`, `Version="0.7.0.0"`, `x64`; capacidades sin cambios (`runFullTrust`, `internetClient`) y alias `dbv-unreal-ai.exe`. Lleva `unreal-plugin/` completo (con `DBVUnrealAICpp/Source/`) y `unreal-plugin-bin/5.8` y `5.9`; los plugins de Unreal siguen en `0.6.1`.

**Capacidades:** no hacen falta nuevas. UEFN se lanza por el enlace `com.epicgames.launcher://` (lo abre el sistema), el MCP de UEFN va por `localhost:8000` y UEFNKit lo ejecuta `powershell.exe` como proceso hijo, que cubre `runFullTrust`.

**Riesgo para la certificación (política 10.2.2, código descargado):** la app descarga, **solo a petición del usuario**, dos cosas de GitHub: la skill de Verse de Epic (Markdown, documentación para la IA) y el script de PowerShell UEFNKit de Epic, que **ejecuta** sobre los proyectos UEFN del usuario. UEFNKit va fijado a un commit revisado y se comprueba su `sha256` antes de guardarlo y ejecutarlo; no cambia la funcionalidad de la app, es una herramienta oficial de Epic que el usuario elige usar. Las notas para la certificación lo explican. Si la certificación lo rechaza, la salida más sencilla es un parche que, en la versión de la Store, abra el repositorio de UEFNKit en el navegador en lugar de descargarlo.

**Riesgo del MSIX sin probar:** UEFNKit se guarda en `%APPDATA%\com.davidbuenov.dbv-unreal-ai\UEFNKit\431cf6c\` y el MSIX virtualiza esa escritura (lección del 2026-10-31). Como `powershell.exe` es proceso hijo de la app, corre dentro del paquete y debería ver la misma copia virtualizada. No se ha comprobado con el MSIX instalado: conviene probar «Hacer una copia de pruebas» con la app de la Store antes de anunciarlo.

**Fichas:** en `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md` cambian:

- *Novedades de esta versión*: solo la v0.7.0 (ES 877, EN 825, ZH 400 de 1500);
- la *Descripción*: «y para UEFN con Verse» en la primera frase y una viñeta nueva de UEFN y Verse tras la de comunicación con Unreal;
- la característica 14 («UEFN y Verse: la IA escribe, compila y prueba tu código Verse», en lugar de los atajos globales);
- la palabra clave 7 (`UEFN Verse`, en lugar de `Game Development`);
- la *Descripción corta* (menciona UEFN con Verse);
- cinco puntos nuevos en las *Notas para la certificación* (UEFN, código Verse, skill de Verse, UEFNKit y el código del plugin C++). Ahora tienen 5.074 caracteres en inglés; si Partner Center pone un límite menor, se pueden quitar puntos de versiones anteriores.

Todo va en bloques de código con su recuento de caracteres, recalculado.

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.7.0.0.msixbundle` y retirar del envío el anterior.
2. **Fichas de Store** (español, inglés y chino): pegar *Novedades de esta versión*, la *Descripción*, la *Descripción corta*, la característica 14 y la palabra clave 7.
3. **Notas para la certificación:** pegar las de `descripcionStore_en.md` (un solo campo por envío).
4. **Capturas (recomendado):** una de la vista Proyecto con un proyecto UEFN y otra de la tarjeta «Verse» con un error corregido.
5. **Enviar a certificación.**

## 14. Envío de la v0.8.0 (2026-11-30)

> ⚠️ **REQ-90 sigue abierto** (la matriz de ropa con la app instalada). Esta versión trae **animaciones a partir de texto con el Kimodo de Epic** (UE 5.9) e importarlas en la 5.8.4 o la 5.9.

**Paquete:** `src-tauri/target/msix/dbv-unreal-ai_0.8.0.0.msixbundle` (9,58 MB, generado con `npm run tauri:windows:build`). Identidad comprobada en el `AppxManifest.xml` del `.msix`: `davidbuenov.DBVUnrealAI`, `CN=13EE2A5D-F49E-48C9-8873-941069B15D63`, `Version="0.8.0.0"`, `x64`; capacidades sin cambios (`runFullTrust`, `internetClient`) y alias `dbv-unreal-ai.exe`. Lleva `animation.py` y el toolset en `0.8.0`. El toolset de Python pasa a `0.8.0` (trae `animation.py`); el plugin C++ sigue en `0.6.1` con los mismos binarios de `unreal-plugin-bin/5.8` y `5.9`.

**Capacidades:** no hacen falta nuevas. La generación la hace el plugin Kimodo de Epic dentro del editor del usuario; la app solo habla con el editor por `localhost` (MCP) y guarda el FBX en su biblioteca. El modelo lo descarga el propio plugin de Epic desde Hugging Face, no la app.

**Riesgo para la certificación:** bajo. No hay código descargado ni ejecutado por la app. El token de Hugging Face lo pega el usuario en el editor; la app no lo pide, no lo guarda y lo oculta si aparece en el log. «Preparar con Kimodo» toca el `.uproject` y el `.ini` de usuario del proyecto de Unreal, siempre con confirmación y con «Revertir».

**Riesgo del MSIX sin probar:** la exportación usa una carpeta temporal del sistema (`%TEMP%\dbv_animation_export_…`) que el editor de Unreal escribe y la app lee. La app crea la carpeta y el editor (fuera del paquete) escribe el FBX dentro. Si el MSIX virtualiza esa ruta de `AppData\Local` (lección del 2026-10-31), el editor no vería la carpeta de la app. No se ha comprobado con la app de la Store: conviene generar una animación con el MSIX instalado antes de anunciarlo.

**Fichas:** en `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md` cambian:

- *Novedades de esta versión*: solo la v0.8.0 (ES 866, EN 850, ZH 377 de 1500);
- la *Descripción*: una viñeta nueva de animaciones con Kimodo tras la de UEFN y Verse;
- la característica 13 («Animaciones a partir de texto con Kimodo en Unreal Engine 5.9», en lugar del Centro de Ayuda con F1);
- la *Descripción corta* (menciona las animaciones a partir de texto);
- un punto nuevo en las *Notas para la certificación* sobre Kimodo y el token. Tienen ahora 5.848 caracteres en inglés; si Partner Center pone un límite menor, se pueden quitar puntos de versiones anteriores.

Todos los recuentos se han recalculado (algunos de la v0.7.0 estaban mal).

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.8.0.0.msixbundle` y retirar del envío el anterior.
2. **Fichas de Store** (español, inglés y chino): pegar *Novedades de esta versión*, la *Descripción*, la *Descripción corta* y la característica 13.
3. **Notas para la certificación:** pegar las de `descripcionStore_en.md` (un solo campo por envío).
4. **Capturas (recomendado):** la pestaña «Animaciones» de la Biblioteca y la sección Kimodo de la vista Proyecto.
5. **Enviar a certificación.**

## 15. Envío de la v0.9.0 (2026-12-13)

**Paquete:** `src-tauri/target/msix/dbv-unreal-ai_0.9.0.0.msixbundle` (10,1 MB, generado con `npm run tauri:windows:build`). Comprobado dentro del `.msix`: identidad `davidbuenov.DBVUnrealAI`, `Version="0.9.0.0"`, `x64`; capacidades sin cambios (`runFullTrust`, `internetClient`); alias `dbv-unreal-ai.exe`; toolset de Python `0.9.0`, y DLL del plugin C++ para la 5.8 (`BuildId` 55116800) y la 5.9 final (61469031).

**Capacidades:** no hacen falta nuevas. La app lee un fichero más del Epic Games Launcher (`installations.jsonl`), solo para saber dónde están UEFN y los motores, y guarda la carpeta elegida a mano en `Documentos/DBV Unreal AI/uefn.json`.

**Sin probar:** la app 0.9.0 instalada desde el MSIX y exportar una animación con ella (riesgo de §14).

**Fichas** (español, inglés y chino): cambian *Novedades de esta versión* (ES 907, EN 904, ZH 421 de 1500) y los textos que nombraban la 5.9 Preview o los tres temas antiguos.

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.9.0.0.msixbundle` y retirar el anterior.
2. **Fichas de Store:** pegar los textos de `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md`.
3. **Notas para la certificación:** pegar las de `descripcionStore_en.md`.
4. **Enviar a certificación.**

**Enviada a certificación el 2026-12-13** (envío 12); aprobada y publicada el mismo día. El agente rellenó el borrador desde Chrome y el usuario pulsó «Enviar para certificación».

- **Cambiado en las tres fichas:** novedades, descripción, descripción corta y características 1 y 13. La descripción y la característica 13 no incluían Kimodo, pendiente desde la v0.8.0.
- **Notas para la certificación:** resumidas (2724 caracteres; el campo admite 6000), con el enlace al código. Se editan en «Información adicional sobre pruebas».
- **Sin cambiar:** las 8 capturas en español son del 2026-10-27; conviene hacer nuevas con la 0.9.0.

---

## 16. Envío de la v0.10.0 (2026-12-17)

**Paquete:** `src-tauri/target/msix/dbv-unreal-ai_0.10.0.0.msixbundle` (10,6 MB, generado con `npm run tauri:windows:build` el 2026-12-17). Comprobado dentro del `.msix`: identidad `davidbuenov.DBVUnrealAI`, `Version="0.10.0.0"`, `x64`; capacidades sin cambios (`runFullTrust`, `internetClient`); alias `dbv-unreal-ai.exe`; toolset de Python `0.9.0` (no cambia en esta versión) y plugin C++ `0.6.1`.

**Capacidades:** no hacen falta nuevas. Para publicar una isla, la app escribe solo en la carpeta `dbv-unreal-ai/publish/` del proyecto UEFN (ficha, progreso de la guía, tamaño guardado, estado previo del profiler e imágenes aprobadas) y abre al protocolo `asset` únicamente esa carpeta, para enseñar las imágenes. La prueba de rendimiento cambia, con permiso, qué mide el profiler de UEFN y lo restaura.

**Fichas** (español, inglés y chino): cambian *Novedades de esta versión* (ES 906, EN 895, ZH 400 de 1500) y la descripción, con una línea nueva sobre publicar islas de UEFN (ES 4426, EN 4288, ZH 2026 de 10000). Las 20 características no cambian.

**Notas para la certificación:** una línea nueva sobre publicar islas (qué escribe la app y que no publica nada; ES 3462, EN 3125 de 6000).

**Pasos en Partner Center:**
1. **Paquetes:** subir `dbv-unreal-ai_0.10.0.0.msixbundle` y retirar el anterior.
2. **Fichas de Store:** pegar *Novedades* y *Descripción* de `descripcionStore_es.md`, `descripcionStore_en.md` y `descripcionStore_zh.md`.
3. **Notas para la certificación:** pegar las de `descripcionStore_en.md` en «Información adicional sobre pruebas».
4. **Enviar a certificación** (lo pulsa el usuario).

- **Sin cambiar:** las 8 capturas en español siguen siendo del 2026-10-27; la vista «Preparar publicación» sería una buena captura nueva.
