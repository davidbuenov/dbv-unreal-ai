// =============================================================================
// DBV Unreal AI — Comandos Tauri de la conexión con Unreal
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// Frontera con el frontend. Reglas:
//   · Toda llamada que pueda esperar al editor (red) corre en `spawn_blocking`:
//     el hilo de la interfaz nunca espera a Unreal (RNF-03).
//   · Solo se habla con `127.0.0.1` (RNF-06): el frontend da puerto y ruta, no un host.
//   · Una sesión MCP caducada (el editor se reinició) se reabre una vez sola.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use super::discovery::{self, EngineInstall, McpSettings, RunningEditor, UProject};
use super::mcp_client::{self, McpSession, ToolResult, ToolsetInfo, ToolsetSummary};
use super::prepare::{self, PreparePlan, Readiness};
use super::{io_error, UnrealError};

/// Sesiones MCP abiertas, por URL.
#[derive(Default)]
pub struct UnrealState {
    pub sessions: Mutex<HashMap<String, McpSession>>,
}

/// Un editor abierto con lo que sabemos de su proyecto.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditorStatus {
    pub editor: RunningEditor,
    pub project: Option<UProject>,
    pub mcp: Option<McpSettings>,
    /// Hay algo escuchando en el puerto MCP del proyecto.
    pub listening: bool,
}

async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, UnrealError> + Send + 'static) -> Result<T, UnrealError> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|error| UnrealError::Io(format!("tarea interrumpida: {error}")))?
}

fn config_dir(app: &AppHandle) -> Result<PathBuf, UnrealError> {
    app.path().app_config_dir().map_err(|error| UnrealError::Io(error.to_string()))
}

fn data_dir(app: &AppHandle) -> Result<PathBuf, UnrealError> {
    app.path().app_data_dir().map_err(|error| UnrealError::Io(error.to_string()))
}

/// Instalaciones del motor. @spec REQ-01
#[tauri::command]
pub async fn unreal_engines() -> Result<Vec<EngineInstall>, UnrealError> {
    blocking(|| Ok(discovery::find_engines())).await
}

/// UEFN en esta máquina: instalación, proyectos y cuál está abierto. @spec REQ-122
#[tauri::command]
pub async fn uefn_overview() -> Result<super::uefn::discovery::UefnOverview, UnrealError> {
    blocking(|| Ok(super::uefn::discovery::overview())).await
}

/// Dónde se guarda lo elegido a mano de UEFN.
fn uefn_choice_file() -> Result<PathBuf, UnrealError> {
    super::uefn::choice::choice_file().ok_or_else(|| UnrealError::Io("no encuentro la carpeta Documentos".into()))
}

/// Elige a mano la carpeta de UEFN: se comprueba que lo tiene y se guarda. @spec REQ-141
#[tauri::command]
pub fn uefn_pick_install(folder: String) -> Result<super::uefn::discovery::UefnInstall, UnrealError> {
    let install = super::uefn::choice::validate(Path::new(&folder))?;
    super::uefn::choice::set_folder(&uefn_choice_file()?, Some(Path::new(&install.root)))?;
    Ok(install)
}

/// Vuelve a la detección automática de UEFN. @spec REQ-141
#[tauri::command]
pub fn uefn_clear_install() -> Result<(), UnrealError> {
    super::uefn::choice::set_folder(&uefn_choice_file()?, None)
}

/// Recuerda un `.uefnproject` elegido a mano, aunque su carpeta no sea una de las de UEFN. @spec REQ-141
#[tauri::command]
pub fn uefn_add_project(path: String) -> Result<super::uefn::discovery::UefnProject, UnrealError> {
    super::uefn::choice::add_project(&uefn_choice_file()?, Path::new(&path))
}

/// Abre UEFN a través del Epic Games Launcher (con la sesión de Epic); el usuario elige el proyecto en UEFN. @spec REQ-122
#[tauri::command]
pub fn uefn_open() -> Result<(), UnrealError> {
    let uri = super::uefn::discovery::open_uri().ok_or_else(|| UnrealError::NotFound("UEFN is not installed with the Epic Games Launcher".into()))?;
    tauri_plugin_opener::open_url(uri, None::<&str>).map_err(|error| UnrealError::Io(format!("Epic Games Launcher: {error}")))
}

/// Por qué la IA no puede proponer cambiar ese fichero del proyecto, o `None` si puede. @spec REQ-22
#[tauri::command]
pub fn unreal_code_path_problem(relative: String, uefn: Option<bool>) -> Option<String> {
    // REQ-127: en un proyecto UEFN la regla es la de Verse.
    let problem = if uefn.unwrap_or(false) { super::code_policy::uefn_code_path_problem(&relative) } else { super::code_policy::code_path_problem(&relative) };
    problem
}

/// Elige a mano la carpeta del motor de un proyecto: se valida (5.8 o posterior, con editor) y se guarda. @spec REQ-119
#[tauri::command]
pub fn unreal_pick_engine(project: String, folder: String) -> Result<EngineInstall, UnrealError> {
    let engine = super::engine_choice::validate(Path::new(&folder))?;
    let file = super::engine_choice::overrides_file().ok_or_else(|| UnrealError::Io("no encuentro la carpeta Documentos".into()))?;
    super::engine_choice::set(&file, Path::new(&project), Path::new(&engine.root))?;
    Ok(engine)
}

/// Vuelve a la detección automática del motor de un proyecto. @spec REQ-119
#[tauri::command]
pub fn unreal_clear_engine(project: String) -> Result<(), UnrealError> {
    let result = match super::engine_choice::overrides_file() {
        Some(file) => super::engine_choice::clear(&file, Path::new(&project)),
        None => Ok(()),
    };
    result
}

/// Lee un `.uproject` elegido por el usuario. @spec REQ-03
#[tauri::command]
pub fn unreal_read_project(path: String) -> Result<UProject, UnrealError> {
    let mut project = discovery::read_uproject(Path::new(&path))?;
    // @spec REQ-118 La versión real del motor, también cuando la asociación es un GUID o un nombre.
    project.engine_version = discovery::engine_of_project(&project).map(|(engine, _)| engine.version).unwrap_or_default();
    Ok(project)
}

/// Estado de un editor a partir de su proceso. @spec REQ-01
pub fn editor_status(editor: RunningEditor) -> EditorStatus {
    let project = editor.project.as_deref().and_then(|p| discovery::read_uproject(Path::new(p)).ok());
    let mcp = project.as_ref().and_then(|p| Path::new(&p.path).parent().map(discovery::read_mcp_settings));
    let listening = mcp.as_ref().is_some_and(|m| discovery::port_listening(m.port));
    EditorStatus { editor, project, mcp, listening }
}

/// Editores abiertos, con su proyecto y si su servidor MCP escucha. @spec REQ-01
#[tauri::command]
pub async fn unreal_editors() -> Result<Vec<EditorStatus>, UnrealError> {
    blocking(|| Ok(discovery::running_editors().into_iter().map(editor_status).collect())).await
}

const RECENTS_FILE: &str = "recent-projects.json";
const MAX_RECENTS: usize = 12;

/// Proyectos recientes de la app (rutas de `.uproject`, el más reciente primero). @spec REQ-03
pub fn load_recents(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join(RECENTS_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Añade `path` al principio de los recientes (sin duplicados, como mucho `MAX_RECENTS`). @spec REQ-03
pub fn remember_recent(dir: &Path, path: &str) -> Result<Vec<String>, UnrealError> {
    let mut recents: Vec<String> = load_recents(dir).into_iter().filter(|p| !p.eq_ignore_ascii_case(path)).collect();
    recents.insert(0, path.to_string());
    recents.truncate(MAX_RECENTS);
    std::fs::create_dir_all(dir).map_err(|error| io_error(dir, &error))?;
    let file = dir.join(RECENTS_FILE);
    let text = serde_json::to_string_pretty(&recents).map_err(|error| UnrealError::Format(error.to_string()))?;
    std::fs::write(&file, text).map_err(|error| io_error(&file, &error))?;
    Ok(recents)
}

#[tauri::command]
pub fn unreal_recent_projects(app: AppHandle) -> Result<Vec<String>, UnrealError> {
    Ok(load_recents(&config_dir(&app)?))
}

#[tauri::command]
pub fn unreal_remember_project(app: AppHandle, path: String) -> Result<Vec<String>, UnrealError> {
    remember_recent(&config_dir(&app)?, &path)
}

/// Abre el proyecto en el editor de su versión. @spec REQ-03
#[tauri::command]
pub async fn unreal_open_project(path: String) -> Result<u32, UnrealError> {
    blocking(move || {
        let project = discovery::read_uproject(Path::new(&path))?;
        // La app nunca lo abre con otro motor: abrirlo con otra versión lo convierte sin vuelta atrás (REQ-109).
        // Un GUID o un nombre registrado también valen (REQ-118).
        let (engine, _) = discovery::engine_of_project(&project).ok_or_else(|| discovery::engine_not_found(&project))?;
        if !engine.editor_exists {
            return Err(UnrealError::NotFound(format!("la instalación {} no tiene el editor: {}", engine.version, engine.editor)));
        }
        spawn_outside_job(&engine.editor, &project.path)
    })
    .await
}

/// Línea de órdenes del editor para WMI (las rutas de Windows no pueden llevar comillas).
pub fn editor_command_line(editor: &str, project: &str) -> String {
    format!("\"{editor}\" \"{project}\"")
}

/// Lanza el editor fuera del Job Object de quien abrió la app: con `cargo run` (y `tauri dev`) la app vive en un job
/// que mata a todos sus hijos al reiniciarse, y el editor del usuario se cerraba sin aviso. Primero pide salir del job;
/// si el job no lo permite, lo crea WMI, que no está en él. Fuera de un job, el primer intento basta. @spec REQ-03
#[cfg(windows)]
fn spawn_outside_job(editor: &str, project: &str) -> Result<u32, UnrealError> {
    use std::os::windows::process::CommandExt;
    const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const WMI_CREATE: &str = "$r = Invoke-CimMethod -ClassName Win32_Process -MethodName Create -Arguments @{ CommandLine = $env:DBV_EDITOR_COMMAND }; if ($r.ReturnValue -ne 0) { exit [int]$r.ReturnValue }; $r.ProcessId";
    let launched = match std::process::Command::new(editor).arg(project).creation_flags(CREATE_BREAKAWAY_FROM_JOB).spawn() {
        Ok(child) => Ok(child.id()),
        Err(_) => std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", WMI_CREATE])
            .env("DBV_EDITOR_COMMAND", editor_command_line(editor, project))
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|error| io_error(Path::new(editor), &error))
            .and_then(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .parse::<u32>()
                    .ok()
                    .filter(|_| out.status.success())
                    .ok_or_else(|| UnrealError::Io(format!("no se pudo abrir el editor {editor} (WMI devolvió {:?})", out.status.code())))
            }),
    };
    launched
}

#[cfg(not(windows))]
fn spawn_outside_job(editor: &str, project: &str) -> Result<u32, UnrealError> {
    let child = std::process::Command::new(editor).arg(project).spawn().map_err(|error| io_error(Path::new(editor), &error))?;
    Ok(child.id())
}

// ─── MCP ─────────────────────────────────────────────────────────────

/// Sesión de `url`, abriéndola si no existe; `fresh` fuerza abrir otra.
fn session_for(state: &UnrealState, url: &str, fresh: bool) -> Result<McpSession, UnrealError> {
    let cached = if fresh { None } else { state.sessions.lock().ok().and_then(|s| s.get(url).cloned()) };
    let session = match cached {
        Some(session) => session,
        None => McpSession::connect(url)?,
    };
    if let Ok(mut sessions) = state.sessions.lock() {
        sessions.insert(url.to_string(), session.clone());
    }
    Ok(session)
}

/// Ejecuta código Python FIJO de la app (comprobaciones de tareas, zonas) con el `run_python` del toolset DBV y
/// devuelve su informe. No pasa por `validate_python`: no lo escribió la IA. @spec REQ-37, REQ-57
pub fn run_fixed_python(state: &UnrealState, url: &str, code: &str) -> Result<serde_json::Value, UnrealError> {
    let ran = with_session(state, url, |session| {
        let toolsets = session.list_toolsets()?;
        let dbv = toolsets.iter().find(|t| t.name.contains("DBVUnrealAI")).map(|t| t.name.clone()).ok_or_else(|| UnrealError::NotFound("the DBV Unreal AI toolset is not installed: prepare the project".into()))?;
        session.call_toolset_tool(&dbv, "run_python", serde_json::json!({ "code": code }), std::time::Duration::from_secs(120))
    })?;
    ran.value.ok_or_else(|| UnrealError::Protocol(format!("unexpected answer from the editor: {}", ran.text)))
}

/// Ejecuta `work` con la sesión de `url`; si la sesión caducó, la reabre y repite una vez.
pub fn with_session<T>(state: &UnrealState, url: &str, work: impl Fn(&McpSession) -> Result<T, UnrealError>) -> Result<T, UnrealError> {
    let first = work(&session_for(state, url, false)?);
    match first {
        Err(UnrealError::Expired(_)) => work(&session_for(state, url, true)?),
        other => other,
    }
}

/// Dónde está el servidor MCP de un editor. Solo puerto y ruta: el host es siempre `127.0.0.1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Endpoint {
    pub port: u16,
    #[serde(default)]
    pub path: Option<String>,
}

impl Endpoint {
    pub fn url(&self) -> String {
        mcp_client::endpoint_url(self.port, self.path.as_deref().unwrap_or(discovery::DEFAULT_MCP_PATH))
    }
}

/// Respuesta de conexión con los toolsets y el endpoint activo detectado. @spec REQ-75
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectResponse {
    pub toolsets: Vec<ToolsetSummary>,
    pub endpoint: Endpoint,
    /// Versión del editor conectado (`serverInfo.version`), para avisar si no es la del proyecto. @spec REQ-109
    pub server_version: String,
    /// Instrucciones del MCP del editor (UE 5.9), vacías si no hay. La IA integrada las recibe. @spec REQ-115
    pub instructions: String,
    /// El editor que responde es UEFN (por sus toolsets: `serverInfo` llega vacío). @spec REQ-123
    pub uefn: bool,
}

/// Ajustes persistentes del proyecto (autoría, etc.). @spec REQ-74
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSettings {
    #[serde(default)]
    pub copyright_holder: Option<String>,
}

/// Lee los ajustes del proyecto desde el directorio de configuración. @spec REQ-74
#[tauri::command]
pub fn unreal_get_project_settings(app: AppHandle) -> Result<ProjectSettings, UnrealError> {
    let path = config_dir(&app)?.join("project-settings.json");
    if path.is_file() {
        let content = std::fs::read_to_string(&path).map_err(|e| io_error(&path, &e))?;
        serde_json::from_str(&content).map_err(|e| UnrealError::Format(e.to_string()))
    } else {
        Ok(ProjectSettings::default())
    }
}

/// Guarda los ajustes del proyecto en el directorio de configuración. @spec REQ-74
#[tauri::command]
pub fn unreal_set_project_settings(app: AppHandle, settings: ProjectSettings) -> Result<(), UnrealError> {
    let dir = config_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(|e| io_error(&dir, &e))?;
    let path = dir.join("project-settings.json");
    let content = serde_json::to_string_pretty(&settings).map_err(|e| UnrealError::Format(e.to_string()))?;
    std::fs::write(&path, content).map_err(|e| io_error(&path, &e))?;
    Ok(())
}

/// Conecta y devuelve los toolsets disponibles, con sondeo de resiliencia en puertos 8000..8005. @spec REQ-02, REQ-75
#[tauri::command]
pub async fn unreal_connect(app: AppHandle, endpoint: Endpoint) -> Result<ConnectResponse, UnrealError> {
    let initial_endpoint = endpoint.clone();
    blocking(move || {
        let state = app.state::<UnrealState>();
        let initial_url = initial_endpoint.url();
        let initial_res = session_for(&state, &initial_url, true).and_then(|s| s.list_toolsets().map(|t| (t, initial_endpoint.clone(), s.server_version.clone(), s.instructions.clone())));

        let (toolsets, active_endpoint, server_version, instructions) = match initial_res {
            Ok(pair) => pair,
            // El editor está en su puerto pero ocupado: buscar en otros conectaría el proyecto con otro editor (UEFN).
            Err(busy @ UnrealError::Timeout(_)) => return Err(busy),
            Err(first_err) => {
                crate::logging::info(&format!("connect failed on {}: {}; probing ports 8000..=8005", initial_url, first_err));
                let mut found = None;
                for p in 8000..=8005 {
                    if p == initial_endpoint.port {
                        continue;
                    }
                    let probe_endpoint = Endpoint { port: p, path: initial_endpoint.path.clone() };
                    let probe_url = probe_endpoint.url();
                    if let Ok(sess) = McpSession::connect(&probe_url) {
                        if let Ok(toolsets) = sess.list_toolsets() {
                            let version = sess.server_version.clone();
                            let instructions = sess.instructions.clone();
                            if let Ok(mut sessions) = state.sessions.lock() {
                                sessions.insert(probe_url.clone(), sess);
                            }
                            crate::logging::info(&format!("auto-detected active MCP server on port {p} ({probe_url})"));
                            found = Some((toolsets, probe_endpoint, version, instructions));
                            break;
                        }
                    }
                }
                found.ok_or(first_err)?
            }
        };

        crate::logging::info(&format!("connect {}: {} toolsets, editor {}", active_endpoint.url(), toolsets.len(), if server_version.is_empty() { "?" } else { server_version.as_str() }));
        let uefn = super::uefn::toolsets::is_uefn(&toolsets);
        Ok(ConnectResponse { toolsets, endpoint: active_endpoint, server_version, instructions, uefn })
    })
    .await
}

#[tauri::command]
pub async fn unreal_list_toolsets(app: AppHandle, endpoint: Endpoint) -> Result<Vec<ToolsetSummary>, UnrealError> {
    let url = endpoint.url();
    blocking(move || with_session(&app.state::<UnrealState>(), &url, McpSession::list_toolsets)).await
}

#[tauri::command]
pub async fn unreal_describe_toolset(app: AppHandle, endpoint: Endpoint, toolset: String) -> Result<ToolsetInfo, UnrealError> {
    let url = endpoint.url();
    blocking(move || with_session(&app.state::<UnrealState>(), &url, |s| s.describe_toolset(&toolset))).await
}

/// Llama a una herramienta de un toolset (o a una de primer nivel si `toolset` está vacío).
/// La decisión de si hace falta permiso se toma ANTES, en el frontend (REQ-12). @spec REQ-02, RNF-03
#[tauri::command]
pub async fn unreal_call_tool(app: AppHandle, endpoint: Endpoint, toolset: String, tool: String, arguments: Value, timeout_secs: Option<u64>) -> Result<ToolResult, UnrealError> {
    let url = endpoint.url();
    let timeout = Duration::from_secs(timeout_secs.unwrap_or(mcp_client::DEFAULT_TIMEOUT.as_secs()).clamp(1, 900));
    blocking(move || {
        with_session(&app.state::<UnrealState>(), &url, |session| {
            if toolset.trim().is_empty() {
                session.call(&tool, arguments.clone(), timeout)
            } else {
                session.call_toolset_tool(&toolset, &tool, arguments.clone(), timeout)
            }
        })
    })
    .await
}

// ─── UEFN (REQ-123) ─────────────────────────────────────────────────

/// Filas del diagnóstico de UEFN para el proyecto `path` (`.uefnproject`): instalación, editor, proyecto abierto,
/// Python, servidor MCP y toolsets. Solo lee; nunca escribe. @spec REQ-123
#[tauri::command]
pub async fn uefn_diagnostics(app: AppHandle, path: String) -> Result<Vec<super::uefn::server::DiagnosticRow>, UnrealError> {
    use super::uefn::{discovery as uefn_discovery, server, toolsets};
    blocking(move || {
        let project_file = PathBuf::from(&path);
        let project = uefn_discovery::read_uefnproject(&project_file)?;
        let ini_text = uefn_discovery::user_ini().and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
        let install = uefn_discovery::find_uefn();
        let running = uefn_discovery::uefn_running();
        let open_file = uefn_discovery::last_project_file(&ini_text).filter(|_| running);
        let open_project = open_file.as_deref().and_then(|p| uefn_discovery::read_uefnproject(p).ok());
        let settings = server::mcp_settings(&ini_text);
        let url = mcp_client::endpoint_url(settings.port, &settings.path);
        let probe = session_for(&app.state::<UnrealState>(), &url, true)
            .and_then(|session| session.list_toolsets())
            .map(|found| server::ServerProbe { responding: true, uefn: toolsets::is_uefn(&found), verse: toolsets::verse(&found).is_some(), toolsets: found.len() })
            .unwrap_or_default();
        let log_tail = uefn_discovery::editor_log().and_then(|log| server::read_new(&log, server::LogCursor::default()).ok()).map(|(text, _)| text).unwrap_or_default();
        let input = server::DiagnosticInput {
            version: install.map(|i| i.version.version),
            running,
            open_is_selected: open_project.as_ref().is_some_and(|open| same_path(&open.path, &project.path)),
            open_title: open_project.map(|open| open.title),
            python: server::python_state(&std::fs::read_to_string(&project_file).unwrap_or_default(), &ini_text, &project.project_id),
            port: settings.port,
            bind_failed: !probe.responding && server::bind_failed(&log_tail, settings.port),
            server: probe,
            skill: skill_of(&project_file).map(|s| format!("{} · {}", s.commit, s.date).trim_matches([' ', '·']).to_string()),
        };
        Ok(server::diagnostic_rows(&input))
    })
    .await
}

// ─── Control de versiones (REQ-147) ────────────────────────────────

/// Control de versiones del proyecto y, si es Git, lo que está sin guardar. Solo lee. @spec REQ-147
#[tauri::command]
pub async fn project_versioning(app: AppHandle, project: String) -> Result<super::versioning::Versioning, UnrealError> {
    use super::versioning;
    let backups = lore_backups(&app)?;
    blocking(move || {
        let mut state = versioning::status(&project, crate::ai::detect::which("git").as_deref(), versioning::uefn_config_dir().as_deref());
        state.lore_damaged = state.uefn && super::uefn::discovery::editor_log().is_some_and(|log| super::lore::damaged(Path::new(&project), &log, &backups));
        Ok(state)
    })
    .await
}

/// Copias de la caché de Lore de antes de repararla, fuera del proyecto para que Lore no las siga.
fn lore_backups(app: &AppHandle) -> Result<PathBuf, UnrealError> {
    Ok(data_dir(app)?.join("lore-backups"))
}

/// Repara la caché de Lore de un proyecto UEFN, con UEFN cerrado. No toca los ficheros del proyecto. @spec REQ-148
#[tauri::command]
pub async fn lore_repair(app: AppHandle, project: String) -> Result<super::lore::Repair, UnrealError> {
    let backups = lore_backups(&app)?;
    blocking(move || {
        if super::uefn::discovery::uefn_running() {
            return Err(UnrealError::Conflict("uefnOpen".into()));
        }
        let program = super::lore::program().ok_or_else(|| UnrealError::NotFound("noProgram".into()))?;
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        super::lore::repair(&program, Path::new(&project), &backups, now)
    })
    .await
}

/// Crea un punto de guardado en Git con los ficheros que la persona ha visto y aceptado. @spec REQ-147
#[tauri::command]
pub async fn project_checkpoint(project: String, expected: Vec<String>) -> Result<super::versioning::Checkpoint, UnrealError> {
    blocking(move || {
        let git = crate::ai::detect::which("git").ok_or_else(|| UnrealError::NotFound("noGit".into()))?;
        super::versioning::checkpoint(&git, &crate::paths::project_folder(&project), &expected)
    })
    .await
}

// ─── Skill de Verse de Epic (REQ-124) ──────────────────────────────

fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

/// La skill instalada para el proyecto `uefnproject` (la del proyecto o la del usuario).
fn skill_of(uefnproject: &Path) -> Option<super::uefn::external::InstalledSkill> {
    let git = crate::ai::detect::which("git");
    super::uefn::external::detect(uefnproject.parent(), &home_dir(), git.as_deref())
}

/// Estado de la skill de Verse: instalada (con su versión) y si hay commits nuevos. La comprobación remota se hace
/// como mucho una vez al día y se guarda en la carpeta de configuración. @spec REQ-124
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillStatus {
    pub installed: Option<super::uefn::external::InstalledSkill>,
    pub update_available: bool,
    pub git: bool,
    pub repository: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkillCheck {
    last_check: u64,
    remote: String,
}

#[tauri::command]
pub async fn uefn_skill_status(app: AppHandle, path: String) -> Result<SkillStatus, UnrealError> {
    use super::uefn::external;
    let dir = config_dir(&app)?;
    blocking(move || {
        let git = crate::ai::detect::which("git");
        let installed = skill_of(Path::new(&path));
        let file = dir.join("uefn-skill-check.json");
        let mut check: SkillCheck = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        if installed.is_some() && external::should_check((check.last_check > 0).then_some(check.last_check), now) {
            if let Some((sha, _)) = external::remote_head(external::SKILL_REPO, git.as_deref()) {
                check = SkillCheck { last_check: now, remote: sha };
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::fs::write(&file, serde_json::to_string(&check).unwrap_or_default());
            }
        }
        let update_available = installed.as_ref().is_some_and(|s| external::has_update(s, &check.remote));
        Ok(SkillStatus { installed, update_available, git: git.is_some(), repository: external::SKILL_REPO.to_string() })
    })
    .await
}

/// Instala la skill de Verse de Epic desde GitHub en el proyecto o en la carpeta del usuario. @spec REQ-124
#[tauri::command]
pub async fn uefn_skill_install(path: String, scope: super::uefn::external::SkillScope) -> Result<super::uefn::external::InstalledSkill, UnrealError> {
    use super::uefn::external;
    blocking(move || {
        let project_dir = Path::new(&path).parent().map(Path::to_path_buf).unwrap_or_default();
        let git = crate::ai::detect::which("git");
        let target = external::skill_dir(scope, &project_dir, &home_dir());
        external::install(external::SKILL_REPO, &target, git.as_deref())?;
        skill_of(Path::new(&path)).ok_or_else(|| UnrealError::NotFound("the Verse skill was downloaded but SKILL.md is missing".into()))
    })
    .await
}

/// Actualiza la skill de Verse instalada (`git pull` o el zip de nuevo). @spec REQ-124
#[tauri::command]
pub async fn uefn_skill_update(path: String) -> Result<super::uefn::external::InstalledSkill, UnrealError> {
    blocking(move || {
        let installed = skill_of(Path::new(&path)).ok_or_else(|| UnrealError::NotFound("the Verse skill is not installed".into()))?;
        super::uefn::external::update(&installed, crate::ai::detect::which("git").as_deref())?;
        skill_of(Path::new(&path)).ok_or_else(|| UnrealError::NotFound("the Verse skill is not installed".into()))
    })
    .await
}

/// Herramientas de Verse para la IA integrada (solo con UEFN). @spec REQ-125
#[tauri::command]
pub fn uefn_verse_specs() -> Vec<Value> {
    super::uefn::verse::tool_specs()
}

/// Ejecuta una herramienta de Verse para el proyecto UEFN `project` (`.uefnproject`). @spec REQ-125
#[tauri::command]
pub async fn uefn_verse_run(name: String, args: Value, project: Option<String>) -> Result<String, UnrealError> {
    blocking(move || {
        let dir = project.as_deref().and_then(|p| Path::new(p).parent().map(Path::to_path_buf));
        super::uefn::verse::run(&name, &args, dir.as_deref()).map_err(UnrealError::NotFound)
    })
    .await
}

/// Compila el Verse del proyecto UEFN `project` (`.uefnproject`) en el editor de `endpoint`. @spec REQ-127
#[tauri::command]
pub async fn uefn_build_verse(endpoint: Endpoint, project: String) -> Result<super::uefn::verse::VerseBuild, UnrealError> {
    let url = endpoint.url();
    blocking(move || {
        let module = super::uefn::discovery::read_uefnproject(Path::new(&project)).map(|p| super::uefn::verse::module_of(&p)).unwrap_or_default();
        super::uefn::verse::build_all(&url, &module).map_err(UnrealError::Protocol)
    })
    .await
}

/// Herramientas de sesión de UEFN para la IA integrada. @spec REQ-128
#[tauri::command]
pub fn uefn_session_specs() -> Vec<Value> {
    super::uefn::session::tool_specs()
}

/// Ejecuta una herramienta de sesión de UEFN en el editor de `endpoint`. Arrancar tarda unos 2 minutos: va en un hilo
/// aparte y la conversación sigue usable. @spec REQ-128
#[tauri::command]
pub async fn uefn_session_run(endpoint: Endpoint, name: String, args: Value) -> Result<String, UnrealError> {
    let url = endpoint.url();
    blocking(move || {
        let log = super::uefn::discovery::editor_log();
        super::uefn::session::run(&name, &args, &url, log.as_deref(), &std::thread::sleep).map_err(UnrealError::Protocol)
    })
    .await
}

/// Recetas de UEFN para el menú de la conversación. @spec REQ-129
#[tauri::command]
pub fn uefn_recipes_all() -> Vec<super::uefn::recipes::UefnRecipe> {
    super::uefn::recipes::all()
}

/// Lo que se le pide a la IA al elegir una receta de UEFN. @spec REQ-129
#[tauri::command]
pub fn uefn_recipe_prompt(id: String) -> Result<String, UnrealError> {
    super::uefn::recipes::find(&id).map(|r| super::uefn::recipes::prompt(&r)).ok_or_else(|| UnrealError::NotFound(format!("unknown UEFN recipe {id}")))
}

/// Herramientas de recetas de UEFN, las mismas que en el `--mcp`. @spec REQ-129
#[tauri::command]
pub fn uefn_recipes_specs() -> Vec<Value> {
    super::uefn::recipes::tool_specs()
}

/// Ejecuta una herramienta de recetas de UEFN en el editor de `endpoint` para el proyecto `project`. @spec REQ-129
#[tauri::command]
pub async fn uefn_recipes_run(endpoint: Endpoint, project: Option<String>, name: String, args: Value) -> Result<String, UnrealError> {
    let url = endpoint.url();
    blocking(move || {
        let dir = project.as_deref().and_then(|p| Path::new(p).parent().map(Path::to_path_buf));
        super::uefn::recipes::run(&name, &args, &url, dir.as_deref()).map_err(UnrealError::Protocol)
    })
    .await
}

/// Herramientas de publicación de UEFN para la IA integrada. @spec REQ-152
#[tauri::command]
pub fn uefn_publish_specs() -> Vec<Value> {
    super::uefn::publish::tool_specs()
}

/// Ejecuta una herramienta de publicación para el proyecto UEFN `project` (`.uefnproject`). @spec REQ-152
#[tauri::command]
pub async fn uefn_publish_run(endpoint: Endpoint, project: Option<String>, name: String, args: Option<Value>) -> Result<String, UnrealError> {
    let url = endpoint.url();
    blocking(move || {
        let git = crate::ai::detect::which("git");
        super::uefn::publish::run(&name, &args.unwrap_or(Value::Null), &url, project.as_deref().map(Path::new), git.as_deref()).map_err(UnrealError::Protocol)
    })
    .await
}

/// Revisión de publicación para la vista (S199). @spec REQ-152
#[tauri::command]
pub async fn uefn_publish_review(endpoint: Endpoint, project: String) -> Result<super::uefn::publish::Review, UnrealError> {
    let url = endpoint.url();
    blocking(move || {
        let git = crate::ai::detect::which("git");
        super::uefn::publish::review(&url, Path::new(&project), git.as_deref()).map_err(UnrealError::Protocol)
    })
    .await
}

/// Tamaño del proyecto para la vista: puede tardar minutos y va en su propio hilo y conexión. @spec REQ-152
#[tauri::command]
pub async fn uefn_publish_size(endpoint: Endpoint, project: String, refresh: bool) -> Result<super::uefn::publish::Check, UnrealError> {
    let url = endpoint.url();
    blocking(move || super::uefn::publish::fetch_size(&url, Path::new(&project), refresh).map_err(UnrealError::Protocol)).await
}

/// Carpeta de un `.uefnproject`.
fn project_dir(project: &str) -> std::path::PathBuf {
    Path::new(project).parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Informe de memoria para la vista: el último cálculo de UEFN, o `None` si no hay. Solo lee. @spec REQ-153
#[tauri::command]
pub async fn uefn_publish_memory_report(endpoint: Endpoint) -> Result<Option<super::uefn::measure::MemoryReport>, UnrealError> {
    let url = endpoint.url();
    blocking(move || super::uefn::measure::memory_report(&url).map_err(UnrealError::Protocol)).await
}

/// ¿Puede esta versión de UEFN enseñar un actor o un asset en el editor (`ShowObject`, 44.10)? Solo lee. @spec REQ-160
#[tauri::command]
pub async fn uefn_show_object_available(endpoint: Endpoint) -> Result<bool, UnrealError> {
    let url = endpoint.url();
    blocking(move || Ok(super::uefn::show::available(&url))).await
}

/// «Enséñamelo»: encuadra un actor o muestra un asset en UEFN. Solo mueve la vista del editor. @spec REQ-160
#[tauri::command]
pub async fn uefn_show_object(endpoint: Endpoint, path: String) -> Result<String, UnrealError> {
    let url = endpoint.url();
    blocking(move || super::uefn::show::show(&url, &path).map_err(UnrealError::Protocol)).await
}

/// Lo medido por el Spatial Profiler para la vista, o `None` si no hay muestras. Solo lee. @spec REQ-153
#[tauri::command]
pub async fn uefn_publish_profile_report(endpoint: Endpoint) -> Result<Option<super::uefn::profiler::Profile>, UnrealError> {
    let url = endpoint.url();
    blocking(move || super::uefn::profiler::profile_report(&url).map_err(UnrealError::Protocol)).await
}

/// Si hay una prueba guiada sin terminar (la app se cerró a mitad): la vista ofrece terminarla. @spec REQ-153
#[tauri::command]
pub fn uefn_publish_profile_pending(project: String) -> bool {
    super::uefn::profiler::saved_state(&project_dir(&project)).is_some()
}

/// La ficha (`ficha.md`) o la lista de tomas (`capturas.md`) de `publish/`, o `None` si no existe. @spec REQ-155, REQ-157
#[tauri::command]
pub fn uefn_publish_read_md(project: String, name: String) -> Result<Option<String>, UnrealError> {
    super::uefn::publish_guide::read_md(&project_dir(&project), &name).map_err(UnrealError::Protocol)
}

/// Imágenes de la ficha para la vista, con la carpeta `publish/` (absoluta) para enseñarlas: se abre solo esa carpeta
/// al protocolo `asset`. Solo lee. @spec REQ-157
#[tauri::command]
pub fn uefn_publish_images_check(app: AppHandle, project: String) -> Value {
    let dir = project_dir(&project);
    let publish = dir.join(super::uefn::publish_images::PUBLISH_DIR);
    if publish.is_dir() {
        let _ = app.asset_protocol_scope().allow_directory(&publish, true);
    }
    let report = super::uefn::publish_images::check(&dir);
    serde_json::json!({ "root": publish.to_string_lossy().replace('\\', "/"), "report": report })
}

/// Progreso guardado de la guía de publicación. @spec REQ-154
#[tauri::command]
pub fn uefn_publish_guide_load(project: String) -> Option<Value> {
    super::uefn::publish_guide::load(&project_dir(&project))
}

/// Guarda el progreso de la guía en su ruta fija. @spec REQ-154
#[tauri::command]
pub fn uefn_publish_guide_save(project: String, guide: Value) -> Result<(), UnrealError> {
    super::uefn::publish_guide::save(&project_dir(&project), &guide).map_err(UnrealError::Protocol)
}

/// Huella del proyecto para saber si cambió tras marcar un paso. @spec REQ-154
#[tauri::command]
pub async fn uefn_publish_fingerprint(project: String) -> Result<super::uefn::publish_guide::Fingerprint, UnrealError> {
    blocking(move || {
        let git = crate::ai::detect::which("git");
        Ok(super::uefn::publish_guide::fingerprint(&project_dir(&project), git.as_deref()))
    })
    .await
}

/// Versión fijada de UEFNKit y si ya está descargada. @spec REQ-131
#[tauri::command]
pub fn uefn_kit_info() -> Value {
    use super::uefn::external as kit;
    let downloaded = crate::paths::data_dir().is_some_and(|dir| kit::kit_path(&dir, kit::UEFNKIT_COMMIT).is_file());
    serde_json::json!({ "version": kit::UEFNKIT_VERSION, "commit": &kit::UEFNKIT_COMMIT[..7], "repository": kit::UEFNKIT_REPO, "downloaded": downloaded })
}

/// Ejecuta una orden de UEFNKit (descargándolo antes, fijado y comprobado). `remove` y `variants` solo con
/// `confirmed`, que la app pone tras el diálogo de confirmación. @spec REQ-131
#[tauri::command]
pub async fn uefn_kit_run(command: super::uefn::external::KitCommand, confirmed: bool) -> Result<Value, UnrealError> {
    use super::uefn::external as kit;
    blocking(move || {
        let args = kit::kit_args(&command, confirmed)?;
        let data = crate::paths::data_dir().ok_or_else(|| UnrealError::Io("no data folder for UEFNKit".into()))?;
        let script = kit::ensure_kit(&data)?;
        kit::run_kit(&script, &args)
    })
    .await
}

/// Herramientas de la app que se ofrecen con UEFN (nombres y prefijos), la misma regla que el `--mcp`. @spec REQ-123
#[tauri::command]
pub fn uefn_tool_policy() -> serde_json::Value {
    serde_json::json!({ "tools": super::uefn::server::UEFN_TOOLS, "prefixes": super::uefn::server::UEFN_TOOL_PREFIXES })
}

/// Activa Python en el proyecto abierto en UEFN con su propia herramienta del MCP. Solo tras la confirmación del
/// usuario en la app: desde ese momento el Python del proyecto corre sin preguntar. @spec REQ-123
#[tauri::command]
pub async fn uefn_enable_python(app: AppHandle, endpoint: Endpoint) -> Result<(), UnrealError> {
    let url = endpoint.url();
    blocking(move || {
        with_session(&app.state::<UnrealState>(), &url, |session| {
            session.call_toolset_tool("ValkyrieToolset.ValkyriePythonToolset", "EnablePythonForMainProject", serde_json::json!({}), mcp_client::DEFAULT_TIMEOUT).map(|_| ())
        })
    })
    .await
}

// ─── Compilar el código del proyecto (REQ-22) ─────────────────────────

/// Cómo se compilan esos ficheros cambiados (Live Coding, editor cerrado o nada). @spec REQ-22
#[tauri::command]
pub fn unreal_compile_plan(paths: Vec<String>) -> super::compile::CompilePlan {
    super::compile::compile_plan(&paths)
}

/// Compila con Live Coding en el editor conectado. @spec REQ-22
#[tauri::command]
pub async fn unreal_compile_live(app: AppHandle, endpoint: Endpoint) -> Result<super::compile::CompileOutcome, UnrealError> {
    let url = endpoint.url();
    blocking(move || with_session(&app.state::<UnrealState>(), &url, super::compile::live_coding)).await
}

/// Compila el editor del proyecto con UBT; el editor tiene que estar cerrado. @spec REQ-22
#[tauri::command]
pub async fn unreal_build_project(path: String) -> Result<super::compile::CompileOutcome, UnrealError> {
    blocking(move || {
        let project = Path::new(&path);
        super::compile::build_project(&super::compile::engine_root_for(project)?, project)
    })
    .await
}

/// Captura del viewport reducida a JPEG para un modelo con visión. @spec REQ-13
#[tauri::command]
pub async fn unreal_capture_viewport(app: AppHandle, endpoint: Endpoint, annotate: bool, detail: Option<String>) -> Result<super::capture::Capture, UnrealError> {
    let high = detail.as_deref() == Some("high");
    let url = endpoint.url();
    blocking(move || with_session(&app.state::<UnrealState>(), &url, |session| super::capture::capture(session, annotate, high))).await
}

/// Estado de Kimodo con el editor abierto: el de los ficheros completado con la sonda `animation.kimodo_probe`
/// (plugins montados y token, sin su valor). Sin editor o sin toolset, se devuelve el de los ficheros. @spec REQ-132
#[tauri::command]
pub async fn unreal_kimodo_status(app: AppHandle, path: String, endpoint: Option<Endpoint>) -> Result<super::kimodo::KimodoStatus, UnrealError> {
    blocking(move || {
        let dir = Path::new(&path).parent().map(Path::to_path_buf).unwrap_or_default();
        let project = discovery::read_uproject(Path::new(&path))?;
        let engine = discovery::engine_of_project(&project).map(|(engine, _)| engine);
        let offline = super::kimodo::status(&dir, &project, engine.as_ref());
        let probed = endpoint
            .and_then(|e| run_fixed_python(&app.state::<UnrealState>(), &e.url(), super::kimodo::PROBE_CODE).ok())
            .and_then(|answer| super::kimodo::KimodoProbe::from_answer(&answer));
        let result = match probed {
            Some(probe) => super::kimodo::with_probe(&offline, &probe),
            None => offline,
        };
        Ok(result)
    })
    .await
}

// ─── Preparación ─────────────────────────────────────────────────────

/// Diagnóstico de un proyecto. @spec REQ-04
#[tauri::command]
pub async fn unreal_readiness(path: String) -> Result<Readiness, UnrealError> {
    blocking(move || prepare::readiness(Path::new(&path), &prepare::toolset_source()?)).await
}

/// Cambios que haría «Preparar» (con su diff), sin escribir nada. @spec REQ-05
#[tauri::command]
pub async fn unreal_prepare_plan(path: String, variant: Option<String>, port: Option<u16>, kimodo: Option<bool>) -> Result<PreparePlan, UnrealError> {
    blocking(move || prepare::plan_options(Path::new(&path), &prepare::toolset_source()?, prepare::Variant::parse(variant.as_deref()), port, kimodo.unwrap_or(false))).await
}

/// ¿Es `a` la misma ruta que `b`? (sin distinguir mayúsculas ni el tipo de barra, como en Windows).
pub fn same_path(a: &str, b: &str) -> bool {
    let normal = |p: &str| p.trim().trim_matches('"').replace('\\', "/").to_lowercase();
    normal(a) == normal(b)
}

/// Error si el proyecto está abierto en un editor: al cerrarse, el editor guarda sus ajustes y
/// pisaría los que escribe la preparación (Architect Review de `/plan` v0.1).
fn ensure_closed(path: &str) -> Result<(), UnrealError> {
    let open = discovery::running_editors().into_iter().any(|e| e.project.as_deref().is_some_and(|p| same_path(p, path)));
    if open {
        return Err(UnrealError::Protocol("guarda y cierra el editor de este proyecto antes de prepararlo o revertirlo".into()));
    }
    Ok(())
}

/// Aplica el plan con copia de seguridad previa; devuelve el id de la copia. @spec REQ-05
#[tauri::command]
pub async fn unreal_prepare_apply(app: AppHandle, path: String, variant: Option<String>, port: Option<u16>, kimodo: Option<bool>) -> Result<String, UnrealError> {
    let backups = data_dir(&app)?.join("backups");
    blocking(move || {
        ensure_closed(&path)?;
        let project = Path::new(&path);
        let plan = prepare::plan_options(project, &prepare::toolset_source()?, prepare::Variant::parse(variant.as_deref()), port, kimodo.unwrap_or(false))?;
        prepare::apply(project, &plan, &backups)
    })
    .await
}

/// Deshace una preparación con su copia de seguridad. @spec REQ-05
#[tauri::command]
pub async fn unreal_prepare_revert(app: AppHandle, path: String, backup: String) -> Result<(), UnrealError> {
    let backups = data_dir(&app)?.join("backups");
    blocking(move || {
        ensure_closed(&path)?;
        prepare::revert(Path::new(&path), &backups, &backup)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @spec REQ-03
    #[test]
    fn la_orden_del_editor_para_wmi_entrecomilla_rutas_con_espacios() {
        let line = editor_command_line(r"D:\Program Files\Epic Games\UE_5.8\Engine\Binaries\Win64\UnrealEditor.exe", r"D:\Mis Proyectos\Juego.uproject");
        assert_eq!(line, "\"D:\\Program Files\\Epic Games\\UE_5.8\\Engine\\Binaries\\Win64\\UnrealEditor.exe\" \"D:\\Mis Proyectos\\Juego.uproject\"");
    }

    /// @spec REQ-03
    #[test]
    fn los_recientes_van_primero_sin_duplicados_y_con_tope() {
        let dir = tempfile::tempdir().unwrap();
        for i in 0..15 {
            remember_recent(dir.path(), &format!("C:/P{i}/P{i}.uproject")).unwrap();
        }
        let recents = remember_recent(dir.path(), "c:/p3/P3.uproject").unwrap();
        assert_eq!(recents.len(), MAX_RECENTS);
        assert_eq!(recents[0], "c:/p3/P3.uproject");
        assert_eq!(recents.iter().filter(|p| p.eq_ignore_ascii_case("C:/P3/P3.uproject")).count(), 1);
        assert_eq!(load_recents(dir.path()), recents);
    }

    /// @spec REQ-05
    #[test]
    fn compara_rutas_de_proyecto_como_windows() {
        assert!(same_path(r"D:\Programacion\Unreal\DBVMCPFirst\DBVMCPFirst.uproject", "d:/programacion/unreal/dbvmcpfirst/DBVMCPFirst.uproject"));
        assert!(!same_path("D:/A/A.uproject", "D:/B/A.uproject"));
    }

    /// La app solo habla con 127.0.0.1: el frontend da puerto y ruta, nunca un host.
    /// @spec REQ-02, RNF-06
    #[test]
    fn el_endpoint_siempre_apunta_a_localhost() {
        let endpoint = Endpoint { port: 8100, path: None };
        assert_eq!(endpoint.url(), "http://127.0.0.1:8100/mcp");
        assert_eq!(Endpoint { port: 1, path: Some("x".into()) }.url(), "http://127.0.0.1:1/x");
    }

    /// Guarda y lee ajustes de proyecto de forma persistente. @spec REQ-74
    #[test]
    fn guarda_y_recupera_ajustes_de_proyecto() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("project-settings.json");
        let initial = ProjectSettings { copyright_holder: Some("David Bueno Vallejo".into()) };
        let content = serde_json::to_string_pretty(&initial).unwrap();
        std::fs::write(&path, content).unwrap();

        let read_back: ProjectSettings = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(read_back.copyright_holder.as_deref(), Some("David Bueno Vallejo"));
    }
}
