// =============================================================================
// DBV Unreal AI — Diagnóstico y preparación de un proyecto de Unreal
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-04, REQ-05, REQ-87
//
// Qué hace falta para que un proyecto hable con la IA (verificado en DBVMCPFirst y en las
// lecciones de MCPCLiente):
//   1. Plugins activos en el `.uproject`: ModelContextProtocol, ToolsetRegistry,
//      PythonScriptPlugin y los toolsets de Epic que exponen las >100 herramientas reales
//      (EditorToolset, AutomationTestToolset, SlateInspectorToolset).
//   2. «Auto Start Server» en los ajustes DEL USUARIO (Saved/Config/<Plataforma>Editor/
//      EditorPerProjectUserSettings.ini): no es un ajuste del `.uproject` y Epic lo trae apagado.
//   3. El toolset de DBV Unreal AI en `Plugins/` (variante Python o C++).
//
// Reglas: el plan se calcula sin escribir nada y se enseña como diff; aplicar guarda antes
// una copia de seguridad fuera del proyecto; revertir deja los ficheros byte a byte como
// estaban. Nunca se escribe fuera de la carpeta del proyecto.

use std::path::{Component, Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::discovery::{self, EngineInstall, McpSettings, UProject};
use super::{ini, io_error, UnrealError};

/// Plugins de Epic que la preparación activa.
pub const REQUIRED_PLUGINS: [&str; 6] = [
    "ModelContextProtocol",
    "ToolsetRegistry",
    "PythonScriptPlugin",
    "EditorToolset",
    "AutomationTestToolset",
    "SlateInspectorToolset",
];
/// Solo en proyectos con C++: compilar con Live Coding desde la app (REQ-22).
pub const CPP_PLUGINS: [&str; 1] = ["LiveCodingToolset"];

/// Plugins de Epic para vestir a un MetaHuman desde la app (REQ-87): `GeometryScripting` (ajuste de la prenda a los
/// huesos), `ChaosClothAssetToolset` (tela de faldas y vestidos) y `PythonFoundationPackages` (`numpy` y `Pillow`
/// para el cálculo, P-19; el primer arranque necesita red). Son experimentales y no existen en todos los motores:
/// solo se piden los que el motor del proyecto trae, y los que se añaden entran como «solo Editor» (D66, igual que
/// los plugins propios desde la v0.4.1) para no empaquetarlos en Android/VR.
pub const DRESSING_PLUGINS: [&str; 3] = ["GeometryScripting", "ChaosClothAssetToolset", "PythonFoundationPackages"];

/// Carpetas de un plugin que nunca contienen otro `.uplugin`: no se recorren al buscarlos en el motor.
const PLUGIN_HEAVY_DIRS: [&str; 6] = ["Content", "Source", "Binaries", "Intermediate", "Resources", "Config"];

/// De `names`, los plugins cuyo `.uplugin` existe bajo `Engine/Plugins` del motor `engine_root`. Un solo recorrido,
/// con tope de profundidad, para que el diagnóstico no se note. @spec REQ-87
pub fn engine_plugins_present(engine_root: &Path, names: &[&'static str]) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = Vec::new();
    let walker = walkdir::WalkDir::new(engine_root.join("Engine").join("Plugins"))
        .max_depth(6)
        .into_iter()
        .filter_entry(|e| !(e.file_type().is_dir() && PLUGIN_HEAVY_DIRS.iter().any(|d| e.file_name() == *d)));
    for entry in walker.filter_map(Result::ok).filter(|e| e.file_type().is_file()) {
        let file = entry.file_name().to_string_lossy();
        if let Some(name) = names.iter().find(|n| file.eq_ignore_ascii_case(&format!("{n}.uplugin"))) {
            if !found.contains(name) {
                found.push(name);
            }
        }
        if found.len() == names.len() {
            break;
        }
    }
    names.iter().copied().filter(|n| found.contains(n)).collect()
}

/// Plugins que solo se piden desde UE 5.9, y solo si el motor los trae: `AllToolsets` evita el fallo conocido de Epic
/// en 5.9 (el MCP activo con los toolsets apagados). @spec REQ-110
pub const UE59_PLUGINS: [&str; 1] = ["AllToolsets"];

/// Plugins que dependen del motor y que este trae: los de vestir y, desde 5.9, los de [`UE59_PLUGINS`] (ninguno si no
/// se conoce el motor). Un solo recorrido del motor. @spec REQ-87, REQ-110
fn engine_plugins(engine: Option<&EngineInstall>) -> Vec<&'static str> {
    engine
        .map(|e| {
            let mut wanted: Vec<&'static str> = DRESSING_PLUGINS.to_vec();
            if (e.major, e.minor) >= (5, 9) {
                wanted.extend_from_slice(&UE59_PLUGINS);
            }
            engine_plugins_present(Path::new(&e.root), &wanted)
        })
        .unwrap_or_default()
}

/// Plugins de Fab (REQ-108): el plugin C++ los usa para la sesión y la descarga. Vienen activos por defecto en el motor,
/// así que solo cuentan como pendientes si el `.uproject` los DESACTIVA (no se añaden a todos los proyectos).
pub const FAB_PLUGINS: [&str; 2] = ["Fab", "EOSShared"];

/// Los de [`FAB_PLUGINS`] que el proyecto desactiva a mano. @spec REQ-108
fn disabled_fab_plugins(project: &UProject) -> Vec<&'static str> {
    let disabled = FAB_PLUGINS.iter().copied().filter(|name| project.plugins.iter().any(|p| p.name == *name && !p.enabled)).collect();
    disabled
}

/// Plugins de Epic que traía la Preview de la 5.9 y quitó la final. Un proyecto que los tenga activos abre con un aviso y,
/// si tiene C++, no compila: el «Yes» del editor los desactiva solo en memoria. @spec REQ-143
pub const RETIRED_PLUGINS: [&str; 1] = ["ConsoleToolset"];

/// Los de [`RETIRED_PLUGINS`] que el proyecto tiene activos y su motor (5.9 o posterior) no trae.
fn retired_plugins(project: &UProject, engine: Option<&EngineInstall>) -> Vec<&'static str> {
    let active: Vec<&'static str> = RETIRED_PLUGINS.into_iter().filter(|name| project.plugins.iter().any(|p| p.name == *name && p.enabled)).collect();
    match engine.filter(|e| (e.major, e.minor) >= (5, 9) && !active.is_empty()) {
        Some(engine) => {
            let present = engine_plugins_present(Path::new(&engine.root), &active);
            active.into_iter().filter(|name| !present.contains(name)).collect()
        }
        None => Vec::new(),
    }
}

/// Plugins que necesita este proyecto.
fn required_plugins(has_cpp: bool, dressing: &[&'static str]) -> Vec<&'static str> {
    let mut plugins = REQUIRED_PLUGINS.to_vec();
    if has_cpp {
        plugins.extend_from_slice(&CPP_PLUGINS);
    }
    plugins.extend_from_slice(dressing);
    plugins
}
/// Plugin de solo contenido con el toolset en Python.
pub const PYTHON_PLUGIN: &str = "DBVUnrealAI";
/// Plugin C++ (registra el toolset desde C++ y delega en el paquete Python).
pub const CPP_PLUGIN: &str = "DBVUnrealAICpp";
/// Versión mínima del motor con el servidor MCP integrado.
pub const MIN_ENGINE: (u32, u32) = (5, 8);

/// Variante del toolset (P-02).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Variant {
    Python,
    Cpp,
}

impl Variant {
    pub fn parse(value: Option<&str>) -> Self {
        match value.map(str::to_ascii_lowercase).as_deref() {
            Some("cpp") | Some("c++") => Self::Cpp,
            _ => Self::Python,
        }
    }

    /// Plugins propios que instala esta variante (la C++ necesita también el paquete Python).
    pub fn plugins(self) -> &'static [&'static str] {
        match self {
            Self::Python => &[PYTHON_PLUGIN],
            Self::Cpp => &[PYTHON_PLUGIN, CPP_PLUGIN],
        }
    }
}

/// Una comprobación del diagnóstico.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    /// `engine`, `plugin:<Nombre>`, `retired:<Nombre>`, `autoStart`, `toolset`.
    pub id: String,
    pub ok: bool,
    /// Dato para la interfaz (versión encontrada, versión instalada…). El texto lo pone el frontend.
    pub detail: String,
}

/// Diagnóstico de un proyecto.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Readiness {
    pub project: UProject,
    pub engine: Option<EngineInstall>,
    /// De dónde salió el motor (versión, registrado, el que contiene el proyecto o elegido a mano). @spec REQ-119
    pub engine_source: Option<discovery::EngineSource>,
    /// La app trae el plugin C++ ya compilado para este motor: la variante C++ (Fab, splats) no necesita Visual
    /// Studio, también en un proyecto de solo Blueprints. @spec REQ-121
    pub cpp_binaries: bool,
    /// El plugin C++ en el proyecto: `absent` (no está), `compiled` (sus DLL casan con el motor) o `needsCompile` (solo
    /// el código, o DLL de otro motor). Informativo: no cuenta en `ready`. @spec REQ-120, REQ-121
    pub cpp_plugin: String,
    /// El motor es una Preview de una versión que ya tiene final. Informativo: no cuenta en `ready`. @spec REQ-143
    pub engine_preview: bool,
    pub mcp: McpSettings,
    pub proposed_port: u16,
    /// En el último arranque del editor, su servidor MCP no pudo abrir este puerto porque ya lo usaba otro editor
    /// (los dos en el 8000 al tener la 5.9 y la 5.8.4 abiertas). `proposed_port` es entonces el primero libre. @spec REQ-135
    pub mcp_port_taken: Option<u16>,
    pub checks: Vec<Check>,
    /// Versión del toolset instalada en el proyecto, si lo está.
    pub toolset_installed: Option<String>,
    /// Versión que trae esta app.
    pub toolset_bundled: String,
    pub ready: bool,
    /// Ficheros del proyecto que dan a un agente acceso directo al editor, saltándose la app (REQ-52).
    pub direct_access: Vec<super::duplicates::DirectAccess>,
    /// Convai en el proyecto, visto en los ficheros (REQ-55).
    pub convai: super::convai::ConvaiStatus,
    /// Kimodo de Epic (animaciones a partir de texto, 5.9), visto en los ficheros (REQ-132).
    pub kimodo: super::kimodo::KimodoStatus,
}

/// Un fichero que la preparación crea o modifica.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileChange {
    /// Ruta relativa a la carpeta del proyecto, con `/`.
    pub relative: String,
    /// Contenido actual (`None` si el fichero no existe).
    pub before: Option<String>,
    pub after: String,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub is_binary: bool,
    #[serde(skip)]
    pub origin: Option<PathBuf>,
}

/// Lo que haría «Preparar».
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreparePlan {
    pub variant: Variant,
    pub changes: Vec<FileChange>,
    /// Hay que reiniciar el editor para que surta efecto (siempre que haya cambios).
    pub needs_restart: bool,
}

/// Manifiesto de una copia de seguridad.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    project_dir: String,
    files: Vec<BackedUp>,
    created_dirs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackedUp {
    relative: String,
    existed: bool,
}

// ─── Origen del toolset ──────────────────────────────────────────────

/// Carpeta `unreal-plugin/` que acompaña a la app: variable `DBV_UNREAL_PLUGIN_DIR`, junto al
/// ejecutable (recursos de Tauri en Windows/Linux), `Resources/` en macOS o el repo en desarrollo. En desarrollo el repo
/// va antes que la copia de `target/debug/`: los cargo nuevos ya no la actualizan y «Preparar» instalaba una vieja (S189).
pub fn toolset_source() -> Result<PathBuf, UnrealError> {
    let mut candidates: Vec<PathBuf> = std::env::var_os("DBV_UNREAL_PLUGIN_DIR")
        .map(PathBuf::from)
        .into_iter()
        .collect();
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("unreal-plugin");
    if cfg!(debug_assertions) {
        candidates.push(repo.clone());
    }
    if let Some(exe_dir) = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
    {
        candidates.push(exe_dir.join("unreal-plugin"));
        candidates.push(exe_dir.join("..").join("Resources").join("unreal-plugin"));
        candidates.push(
            exe_dir
                .join("..")
                .join("lib")
                .join("DBV Unreal AI")
                .join("unreal-plugin"),
        );
    }
    candidates.push(repo);
    candidates
        .into_iter()
        .find(|dir| dir.join(PYTHON_PLUGIN).join(format!("{PYTHON_PLUGIN}.uplugin")).is_file())
        .ok_or_else(|| UnrealError::NotFound("no se encuentra el toolset de DBV Unreal AI (unreal-plugin/) junto a la aplicación".into()))
}

/// `VersionName` de un `.uplugin`.
pub fn plugin_version(uplugin: &Path) -> Option<String> {
    let text = std::fs::read_to_string(uplugin).ok()?;
    let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    value
        .get("VersionName")
        .and_then(Value::as_str)
        .map(str::to_string)
}

// ─── Diagnóstico ─────────────────────────────────────────────────────

/// `5.8` → `(5, 8)`; `None` si no es una versión (GUID de una compilación propia).
pub fn parse_association(association: &str) -> Option<(u32, u32)> {
    let (major, minor) = association.trim().split_once('.')?;
    Some((major.parse().ok()?, minor.split('.').next()?.parse().ok()?))
}

fn project_dir(uproject: &Path) -> &Path {
    uproject.parent().unwrap_or(Path::new("."))
}

/// Motor instalado que corresponde a la versión del proyecto.
fn engine_of(project: &UProject) -> Option<EngineInstall> {
    // @spec REQ-118 También un GUID, un nombre registrado o el motor que contiene el proyecto.
    discovery::engine_of_project(project).map(|(engine, _)| engine)
}

/// Diagnóstico del proyecto (REQ-04): qué falta para conectarlo.
pub fn readiness(uproject: &Path, source: &Path) -> Result<Readiness, UnrealError> {
    let found = discovery::engine_of_project(&discovery::read_uproject(uproject)?);
    let mut result = readiness_with_engine(uproject, source, found.as_ref().map(|(engine, _)| engine.clone()))?;
    result.engine_source = found.map(|(_, source)| source);
    Ok(result)
}

/// Igual que [`readiness`] con el motor ya resuelto (así se prueba sin Unreal instalado). @spec REQ-04, REQ-87
pub fn readiness_with_engine(uproject: &Path, source: &Path, engine: Option<EngineInstall>) -> Result<Readiness, UnrealError> {
    let project = discovery::read_uproject(uproject)?;
    let dir = project_dir(uproject);
    let version = parse_association(&project.engine_association);
    let mut checks = vec![Check {
        id: "engine".into(),
        // @spec REQ-118 La versión del motor encontrado (la asociación puede ser un GUID o un nombre).
        ok: engine.as_ref().is_some_and(|e| (e.major, e.minor) >= MIN_ENGINE),
        detail: engine
            .as_ref()
            .map(|e| e.version.clone())
            .unwrap_or_else(|| project.engine_association.clone()),
    }];
    for name in required_plugins(project.has_cpp, &engine_plugins(engine.as_ref())) {
        let enabled = project.plugins.iter().any(|p| p.name == name && p.enabled);
        checks.push(Check {
            id: format!("plugin:{name}"),
            ok: enabled,
            detail: String::new(),
        });
    }
    for name in FAB_PLUGINS {
        checks.push(Check { id: format!("plugin:{name}"), ok: !disabled_fab_plugins(&project).contains(&name), detail: String::new() });
    }
    for name in retired_plugins(&project, engine.as_ref()) {
        checks.push(Check { id: format!("retired:{name}"), ok: false, detail: name.into() });
    }
    let mcp = discovery::read_mcp_settings(dir);
    checks.push(Check {
        id: "autoStart".into(),
        ok: mcp.auto_start == Some(true),
        detail: mcp.port.to_string(),
    });
    let installed = plugin_version(
        &dir.join("Plugins")
            .join(PYTHON_PLUGIN)
            .join(format!("{PYTHON_PLUGIN}.uplugin")),
    );
    let bundled = plugin_version(
        &source
            .join(PYTHON_PLUGIN)
            .join(format!("{PYTHON_PLUGIN}.uplugin")),
    )
    .unwrap_or_default();
    let toolset_enabled = project
        .plugins
        .iter()
        .any(|p| p.name == PYTHON_PLUGIN && p.enabled);
    checks.push(Check {
        id: "toolset".into(),
        ok: toolset_enabled && installed.as_deref() == Some(bundled.as_str()),
        detail: installed.clone().unwrap_or_default(),
    });
    let ready = checks.iter().all(|c| c.ok);
    let mcp_port_taken = mcp_bind_failure(dir);
    let proposed_port = if mcp_port_taken.is_some() { first_free_port() } else { propose_free_port(&mcp, discovery::editor_open_for(uproject)) };
    let direct_access = super::duplicates::scan(dir, mcp.port);
    let engine_ok = engine.as_ref().map(|e| (e.major, e.minor)).or(version).is_some_and(|v| v >= MIN_ENGINE);
    let convai = super::convai::status(dir, &project, engine.as_ref(), engine_ok);
    let kimodo = super::kimodo::status(dir, &project, engine.as_ref());
    let result = Readiness {
        project,
        cpp_binaries: matching_binaries(source, engine.as_ref()).is_some(),
        cpp_plugin: cpp_plugin_state(dir, engine.as_ref()).to_string(),
        engine_preview: engine.as_ref().is_some_and(is_superseded_preview),
        engine,
        engine_source: None,
        mcp,
        proposed_port,
        mcp_port_taken,
        checks,
        toolset_installed: installed,
        toolset_bundled: bundled,
        ready,
        direct_access,
        convai,
        kimodo,
    };
    Ok(result)
}

/// Propone un puerto libre a partir de 8000 para no chocar con otros proyectos o editores abiertos (REQ-07).
/// Con el editor del propio proyecto abierto, su puerto está ocupado por él mismo: se conserva (el 2026-11-01 se movió
/// al 8001 al preparar con el editor abierto, y la app siguió hablando con el 8000).
pub fn propose_free_port(mcp: &McpSettings, own_editor_open: bool) -> u16 {
    let mut candidate = mcp.port;
    if !own_editor_open
        && (mcp.auto_start != Some(true) || candidate == discovery::DEFAULT_MCP_PORT)
    {
        let mut port = discovery::DEFAULT_MCP_PORT;
        while port < 65535 && discovery::port_listening(port) {
            port += 1;
        }
        candidate = port;
    }
    candidate
}

/// El primer puerto libre desde el 8000.
fn first_free_port() -> u16 {
    let mut port = discovery::DEFAULT_MCP_PORT;
    while port < 65535 && discovery::port_listening(port) {
        port += 1;
    }
    port
}

/// Si en el último arranque del editor (el `.log` más reciente de `Saved/Logs` con el nombre del proyecto) el servidor
/// MCP no pudo abrir su puerto, ese puerto. Visto el 2026-11-29: «Starting MCP server on port 8000» seguido de
/// «HttpListener unable to bind to 127.0.0.1:8000». Solo cuenta el último «Starting MCP server». @spec REQ-135
pub fn mcp_bind_failure(project_dir: &Path) -> Option<u16> {
    let logs = project_dir.join("Saved").join("Logs");
    let newest = std::fs::read_dir(&logs)
        .ok()?
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".log") && !e.file_name().to_string_lossy().starts_with("cef"))
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())?;
    let text = String::from_utf8_lossy(&std::fs::read(newest.path()).ok()?).into_owned();
    bind_failure_in(&text)
}

/// [`mcp_bind_failure`] sobre el texto de un log.
pub fn bind_failure_in(log: &str) -> Option<u16> {
    let start = log.rfind("Starting MCP server on port ")?;
    let tail = &log[start..];
    let port: u16 = tail["Starting MCP server on port ".len()..].split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()?;
    tail.contains(&format!("unable to bind to 127.0.0.1:{port}")).then_some(port)
}

// ─── Plan ────────────────────────────────────────────────────────────

/// JSON con el estilo de Unreal: tabuladores y el salto de línea original.
pub fn unreal_json(value: &Value, newline: &str) -> Result<String, UnrealError> {
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"\t");
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    serde::Serialize::serialize(value, &mut serializer)
        .map_err(|error| UnrealError::Format(error.to_string()))?;
    let text = String::from_utf8(out).map_err(|error| UnrealError::Format(error.to_string()))?;
    Ok(format!("{}{newline}", text.replace('\n', newline)))
}

/// `.uproject` con `plugins` activados (los que falten se añaden al final, en orden).
pub fn enable_plugins(text: &str, plugins: &[&str]) -> Result<String, UnrealError> {
    edit_plugins(text, plugins, &[])
}

/// [`enable_plugins`] y, además, deja desactivados los de `disable` que estén en la lista.
fn edit_plugins(text: &str, plugins: &[&str], disable: &[&str]) -> Result<String, UnrealError> {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
        .map_err(|error| UnrealError::Format(format!(".uproject: {error}")))?;
    let root = value
        .as_object_mut()
        .ok_or_else(|| UnrealError::Format(".uproject no es un objeto JSON".into()))?;
    let list = root.entry("Plugins").or_insert_with(|| json!([]));
    let entries = list
        .as_array_mut()
        .ok_or_else(|| UnrealError::Format("Plugins no es una lista".into()))?;
    for entry in entries.iter_mut().filter(|p| p.get("Name").and_then(Value::as_str).is_some_and(|name| disable.contains(&name))) {
        entry["Enabled"] = json!(false);
    }
    for name in plugins {
        // Los plugins propios son solo Editor siempre; los de vestir, solo si los añadimos nosotros: si el usuario ya
        // los tenía, su lista de destinos es decisión suya (D66).
        let is_editor_tool = *name == PYTHON_PLUGIN || *name == CPP_PLUGIN;
        let editor_only_when_new = is_editor_tool || DRESSING_PLUGINS.contains(name);
        match entries
            .iter_mut()
            .find(|p| p.get("Name").and_then(Value::as_str) == Some(name))
        {
            Some(entry) => {
                entry["Enabled"] = json!(true);
                if is_editor_tool && entry.get("TargetAllowList").is_none() {
                    entry["TargetAllowList"] = json!(["Editor"]);
                }
            }
            None => {
                let mut obj = json!({ "Name": name, "Enabled": true });
                if editor_only_when_new {
                    obj["TargetAllowList"] = json!(["Editor"]);
                }
                entries.push(obj);
            }
        }
    }
    unreal_json(&value, newline)
}

/// Ficheros de un plugin de origen (sin cachés de Python), como rutas relativas con `/`.
/// Carpeta hermana de `unreal-plugin/` con los binarios del plugin C++ por versión menor (`5.8/Win64/`). @spec REQ-121
pub const BINARIES_DIR: &str = "unreal-plugin-bin";

fn json_number(path: &Path, field: &str) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let number = value.get(field).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())));
    number
}

/// El `BuildId` con el que el motor acepta módulos: el de su propio `Engine/Binaries/Win64/UnrealEditor.modules`, que
/// es lo que compara Unreal al cargar un plugin. En 5.8.4 del Launcher es el `CompatibleChangelist` (55116800); en la
/// 5.9, cuyo `CompatibleChangelist` es 0, es su `Changelist` (60351404 en la Preview, 61469031 en la final). Si no se puede leer, el
/// `CompatibleChangelist` distinto de 0. @spec REQ-121
pub fn engine_build_id(engine: &EngineInstall) -> Option<u64> {
    let root = Path::new(&engine.root).join("Engine");
    let id = json_number(&root.join("Binaries").join("Win64").join("UnrealEditor.modules"), "BuildId")
        .or_else(|| json_number(&root.join("Build").join("Build.version"), "CompatibleChangelist").filter(|cl| *cl != 0));
    id
}

/// `Changelist` de la 5.9.0 final. La instalación no dice si es una Preview: la MegaJam Preview (60351404) tiene el mismo
/// `Build.version` que la final salvo este número.
const FINAL_5_9_CHANGELIST: u64 = 61469031;

/// ¿Es `engine` una Preview de la 5.9? Un motor compilado desde código lleva `Changelist` 0 y no lo es. @spec REQ-143
pub fn is_superseded_preview(engine: &EngineInstall) -> bool {
    let changelist = json_number(&Path::new(&engine.root).join("Engine").join("Build").join("Build.version"), "Changelist").unwrap_or(0);
    (engine.major, engine.minor, engine.patch) == (5, 9, 0) && changelist != 0 && changelist < FINAL_5_9_CHANGELIST
}

/// Los binarios del plugin C++ que trae la app para `engine`, solo si su `BuildId` es el del motor (el mismo en todas
/// las x.y.z del Launcher; distinto en un motor compilado desde código o en otra Preview). Solo Windows: son DLL de
/// Win64. @spec REQ-121
pub fn matching_binaries(source: &Path, engine: Option<&EngineInstall>) -> Option<PathBuf> {
    let engine = engine?;
    let dir = source.parent()?.join(BINARIES_DIR).join(format!("{}.{}", engine.major, engine.minor)).join("Win64");
    let build_id = json_number(&dir.join("UnrealEditor.modules"), "BuildId")?;
    let matching = (cfg!(windows) && Some(build_id) == engine_build_id(engine)).then_some(dir);
    matching
}

/// Estado del plugin C++ instalado en el proyecto `dir` para `engine`. @spec REQ-120, REQ-121
pub fn cpp_plugin_state(dir: &Path, engine: Option<&EngineInstall>) -> &'static str {
    let plugin = dir.join("Plugins").join(CPP_PLUGIN);
    let modules = plugin.join("Binaries").join("Win64").join("UnrealEditor.modules");
    let compatible = engine.and_then(engine_build_id);
    let state = if !plugin.join(format!("{CPP_PLUGIN}.uplugin")).is_file() {
        "absent"
    } else if compatible.is_some() && json_number(&modules, "BuildId") == compatible {
        "compiled"
    } else {
        "needsCompile"
    };
    state
}

/// Ficheros del plugin C++ con los binarios de la app: el plugin entero, `Source/` incluido, más `Binaries/Win64/`.
/// El código va siempre: sin él, un proyecto con C++ no compila («falta el código del plugin») y la IA no puede
/// leerlo ni recompilarlo; con el `BuildId` correcto el editor carga las DLL sin compilar igualmente (lo vio el
/// usuario el 2026-11-20 con la instalación de la Store, copiando `Source/` del repositorio). @spec REQ-121
fn cpp_binary_files(source: &Path, binaries: &Path) -> Result<Vec<(String, PathBuf)>, UnrealError> {
    let skip = [format!("Plugins/{CPP_PLUGIN}/Binaries/"), format!("Plugins/{CPP_PLUGIN}/Intermediate/")];
    let mut files: Vec<(String, PathBuf)> = plugin_files(source, CPP_PLUGIN)?.into_iter().filter(|(relative, _)| !skip.iter().any(|s| relative.starts_with(s.as_str()))).collect();
    let entries = std::fs::read_dir(binaries).map_err(|error| io_error(binaries, &error))?;
    for entry in entries.flatten().filter(|e| e.path().is_file()) {
        files.push((format!("Plugins/{CPP_PLUGIN}/Binaries/Win64/{}", entry.file_name().to_string_lossy()), entry.path()));
    }
    files.sort();
    Ok(files)
}

fn plugin_files(source: &Path, plugin: &str) -> Result<Vec<(String, PathBuf)>, UnrealError> {
    let root = source.join(plugin);
    let mut files = Vec::new();
    for entry in walkdir::WalkDir::new(&root)
        .into_iter()
        .filter_entry(|e| e.file_name() != "__pycache__")
    {
        let entry = entry.map_err(|error| UnrealError::Io(error.to_string()))?;
        if entry.file_type().is_file()
            && entry.path().extension().is_none_or(|ext| {
                let e = ext.to_string_lossy().to_lowercase();
                e != "pyc"
            })
        {
            let relative = entry
                .path()
                .strip_prefix(&root)
                .map_err(|error| UnrealError::Io(error.to_string()))?;
            let parts: Vec<String> = relative
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            files.push((
                format!("Plugins/{plugin}/{}", parts.join("/")),
                entry.path().to_path_buf(),
            ));
        }
    }
    files.sort();
    Ok(files)
}

fn read_optional(path: &Path) -> Result<Option<String>, UnrealError> {
    let result = match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Ok(None),
        Err(error) => Err(io_error(path, &error)),
    };
    result
}

fn relative_of(dir: &Path, path: &Path) -> String {
    path.strip_prefix(dir)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Cambios que haría «Preparar», sin escribir nada (REQ-05).
pub fn plan(
    uproject: &Path,
    source: &Path,
    variant: Variant,
    port: Option<u16>,
) -> Result<PreparePlan, UnrealError> {
    plan_options(uproject, source, variant, port, false)
}

/// [`plan`] con la opción de Kimodo (REQ-132): con `kimodo`, y solo si el motor es la 5.9 y los trae, activa
/// `Kimodo` y `AnimGenOffline` y deja «Live Updates» de AnimGenOffline activado en el `.ini` de usuario. Es opcional
/// porque los plugins son experimentales y Kimodo arrastra `PythonMLPackages`. «Preparar» exige el editor cerrado,
/// así que el `.ini` no lo pisa el editor al salir.
pub fn plan_options(uproject: &Path, source: &Path, variant: Variant, port: Option<u16>, kimodo: bool) -> Result<PreparePlan, UnrealError> {
    let engine = engine_of(&discovery::read_uproject(uproject)?);
    plan_full(uproject, source, variant, port, engine.as_ref(), kimodo)
}

/// Igual que [`plan`] con el motor ya resuelto: los plugins para vestir se piden solo si ese motor los trae (REQ-87).
pub fn plan_with_engine(
    uproject: &Path,
    source: &Path,
    variant: Variant,
    port: Option<u16>,
    engine: Option<&EngineInstall>,
) -> Result<PreparePlan, UnrealError> {
    plan_full(uproject, source, variant, port, engine, false)
}

/// Plugins de Kimodo que pide «Preparar» con la opción de Kimodo: ninguno si el motor no es la 5.9 o no los trae.
/// @spec REQ-132
fn kimodo_plugins(engine: Option<&EngineInstall>, kimodo: bool) -> Vec<&'static str> {
    let present = engine
        .filter(|e| kimodo && (e.major, e.minor) >= (5, 9))
        .map(|e| engine_plugins_present(Path::new(&e.root), &super::kimodo::PLUGINS))
        .unwrap_or_default();
    if present.len() == super::kimodo::PLUGINS.len() { present } else { Vec::new() }
}

/// El plan completo. @spec REQ-05, REQ-132
fn plan_full(
    uproject: &Path,
    source: &Path,
    variant: Variant,
    port: Option<u16>,
    engine: Option<&EngineInstall>,
    kimodo: bool,
) -> Result<PreparePlan, UnrealError> {
    let dir = project_dir(uproject);
    let mut changes = Vec::new();
    // 1. Plugins del `.uproject`.
    let before = std::fs::read_to_string(uproject).map_err(|error| io_error(uproject, &error))?;
    let project = discovery::read_uproject(uproject)?;
    let mut wanted = required_plugins(project.has_cpp, &engine_plugins(engine));
    wanted.extend_from_slice(variant.plugins());
    wanted.extend(disabled_fab_plugins(&project));
    let kimodo = kimodo_plugins(engine, kimodo);
    wanted.extend_from_slice(&kimodo);
    let after = edit_plugins(&before, &wanted, &retired_plugins(&project, engine))?;
    if after != before {
        changes.push(FileChange {
            relative: relative_of(dir, uproject),
            before: Some(before),
            after,
            is_binary: false,
            origin: None,
        });
    }
    // 2. Arranque automático del servidor MCP (ajustes del usuario), en la sección que lee el motor del proyecto:
    //    en 5.9 el módulo cambió de nombre y la de 5.8 no tendría efecto (REQ-110).
    let settings = discovery::user_settings_ini(dir);
    let section = discovery::mcp_section_for(engine);
    let current = read_optional(&settings)?;
    let mut text = ini::set(
        current.as_deref().unwrap_or(""),
        section,
        "bAutoStartServer",
        "True",
    );
    if let Some(port) = port {
        text = ini::set(&text, section, "ServerPortNumber", &port.to_string());
    }
    if !kimodo.is_empty() {
        text = ini::set(&text, super::kimodo::LIVE_UPDATES_SECTION, super::kimodo::LIVE_UPDATES_KEY, "True");
    }
    if current.as_deref() != Some(text.as_str()) {
        changes.push(FileChange {
            relative: relative_of(dir, &settings),
            before: current,
            after: text,
            is_binary: false,
            origin: None,
        });
    }
    // 3. El toolset. El plugin C++ va ya compilado si la app trae binarios para este motor (REQ-121).
    let binaries = matching_binaries(source, engine);
    for plugin in variant.plugins() {
        let files = match (*plugin == CPP_PLUGIN, binaries.as_deref()) {
            (true, Some(dir)) => cpp_binary_files(source, dir)?,
            _ => plugin_files(source, plugin)?,
        };
        for (relative, origin) in files {
            match std::fs::read_to_string(&origin) {
                Ok(content) => {
                    let before = read_optional(&dir.join(&relative))?;
                    if before.as_deref() != Some(content.as_str()) {
                        changes.push(FileChange {
                            relative,
                            before,
                            after: content,
                            is_binary: false,
                            origin: None,
                        });
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {
                    // Fichero binario (como .uasset): comparar contenido en bytes
                    let target = dir.join(&relative);
                    let needs_copy = if target.is_file() {
                        std::fs::read(&origin).ok() != std::fs::read(&target).ok()
                    } else {
                        true
                    };
                    if needs_copy {
                        changes.push(FileChange {
                            relative,
                            before: if target.is_file() {
                                Some("[archivo binario]".into())
                            } else {
                                None
                            },
                            after: "[archivo binario]".into(),
                            is_binary: true,
                            origin: Some(origin),
                        });
                    }
                }
                Err(error) => return Err(io_error(&origin, &error)),
            }
        }
    }
    let result = PreparePlan {
        variant,
        needs_restart: !changes.is_empty(),
        changes,
    };
    Ok(result)
}

// ─── Aplicar y revertir ──────────────────────────────────────────────

/// Ruta dentro de `dir` para un `relative` del plan; rechaza `..`, raíces y prefijos de unidad.
pub fn inside(dir: &Path, relative: &str) -> Result<PathBuf, UnrealError> {
    let path = Path::new(relative);
    if relative.is_empty() || !path.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(UnrealError::Outside(relative.to_string()));
    }
    Ok(dir.join(path))
}

fn backup_id(project: &str) -> String {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let name: String = project
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    format!("{millis}-{name}")
}

/// Carpetas que tendrá que crear el plan, de fuera hacia dentro y sin repetir (las quita «Revertir»).
fn missing_dirs(dir: &Path, targets: &[PathBuf]) -> Vec<String> {
    let mut created: Vec<String> = Vec::new();
    for target in targets {
        let mut missing: Vec<PathBuf> = target
            .ancestors()
            .skip(1)
            .take_while(|a| *a != dir && !a.exists())
            .map(Path::to_path_buf)
            .collect();
        missing.reverse();
        for folder in missing.iter().map(|d| relative_of(dir, d)) {
            if !created.contains(&folder) {
                created.push(folder);
            }
        }
    }
    created
}

/// Escribe los ficheros del plan (las copias y el manifiesto ya están guardados).
fn write_changes(plan: &PreparePlan, targets: &[PathBuf]) -> Result<(), UnrealError> {
    for (change, target) in plan.changes.iter().zip(targets) {
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| io_error(parent, &error))?;
        }
        if change.is_binary {
            if let Some(ref origin) = change.origin {
                std::fs::copy(origin, target).map_err(|error| io_error(target, &error))?;
            }
        } else {
            std::fs::write(target, &change.after).map_err(|error| io_error(target, &error))?;
        }
    }
    Ok(())
}

/// Aplica el plan TODO O NADA y devuelve el id de la copia de seguridad (REQ-05).
///
/// Orden: copias de lo que existe → manifiesto → escrituras. Si una escritura falla a mitad, se
/// revierte sola con ese mismo manifiesto y se devuelve el error (antes el manifiesto se escribía
/// al final y un fallo a mitad dejaba el proyecto a medias y sin forma de revertirlo).
pub fn apply(uproject: &Path, plan: &PreparePlan, backups: &Path) -> Result<String, UnrealError> {
    let dir = project_dir(uproject);
    let targets: Vec<PathBuf> = plan
        .changes
        .iter()
        .map(|c| inside(dir, &c.relative))
        .collect::<Result<_, _>>()?;
    let id = backup_id(
        uproject
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
            .as_str(),
    );
    let store = backups.join(&id);
    std::fs::create_dir_all(&store).map_err(|error| io_error(&store, &error))?;
    let mut manifest = Manifest {
        project_dir: dir.to_string_lossy().into_owned(),
        files: Vec::new(),
        created_dirs: missing_dirs(dir, &targets),
    };
    for (change, target) in plan.changes.iter().zip(&targets) {
        let existed = target.is_file();
        if existed {
            let copy = inside(&store.join("files"), &change.relative)?;
            std::fs::create_dir_all(copy.parent().unwrap_or(&store))
                .map_err(|error| io_error(&copy, &error))?;
            std::fs::copy(target, &copy).map_err(|error| io_error(target, &error))?;
        }
        manifest.files.push(BackedUp {
            relative: change.relative.clone(),
            existed,
        });
    }
    let text = serde_json::to_string_pretty(&manifest)
        .map_err(|error| UnrealError::Format(error.to_string()))?;
    std::fs::write(store.join("manifest.json"), text).map_err(|error| io_error(&store, &error))?;
    let result = match write_changes(plan, &targets) {
        Ok(()) => Ok(id),
        Err(error) => Err(match revert(uproject, backups, &id) {
            Ok(()) => UnrealError::Io(format!(
                "{error} — no se cambió nada: la preparación se deshizo sola"
            )),
            Err(rollback) => UnrealError::Io(format!(
                "{error} — y no se pudo deshacer ({rollback}): revierte con la copia {id}"
            )),
        }),
    };
    result
}

/// Deshace una preparación: restaura lo que existía, borra lo creado y sus carpetas (REQ-05).
pub fn revert(uproject: &Path, backups: &Path, id: &str) -> Result<(), UnrealError> {
    let dir = project_dir(uproject);
    let store = inside(backups, id)?;
    let text = std::fs::read_to_string(store.join("manifest.json"))
        .map_err(|_| UnrealError::NotFound(format!("no existe la copia de seguridad {id}")))?;
    let manifest: Manifest =
        serde_json::from_str(&text).map_err(|error| UnrealError::Format(error.to_string()))?;
    if Path::new(&manifest.project_dir) != dir {
        return Err(UnrealError::NotFound(format!(
            "la copia {id} es de otro proyecto: {}",
            manifest.project_dir
        )));
    }
    for file in &manifest.files {
        let target = inside(dir, &file.relative)?;
        if file.existed {
            let copy = inside(&store.join("files"), &file.relative)?;
            std::fs::copy(&copy, &target).map_err(|error| io_error(&copy, &error))?;
        } else if target.is_file() {
            std::fs::remove_file(&target).map_err(|error| io_error(&target, &error))?;
        }
    }
    // De dentro hacia fuera, y solo si quedaron vacías (no se borra nada que el usuario añadiera después).
    for relative in manifest.created_dirs.iter().rev() {
        let folder = inside(dir, relative)?;
        if folder
            .read_dir()
            .is_ok_and(|mut entries| entries.next().is_none())
        {
            std::fs::remove_dir(&folder).map_err(|error| io_error(&folder, &error))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const UPROJECT: &str = "{\r\n\t\"FileVersion\": 3,\r\n\t\"EngineAssociation\": \"5.8\",\r\n\t\"Category\": \"\",\r\n\t\"Plugins\": [\r\n\t\t{\r\n\t\t\t\"Name\": \"ModelContextProtocol\",\r\n\t\t\t\"Enabled\": false\r\n\t\t}\r\n\t]\r\n}\r\n";

    fn source() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("unreal-plugin")
    }

    fn project() -> (tempfile::TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Demo.uproject");
        std::fs::write(&path, UPROJECT).unwrap();
        (dir, path)
    }

    /// Todos los ficheros del proyecto con su contenido, para comparar byte a byte.
    fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<(String, Vec<u8>)> = walkdir::WalkDir::new(dir)
            .into_iter()
            .flatten()
            .filter(|e| e.file_type().is_file() || e.file_type().is_dir())
            .map(|e| {
                (
                    relative_of(dir, e.path()),
                    if e.file_type().is_file() {
                        std::fs::read(e.path()).unwrap()
                    } else {
                        Vec::new()
                    },
                )
            })
            .collect();
        files.sort();
        files
    }

    /// @spec REQ-05
    #[test]
    fn activa_plugins_conservando_orden_tabuladores_y_crlf() {
        let out = enable_plugins(UPROJECT, &["ModelContextProtocol", "EditorToolset"]).unwrap();
        assert!(
            out.starts_with("{\r\n\t\"FileVersion\": 3,\r\n\t\"EngineAssociation\": \"5.8\","),
            "{out}"
        );
        assert!(out.contains("\"Name\": \"ModelContextProtocol\",\r\n\t\t\t\"Enabled\": true"));
        assert!(out.contains("\"Name\": \"EditorToolset\",\r\n\t\t\t\"Enabled\": true"));
        assert!(!out.contains('\n') || out.matches('\n').count() == out.matches("\r\n").count());
        assert_eq!(
            enable_plugins(&out, &["EditorToolset"]).unwrap(),
            out,
            "idempotente"
        );
    }

    #[test]
    fn plugins_de_la_app_se_limitan_al_editor_para_no_romper_empaquetado_juego() {
        let out = enable_plugins(UPROJECT, &[PYTHON_PLUGIN, CPP_PLUGIN]).unwrap();
        assert!(out.contains("\"Name\": \"DBVUnrealAI\""));
        assert!(out.contains("\"Name\": \"DBVUnrealAICpp\""));
        assert!(out.contains("\"TargetAllowList\": [\r\n\t\t\t\t\"Editor\"\r\n\t\t\t]"));
    }

    /// @spec REQ-04
    #[test]
    fn el_diagnostico_de_un_proyecto_en_blanco_marca_lo_que_falta() {
        let (_dir, path) = project();
        let report = readiness(&path, &source()).unwrap();
        assert!(!report.ready);
        let failing: Vec<&str> = report
            .checks
            .iter()
            .filter(|c| !c.ok)
            .map(|c| c.id.as_str())
            .collect();
        for expected in [
            "plugin:ModelContextProtocol",
            "plugin:EditorToolset",
            "autoStart",
            "toolset",
        ] {
            assert!(
                failing.contains(&expected),
                "{expected} debería fallar: {failing:?}"
            );
        }
        assert_eq!(report.toolset_bundled, "0.8.0");
    }

    /// @spec REQ-04, REQ-05
    #[test]
    fn preparar_deja_el_proyecto_listo_salvo_el_motor_y_revertir_lo_deja_igual() {
        let (dir, path) = project();
        let backups = tempfile::tempdir().unwrap();
        let original = snapshot(dir.path());
        let plan = plan(&path, &source(), Variant::Python, Some(8123)).unwrap();
        assert!(plan.needs_restart);
        assert!(plan.changes.iter().any(|c| c.relative
            == "Plugins/DBVUnrealAI/Content/Python/init_unreal.py"
            && c.before.is_none()));
        assert!(plan
            .changes
            .iter()
            .all(|c| !c.relative.contains("__pycache__")));
        let id = apply(&path, &plan, backups.path()).unwrap();
        let report = readiness(&path, &source()).unwrap();
        let failing: Vec<&str> = report
            .checks
            .iter()
            .filter(|c| !c.ok)
            .map(|c| c.id.as_str())
            .collect();
        // En CI no hay Unreal instalado: solo puede fallar la comprobación del motor.
        assert!(failing.iter().all(|id| *id == "engine"), "{failing:?}");
        assert_eq!(report.mcp.port, 8123);
        assert!(
            super::plan(&path, &source(), Variant::Python, Some(8123))
                .unwrap()
                .changes
                .is_empty(),
            "preparar dos veces no cambia nada"
        );
        revert(&path, backups.path(), &id).unwrap();
        assert_eq!(
            snapshot(dir.path()),
            original,
            "revertir deja el proyecto byte a byte como estaba"
        );
    }

    /// Live Coding desde la app solo tiene sentido con C++: un proyecto de Blueprints no lo pide.
    /// @spec REQ-22, REQ-05
    #[test]
    fn un_proyecto_con_cpp_pide_el_toolset_de_live_coding() {
        let (dir, path) = project();
        let ids = |path: &Path| {
            readiness(path, &source())
                .unwrap()
                .checks
                .into_iter()
                .map(|c| c.id)
                .collect::<Vec<_>>()
        };
        assert!(!ids(&path).contains(&"plugin:LiveCodingToolset".to_string()));
        assert!(!plan(&path, &source(), Variant::Python, None)
            .unwrap()
            .changes[0]
            .after
            .contains("LiveCodingToolset"));

        std::fs::create_dir_all(dir.path().join("Source").join("Demo")).unwrap();
        assert!(ids(&path).contains(&"plugin:LiveCodingToolset".to_string()));
        let uproject = &plan(&path, &source(), Variant::Python, None)
            .unwrap()
            .changes[0];
        assert!(uproject.relative.ends_with("Demo.uproject"));
        assert!(uproject
            .after
            .contains("\"Name\": \"LiveCodingToolset\",\r\n\t\t\t\"Enabled\": true"));
    }

    /// Un motor falso con los plugins de Epic que se le indiquen, en las mismas carpetas que el real.
    fn fake_engine(plugins: &[(&str, &str)]) -> (tempfile::TempDir, EngineInstall) {
        let root = tempfile::tempdir().unwrap();
        for (folder, name) in plugins {
            let dir = root.path().join("Engine").join("Plugins").join(folder).join(name);
            std::fs::create_dir_all(dir.join("Source")).unwrap();
            std::fs::write(dir.join(format!("{name}.uplugin")), "{}").unwrap();
            // Un `.uplugin` dentro de Content/Source no cuenta: no es un plugin del motor.
            std::fs::write(dir.join("Source").join(format!("{name}Fake.uplugin")), "{}").unwrap();
        }
        let engine = EngineInstall { version: "5.8.4".into(), major: 5, minor: 8, patch: 4, root: root.path().to_string_lossy().into_owned(), editor: String::new(), editor_exists: false };
        (root, engine)
    }

    /// La 5.9 final no trae `ConsoleToolset`: «Preparar» lo desactiva; si el motor lo trae, no lo toca. @spec REQ-143
    #[test]
    fn desactiva_un_plugin_que_la_5_9_final_ya_no_trae() {
        let temp = tempfile::tempdir().unwrap();
        let uproject = temp.path().join("Demo.uproject");
        std::fs::write(&uproject, r#"{"FileVersion":3,"EngineAssociation":"5.9","Plugins":[{"Name":"ConsoleToolset","Enabled":true}]}"#).unwrap();
        let source = toolset_source().unwrap();
        let review = |engine: &EngineInstall| {
            let text = plan_with_engine(&uproject, &source, Variant::Python, None, Some(engine)).unwrap().changes.into_iter().find(|c| c.relative == "Demo.uproject").unwrap().after;
            let value: Value = serde_json::from_str(&text).unwrap();
            let enabled = value["Plugins"].as_array().unwrap().iter().find(|p| p["Name"] == "ConsoleToolset").unwrap()["Enabled"].clone();
            let warned = readiness_with_engine(&uproject, &source, Some(engine.clone())).unwrap().checks.iter().any(|c| c.id == "retired:ConsoleToolset" && !c.ok);
            (enabled, warned)
        };
        let (_final, mut without) = fake_engine(&[]);
        let (_preview, mut with) = fake_engine(&[("Experimental/Toolsets", "ConsoleToolset")]);
        (without.minor, with.minor) = (9, 9);
        assert_eq!(review(&without), (json!(false), true));
        assert_eq!(review(&with), (json!(true), false));
    }

    /// Vestir a un MetaHuman necesita `GeometryScripting`, la tela y las librerías de cálculo: «Preparar» los activa
    /// solo si el motor los trae, como «solo Editor», y el diagnóstico los comprueba.
    /// @spec REQ-87, REQ-05
    #[test]
    fn preparar_activa_los_plugins_de_vestir_que_trae_el_motor() {
        let (_dir, path) = project();
        let (_root, engine) = fake_engine(&[("Experimental/Toolsets", "ChaosClothAssetToolset"), ("Experimental", "PythonFoundationPackages"), ("Runtime", "GeometryScripting")]);
        let ids = |engine: Option<EngineInstall>| readiness_with_engine(&path, &source(), engine).unwrap().checks.into_iter().filter(|c| !c.ok).map(|c| c.id).collect::<Vec<_>>();

        let missing = ids(Some(engine.clone()));
        for name in DRESSING_PLUGINS {
            assert!(missing.contains(&format!("plugin:{name}")), "{name} se comprueba y falta: {missing:?}");
        }
        let plan = plan_with_engine(&path, &source(), Variant::Python, None, Some(&engine)).unwrap();
        assert!(plan.needs_restart, "hay que reiniciar el editor una vez");
        let uproject = &plan.changes.iter().find(|c| c.relative.ends_with("Demo.uproject")).unwrap().after;
        for name in DRESSING_PLUGINS {
            assert!(uproject.contains(&format!("\"Name\": \"{name}\"")), "{name} se activa");
        }
        let value: Value = serde_json::from_str(uproject).unwrap();
        for entry in value["Plugins"].as_array().unwrap().iter().filter(|p| DRESSING_PLUGINS.contains(&p["Name"].as_str().unwrap_or(""))) {
            assert_eq!(entry["TargetAllowList"], json!(["Editor"]), "{entry}: nuevo, solo Editor");
        }

        // Aplicado el plan, el diagnóstico ya no los echa en falta y preparar otra vez no cambia nada.
        std::fs::write(&path, uproject).unwrap();
        assert!(!ids(Some(engine.clone())).iter().any(|id| id.contains("GeometryScripting") || id.contains("ChaosCloth") || id.contains("PythonFoundation")));
        assert!(plan_with_engine(&path, &source(), Variant::Python, None, Some(&engine)).unwrap().changes.iter().all(|c| !c.relative.ends_with("Demo.uproject")));
    }

    /// El choque de puertos visto el 2026-11-29 en `DBVMCPFirst` con la 5.9 abierta; un arranque posterior que sí abrió
    /// el puerto lo anula. @spec REQ-135
    #[test]
    fn detecta_en_el_log_el_puerto_mcp_ocupado() {
        let clash = "[2026.11.29-19.37.44:487][  0]LogModelContextProtocol: Starting MCP server on port 8000 (override with -ModelContextProtocolPort=N).\n[2026.11.29-19.37.44:487][  0]LogHttpListener: Error: HttpListener unable to bind to 127.0.0.1:8000\n";
        assert_eq!(bind_failure_in(clash), Some(8000));
        let later = format!("{clash}[2026.11.29-19.42.36:121][438]LogModelContextProtocol: Starting MCP server on port 8001 (override with -ModelContextProtocolPort=N).\n");
        assert_eq!(bind_failure_in(&later), None);
        assert_eq!(bind_failure_in("nada"), None);
        let dir = tempfile::tempdir().unwrap();
        let logs = dir.path().join("Saved/Logs");
        std::fs::create_dir_all(&logs).unwrap();
        std::fs::write(logs.join("cef3.log"), "Starting MCP server on port 9 unable to bind to 127.0.0.1:9").unwrap();
        std::fs::write(logs.join("Demo.log"), clash).unwrap();
        assert_eq!(mcp_bind_failure(dir.path()), Some(8000));
    }

    /// Con la opción de Kimodo y un motor 5.9 que los trae: plugins y «Live Updates»; sin la opción, en la 5.8 o sin
    /// los plugins en el motor, nada. @spec REQ-132
    #[test]
    fn preparar_activa_kimodo_y_live_updates_solo_si_se_pide_y_el_motor_los_trae() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Demo").join("Demo.uproject");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, r#"{ "FileVersion": 3, "EngineAssociation": "5.9", "Plugins": [] }"#).unwrap();
        let root = dir.path().join("UE_5.9");
        for name in ["Kimodo", "AnimGenOffline"] {
            let p = root.join("Engine/Plugins/Experimental/Animation").join(name);
            std::fs::create_dir_all(&p).unwrap();
            std::fs::write(p.join(format!("{name}.uplugin")), "{}").unwrap();
        }
        let engine = |minor: u32| EngineInstall { version: format!("5.{minor}.0"), major: 5, minor, patch: 0, root: root.to_string_lossy().to_string(), editor: String::new(), editor_exists: true };
        let uproject_after = |plan: &PreparePlan| plan.changes.iter().find(|c| c.relative.ends_with("Demo.uproject")).map(|c| c.after.clone()).unwrap_or_default();
        let ini_after = |plan: &PreparePlan| plan.changes.iter().find(|c| c.relative.ends_with("EditorPerProjectUserSettings.ini")).map(|c| c.after.clone()).unwrap_or_default();
        let with = plan_full(&path, &source(), Variant::Python, None, Some(&engine(9)), true).unwrap();
        assert!(uproject_after(&with).contains("\"Kimodo\"") && uproject_after(&with).contains("\"AnimGenOffline\""));
        assert!(ini_after(&with).contains("[/Script/AnimGenOffline.AnimGenOfflineEditorUserState]\nbLiveUpdateEnabled=True"), "{}", ini_after(&with));
        let without = plan_full(&path, &source(), Variant::Python, None, Some(&engine(9)), false).unwrap();
        assert!(!uproject_after(&without).contains("Kimodo") && !ini_after(&without).contains("AnimGenOffline"));
        let ue58 = plan_full(&path, &source(), Variant::Python, None, Some(&engine(8)), true).unwrap();
        assert!(!uproject_after(&ue58).contains("Kimodo"));
    }

    /// Sin el plugin en el motor no se pide nada (un `.uproject` con un plugin que no existe hace saltar un aviso al
    /// abrir el editor), y un plugin que el usuario ya tenía conserva su lista de destinos.
    /// @spec REQ-87
    #[test]
    fn no_pide_plugins_que_el_motor_no_trae_y_respeta_los_del_usuario() {
        let (_dir, path) = project();
        let (_root, only_geometry) = fake_engine(&[("Runtime", "GeometryScripting")]);
        let wanted = |engine: Option<&EngineInstall>| plan_with_engine(&path, &source(), Variant::Python, None, engine).unwrap().changes.into_iter().find(|c| c.relative.ends_with("Demo.uproject")).unwrap().after;
        let text = wanted(Some(&only_geometry));
        assert!(text.contains("GeometryScripting") && !text.contains("ChaosClothAssetToolset") && !text.contains("PythonFoundationPackages"));
        assert!(!wanted(None).contains("GeometryScripting"), "sin motor conocido no se añade nada");

        let mut mine: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        mine["Plugins"].as_array_mut().unwrap().push(json!({ "Name": "GeometryScripting", "Enabled": false, "TargetAllowList": ["Editor", "Game"] }));
        let mine = unreal_json(&mine, "\n").unwrap();
        std::fs::write(&path, mine).unwrap();
        let value: Value = serde_json::from_str(&wanted(Some(&only_geometry))).unwrap();
        let entry = value["Plugins"].as_array().unwrap().iter().find(|p| p["Name"] == "GeometryScripting").unwrap().clone();
        assert_eq!(entry["TargetAllowList"], json!(["Editor", "Game"]), "la lista del usuario no se toca");
    }

    /// Fab y EOSShared vienen activos por defecto: no se añaden al `.uproject`, pero si el usuario los desactivó,
    /// el diagnóstico lo dice y «Preparar» los vuelve a activar. @spec REQ-108
    #[test]
    fn fab_solo_se_activa_si_el_proyecto_lo_desactiva() {
        let (_dir, path) = project();
        let uproject_after = |path: &Path| plan(path, &source(), Variant::Cpp, None).unwrap().changes.into_iter().find(|c| c.relative.ends_with("Demo.uproject")).map(|c| c.after).unwrap_or_default();
        assert!(!uproject_after(&path).contains("\"Fab\""), "activo por defecto: no se añade");
        let ok = |path: &Path, id: &str| readiness(path, &source()).unwrap().checks.iter().find(|c| c.id == id).unwrap().ok;
        assert!(ok(&path, "plugin:Fab") && ok(&path, "plugin:EOSShared"));

        let mut mine: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        mine["Plugins"].as_array_mut().unwrap().push(json!({ "Name": "Fab", "Enabled": false }));
        std::fs::write(&path, unreal_json(&mine, "\n").unwrap()).unwrap();
        assert!(!ok(&path, "plugin:Fab"), "desactivado a mano: el diagnóstico lo dice");
        let value: Value = serde_json::from_str(&uproject_after(&path)).unwrap();
        let fab = value["Plugins"].as_array().unwrap().iter().find(|p| p["Name"] == "Fab").unwrap().clone();
        assert_eq!(fab["Enabled"], json!(true), "«Preparar» lo vuelve a activar");
    }

    /// La Preview de la 5.9 se distingue de la final solo por su `Changelist`; un motor propio (0) no cuenta. @spec REQ-143
    #[test]
    fn distingue_la_preview_de_la_5_9_de_la_final() {
        let temp = tempfile::tempdir().unwrap();
        let build = temp.path().join("Engine").join("Build");
        std::fs::create_dir_all(&build).unwrap();
        let preview = |minor: u32, changelist: u64| {
            std::fs::write(build.join("Build.version"), format!("{{\"MajorVersion\": 5, \"MinorVersion\": {minor}, \"PatchVersion\": 0, \"Changelist\": {changelist}}}")).unwrap();
            is_superseded_preview(&discovery::engines_from(vec![temp.path().to_path_buf()])[0])
        };
        assert!(preview(9, 60351404));
        assert!(!preview(9, 61469031));
        assert!(!preview(9, 0));
        assert!(!preview(8, 55116800));
    }

    /// Con binarios de la app para el motor (mismo BuildId que su CompatibleChangelist), el plugin C++ va compilado y sin
    /// `Source/`; con otro BuildId, con el código como siempre. @spec REQ-121
    #[test]
    fn el_plugin_cpp_va_compilado_si_los_binarios_casan_con_el_motor() {
        let bundled = source().parent().unwrap().join(BINARIES_DIR).join("5.8").join("Win64").join("UnrealEditor.modules");
        let Some(build_id) = json_number(&bundled, "BuildId") else {
            return; // Sin binarios en el repo (no se han compilado aún): nada que probar.
        };
        let (_dir, path) = project();
        let (_root, mut engine) = fake_engine(&[]);
        let build = Path::new(&engine.root).join("Engine").join("Build");
        std::fs::create_dir_all(&build).unwrap();
        let binaries = Path::new(&engine.root).join("Engine").join("Binaries").join("Win64");
        std::fs::create_dir_all(&binaries).unwrap();
        std::fs::write(build.join("Build.version"), "{\"MajorVersion\":5,\"MinorVersion\":8,\"PatchVersion\":4,\"CompatibleChangelist\":0}").unwrap();
        let write_version = |id: u64| std::fs::write(binaries.join("UnrealEditor.modules"), format!("{{\"BuildId\": \"{id}\", \"Modules\": {{}}}}")).unwrap();
        let relatives = |engine: &EngineInstall| plan_with_engine(&path, &source(), Variant::Cpp, None, Some(engine)).unwrap().changes.into_iter().map(|c| c.relative).collect::<Vec<_>>();

        write_version(build_id);
        assert_eq!(matching_binaries(&source(), Some(&engine)).is_some(), cfg!(windows));
        let files = relatives(&engine);
        if cfg!(windows) {
            assert!(files.iter().any(|r| r == "Plugins/DBVUnrealAICpp/Binaries/Win64/UnrealEditor-DBVUnrealAICpp.dll"));
            assert!(files.iter().any(|r| r == "Plugins/DBVUnrealAICpp/Binaries/Win64/UnrealEditor.modules"));
            assert!(files.iter().any(|r| r == "Plugins/DBVUnrealAICpp/Source/DBVUnrealAICpp/DBVUnrealAICpp.Build.cs"), "el código va siempre con las DLL (REQ-121)");
            assert!(!files.iter().any(|r| r.starts_with("Plugins/DBVUnrealAICpp/Intermediate/")));
            assert!(files.iter().any(|r| r == "Plugins/DBVUnrealAICpp/DBVUnrealAICpp.uplugin"));
        }

        write_version(build_id + 1);
        assert!(matching_binaries(&source(), Some(&engine)).is_none(), "otro motor (compilado o Preview): no se copian");
        assert!(relatives(&engine).iter().any(|r| r.starts_with("Plugins/DBVUnrealAICpp/Source/")));
        engine.minor = 7;
        assert!(matching_binaries(&source(), Some(&engine)).is_none(), "sin binarios para esa versión");
    }

    /// @spec REQ-87
    #[test]
    fn el_recorrido_del_motor_no_cuenta_ficheros_de_dentro_de_un_plugin() {
        let (_root, engine) = fake_engine(&[("Runtime", "GeometryScripting")]);
        let present = engine_plugins_present(Path::new(&engine.root), &["GeometryScripting", "GeometryScriptingFake", "ChaosClothAssetToolset"]);
        assert_eq!(present, vec!["GeometryScripting"], "solo el .uplugin de la carpeta del plugin");
        assert!(engine_plugins_present(Path::new("Z:/no/existe"), &DRESSING_PLUGINS).is_empty());
    }

    /// @spec REQ-05
    #[test]
    fn la_variante_cpp_instala_tambien_el_paquete_python() {
        let (_dir, path) = project();
        let plan = plan(&path, &source(), Variant::Cpp, None).unwrap();
        // El plugin C++ va con su código o, si la app trae binarios para el motor de esta máquina, compilado (REQ-121).
        assert!(plan
            .changes
            .iter()
            .any(|c| c.relative.starts_with("Plugins/DBVUnrealAICpp/Source/") || c.relative == "Plugins/DBVUnrealAICpp/Binaries/Win64/UnrealEditor-DBVUnrealAICpp.dll"));
        assert!(plan.changes.iter().any(|c| c
            .relative
            .starts_with("Plugins/DBVUnrealAI/Content/Python/")));
        let uproject = plan
            .changes
            .iter()
            .find(|c| c.relative == "Demo.uproject")
            .unwrap();
        assert!(uproject.after.contains("\"Name\": \"DBVUnrealAICpp\""));
    }

    /// @spec REQ-05, RNF-IA.3
    #[test]
    fn nunca_escribe_fuera_del_proyecto() {
        let dir = tempfile::tempdir().unwrap();
        for bad in ["../x", "/etc/x", "a/../../x", "", "C:\\x"] {
            assert!(
                matches!(inside(dir.path(), bad), Err(UnrealError::Outside(_)))
                    || cfg!(not(windows)) && bad == "C:\\x",
                "{bad}"
            );
        }
        assert!(inside(dir.path(), "Plugins/DBVUnrealAI/x.py").is_ok());
    }

    /// Un fallo de escritura a mitad no deja el proyecto a medias (hallazgo Crítico de `/code-simplify`).
    /// @spec REQ-05
    #[test]
    fn si_una_escritura_falla_a_mitad_se_deshace_todo() {
        let (dir, path) = project();
        let backups = tempfile::tempdir().unwrap();
        let plan = plan(&path, &source(), Variant::Python, Some(8123)).unwrap();
        // Una carpeta donde va un fichero del plan: esa escritura fallará después de que otras hayan funcionado.
        let blocked = dir
            .path()
            .join("Plugins")
            .join("DBVUnrealAI")
            .join("Content")
            .join("Python")
            .join("init_unreal.py");
        std::fs::create_dir_all(&blocked).unwrap();
        let before = snapshot(dir.path());
        let error = apply(&path, &plan, backups.path()).unwrap_err();
        assert!(error.to_string().contains("se deshizo sola"), "{error}");
        assert_eq!(
            snapshot(dir.path()),
            before,
            "el proyecto queda exactamente como estaba"
        );
    }

    /// @spec REQ-05
    #[test]
    fn revertir_no_borra_lo_que_el_usuario_anadio_despues() {
        let (dir, path) = project();
        let backups = tempfile::tempdir().unwrap();
        let id = apply(
            &path,
            &plan(&path, &source(), Variant::Python, None).unwrap(),
            backups.path(),
        )
        .unwrap();
        let mine = dir
            .path()
            .join("Plugins")
            .join("DBVUnrealAI")
            .join("mio.txt");
        std::fs::write(&mine, "mío").unwrap();
        revert(&path, backups.path(), &id).unwrap();
        assert!(mine.is_file());
        assert!(matches!(
            revert(&path, backups.path(), "no-existe"),
            Err(UnrealError::NotFound(_))
        ));
    }

    #[test]
    fn interpreta_la_version_del_proyecto() {
        assert_eq!(parse_association("5.8"), Some((5, 8)));
        assert_eq!(parse_association("{0A1B}"), None);
        assert_eq!(Variant::parse(Some("CPP")), Variant::Cpp);
        assert_eq!(Variant::parse(None), Variant::Python);
    }

    /// @spec REQ-07
    #[test]
    fn propone_puerto_libre_distinto_si_el_puerto_base_esta_en_uso() {
        let mcp = McpSettings {
            port: 8000,
            path: "/mcp".into(),
            auto_start: None,
        };
        let port = propose_free_port(&mcp, false);
        assert!(port >= 8000);
    }

    /// @spec REQ-07, REQ-05
    #[test]
    fn con_el_editor_del_proyecto_abierto_conserva_su_puerto() {
        let mcp = McpSettings {
            port: 8000,
            path: "/mcp".into(),
            auto_start: Some(true),
        };
        // Aunque el 8000 esté ocupado: lo ocupa su propio editor.
        let _busy = std::net::TcpListener::bind(("127.0.0.1", 8000));
        assert_eq!(propose_free_port(&mcp, true), 8000);
    }

    /// @spec REQ-05
    #[test]
    fn soporta_ficheros_binarios_o_no_utf8_al_planificar_y_aplicar_el_toolset() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("Demo.uproject");
        std::fs::write(&path, "{\"Plugins\": []}").unwrap();
        let source = tempfile::tempdir().unwrap();
        let plugin = source.path().join("DBVUnrealAI");
        let cloth = plugin.join("Content").join("Cloth");
        std::fs::create_dir_all(&cloth).unwrap();
        std::fs::write(plugin.join("DBVUnrealAI.uplugin"), "{\"VersionName\": \"1.0\"}").unwrap();
        let bytes = [0xFF, 0xFE, 0x00, 0x88, 0x99];
        std::fs::write(cloth.join("CA_Template.uasset"), bytes).unwrap();
        let p = plan(&path, source.path(), Variant::Python, None).unwrap();
        let change = p
            .changes
            .iter()
            .find(|c| c.relative.contains("CA_Template.uasset"))
            .unwrap();
        assert!(change.is_binary);
        assert_eq!(change.after, "[archivo binario]");
        // Aplicar el plan
        let backups = tempfile::tempdir().unwrap();
        let id = apply(&path, &p, backups.path()).unwrap();
        let target = dir
            .path()
            .join("Plugins")
            .join("DBVUnrealAI")
            .join("Content")
            .join("Cloth")
            .join("CA_Template.uasset");
        assert_eq!(std::fs::read(&target).unwrap(), bytes);
        // Revertir
        revert(&path, backups.path(), &id).unwrap();
        assert!(!target.exists());
    }

    /// En UE 5.9 «Preparar» escribe `bAutoStartServer` y el puerto en la sección que lee ese motor (el módulo cambió
    /// de nombre); con 5.8, en la de siempre. @spec REQ-110
    #[test]
    fn preparar_escribe_los_ajustes_del_mcp_en_la_seccion_de_su_motor() {
        let (_dir, path) = project();
        let (_root, mut engine) = fake_engine(&[]);
        let settings_of = |engine: &EngineInstall| {
            let plan = plan_with_engine(&path, &source(), Variant::Python, Some(8123), Some(engine)).unwrap();
            plan.changes.iter().find(|c| c.relative.ends_with("EditorPerProjectUserSettings.ini")).unwrap().after.clone()
        };
        let ue58 = settings_of(&engine);
        assert!(ue58.contains(&format!("[{}]", discovery::MCP_SECTION)) && !ue58.contains(discovery::MCP_SECTION_59), "{ue58}");
        engine.minor = 9;
        engine.version = "5.9.0".into();
        let ue59 = settings_of(&engine);
        assert!(ue59.contains(&format!("[{}]", discovery::MCP_SECTION_59)), "{ue59}");
        assert!(!ue59.contains(&format!("[{}]", discovery::MCP_SECTION)), "la de 5.8 no tendría efecto en 5.9: {ue59}");
        assert!(ue59.contains("bAutoStartServer=True") && ue59.contains("ServerPortNumber=8123"));
    }

    /// Desde UE 5.9 «Preparar» pide `AllToolsets` si el motor lo trae (fallo conocido de Epic: el MCP activo con los
    /// toolsets apagados); en 5.8, o si el motor no lo trae, no. @spec REQ-110
    #[test]
    fn en_ue_5_9_pide_all_toolsets_si_el_motor_lo_trae() {
        let (_dir, path) = project();
        let wants_all = |engine: &EngineInstall| {
            let plan = plan_with_engine(&path, &source(), Variant::Python, None, Some(engine)).unwrap();
            plan.changes.iter().find(|c| c.relative.ends_with("Demo.uproject")).unwrap().after.contains("\"Name\": \"AllToolsets\"")
        };
        let (_root, mut engine) = fake_engine(&[("Experimental/Toolsets", "AllToolsets")]);
        assert!(!wants_all(&engine), "en 5.8 no se pide");
        engine.minor = 9;
        assert!(wants_all(&engine), "en 5.9 sí");
        let missing = readiness_with_engine(&path, &source(), Some(engine.clone())).unwrap().checks.into_iter().filter(|c| !c.ok).map(|c| c.id).collect::<Vec<_>>();
        assert!(missing.contains(&"plugin:AllToolsets".to_string()), "el diagnóstico lo comprueba: {missing:?}");
        let (_root2, mut without) = fake_engine(&[]);
        without.minor = 9;
        assert!(!wants_all(&without), "nunca un plugin que el motor no trae");
    }
}
