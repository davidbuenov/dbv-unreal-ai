// =============================================================================
// DBV Unreal AI — Kimodo de Epic en un proyecto de UE 5.9: estado y sonda
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-132
//
// Generar animaciones a partir de texto necesita los plugins experimentales `Kimodo` y `AnimGenOffline` de la 5.9
// (P-38), activados en el `.uproject` y montados por el editor, y un token de Hugging Face con acceso a Llama 3.
// Sin el editor se ve el motor, el `.uproject` y si hay token guardado (en los ajustes, `HF_TOKEN` o la caché de
// Hugging Face). Con el editor, la sonda `animation.kimodo_probe` dice si los plugins están montados y si hay token:
// el que el usuario pega en *Editor Preferences* no llega al `.ini` hasta cerrar el editor. Del token solo se mira si
// está vacío; su valor no sale de las comprobaciones.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::discovery::{EngineInstall, UProject};
use super::ini;

/// Plugins de Epic que hacen falta para generar.
pub const PLUGINS: [&str; 2] = ["Kimodo", "AnimGenOffline"];
/// Sección y clave del token en `EditorPerProjectUserSettings.ini` (`UKimodoSettings`, `config=EditorPerProjectUserSettings`).
const SETTINGS_SECTION: &str = "/Script/Kimodo.KimodoSettings";
const TOKEN_KEY: &str = "HuggingFaceToken";
/// Ajuste de usuario «Live Updates» de AnimGenOffline (`UAnimGenOfflineEditorUserState`, protegido en Python).
pub const LIVE_UPDATES_SECTION: &str = "/Script/AnimGenOffline.AnimGenOfflineEditorUserState";
pub const LIVE_UPDATES_KEY: &str = "bLiveUpdateEnabled";
/// Carpetas de configuración del editor según la plataforma.
const EDITOR_CONFIG_DIRS: [&str; 3] = ["WindowsEditor", "MacEditor", "LinuxEditor"];

/// En qué punto está el proyecto para generar, en el orden en que se resuelve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KimodoState {
    /// El motor no es la 5.9 (o no se conoce): aquí se importa, no se genera.
    NotUe59,
    /// Es la 5.9, pero el motor no trae los plugins.
    MissingPlugins,
    /// El motor los trae y el `.uproject` no los activa.
    NotEnabled,
    /// Activados en el `.uproject`, pero el editor abierto no los ha cargado: hay que reiniciarlo.
    RestartNeeded,
    /// Falta el token de Hugging Face.
    NoToken,
    /// Todo listo (el acceso a Llama 3 solo se sabe al generar: lo dice el log).
    Ready,
}

/// Lo que dice la sonda del editor (`animation.kimodo_probe`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct KimodoProbe {
    pub mounted: std::collections::BTreeMap<String, bool>,
    pub token_present: bool,
}

/// Estado de Kimodo en un proyecto.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KimodoStatus {
    pub state: KimodoState,
    /// El motor es 5.9 o posterior.
    pub engine_ok: bool,
    /// El motor trae los dos plugins.
    pub engine_has_plugins: bool,
    /// El `.uproject` los activa.
    pub enabled: bool,
    /// El editor los ha cargado (`None`: no se ha preguntado al editor).
    pub mounted: Option<bool>,
    /// Hay token en algún sitio (sin decir cuál es).
    pub token_present: bool,
    /// «Live Updates» está activado en el `.ini` de usuario (`None`: el `.ini` no lo dice).
    pub live_updates: Option<bool>,
}

/// `Saved/Config/<Plataforma>Editor/EditorPerProjectUserSettings.ini` del proyecto que exista.
fn user_settings_ini(project_dir: &Path) -> Option<PathBuf> {
    EDITOR_CONFIG_DIRS
        .iter()
        .map(|dir| project_dir.join("Saved").join("Config").join(dir).join("EditorPerProjectUserSettings.ini"))
        .find(|p| p.is_file())
}

/// ¿Tienen los ajustes guardados un token? Solo si el valor está vacío o no; no se devuelve. @spec REQ-132
pub fn token_in_settings(user_settings: &str) -> bool {
    ini::get(user_settings, SETTINGS_SECTION, TOKEN_KEY).is_some_and(|value| !value.trim().is_empty())
}

/// «Live Updates» según el `.ini` de usuario. @spec REQ-132
pub fn live_updates(user_settings: &str) -> Option<bool> {
    ini::get(user_settings, LIVE_UPDATES_SECTION, LIVE_UPDATES_KEY).map(|value| value.trim().eq_ignore_ascii_case("true"))
}

/// ¿Hay un `huggingface-cli login` guardado? `$HF_HOME/token` o `~/.cache/huggingface/token`, no vacío.
fn token_in_cache(hf_home: Option<&str>, home: Option<&Path>) -> bool {
    let folder = match hf_home.filter(|h| !h.trim().is_empty()) {
        Some(h) => Some(PathBuf::from(h)),
        None => home.map(|h| h.join(".cache").join("huggingface")),
    };
    folder.map(|f| f.join("token")).and_then(|f| std::fs::metadata(f).ok()).is_some_and(|m| m.is_file() && m.len() > 0)
}

/// Estado sin el editor. @spec REQ-132
pub fn status(project_dir: &Path, project: &UProject, engine: Option<&EngineInstall>) -> KimodoStatus {
    let engine_ok = engine.is_some_and(|e| (e.major, e.minor) >= (5, 9));
    let engine_has_plugins = engine_ok
        && engine.is_some_and(|e| super::prepare::engine_plugins_present(Path::new(&e.root), &PLUGINS).len() == PLUGINS.len());
    let enabled = PLUGINS.iter().all(|name| project.plugins.iter().any(|p| p.name.eq_ignore_ascii_case(name) && p.enabled));
    let settings = user_settings_ini(project_dir).and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
    let env_token = std::env::var("HF_TOKEN").is_ok_and(|t| !t.trim().is_empty());
    let token_present = token_in_settings(&settings)
        || env_token
        || token_in_cache(std::env::var("HF_HOME").ok().as_deref(), dirs::home_dir().as_deref());
    let mut found = KimodoStatus {
        state: KimodoState::NotUe59,
        engine_ok,
        engine_has_plugins,
        enabled,
        mounted: None,
        token_present,
        live_updates: live_updates(&settings),
    };
    found.state = state_of(&found);
    found
}

/// El estado que toca según lo comprobado (el primer paso que falta).
fn state_of(status: &KimodoStatus) -> KimodoState {
    if !status.engine_ok {
        KimodoState::NotUe59
    } else if !status.engine_has_plugins {
        KimodoState::MissingPlugins
    } else if !status.enabled {
        KimodoState::NotEnabled
    } else if status.mounted == Some(false) {
        KimodoState::RestartNeeded
    } else if !status.token_present {
        KimodoState::NoToken
    } else {
        KimodoState::Ready
    }
}

/// Completa el estado con la sonda del editor: plugins montados y token (la sonda manda sobre los ficheros). @spec REQ-132
pub fn with_probe(status: &KimodoStatus, probe: &KimodoProbe) -> KimodoStatus {
    let mounted = PLUGINS.iter().all(|name| probe.mounted.get(*name).copied().unwrap_or(false));
    let mut merged = status.clone();
    merged.mounted = Some(mounted);
    merged.token_present = probe.token_present;
    merged.state = state_of(&merged);
    merged
}

/// Código Python fijo de la sonda (lo ejecuta `run_fixed_python`).
pub const PROBE_CODE: &str = "import dbv_unreal_ai.animation as _a\nresult = _a.kimodo_probe()\n";

// ─── Generación por pasos (REQ-134) ──────────────────────────────────────────

/// Fotogramas por segundo del modelo (P-38 g: «Model loaded. FPS=30»).
pub const MODEL_FPS: u32 = 30;
/// Tope de la primera generación: descarga ~17,5 GB del codificador (13 min en P-38) y carga el modelo.
const GENERATION_TIMEOUT_SECS: f64 = 45.0 * 60.0;
/// Sin `[Kimodo] Description` en este tiempo tras cambiar el generador, se repite el cambio. Con el editor en segundo
/// plano, Epic agrupa los cambios con un retardo que puede pasar de 50 s (S173 en vivo: arrancó a los 55 s).
const TRIGGER_WAIT_SECS: f64 = 30.0;
/// Pausa tras abrir la secuencia: un cambio en el mismo instante no dispara la generación (lección de S171).
const AFTER_OPEN_SECS: f64 = 3.0;
/// Cada cuánto se pregunta al editor.
const POLL_SECS: f64 = 2.0;

/// Log y consola del editor en la 5.9 final; en la Preview eran `ConsoleToolset.LogsToolset` y `ConsoleToolset.ConsoleToolset`,
/// con las mismas herramientas. @spec REQ-143
const LOG_TOOLSET: &str = "Engine.LogSubsystem";
const CONSOLE_TOOLSET: &str = "Engine.ConsoleSubsystem";

/// Lo que el orquestador necesita del editor. Se implementa con una sesión MCP real y, en los tests, con un editor
/// simulado que responde como los grabados en P-38.
pub trait KimodoEditor {
    /// Ejecuta código Python FIJO de la app con `run_python` del toolset DBV y devuelve su `result`.
    fn python(&mut self, code: &str) -> Result<Value, String>;
    /// Llama a una herramienta de Epic (`EditorToolset.ObjectToolset`, `Engine.LogSubsystem`…).
    fn tool(&mut self, toolset: &str, tool: &str, arguments: Value) -> Result<Value, String>;
    /// Espera; los tests no esperan.
    fn wait(&mut self, seconds: f64);
}

/// Petición de generación, tal como se guarda en la consola del trabajo (REQ-27).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GenerateRequest {
    /// Actor del nivel con un Skeletal Mesh.
    pub actor: String,
    /// Texto en inglés tal como se envía al modelo.
    pub prompt: String,
    /// Petición original del usuario, si era otra (en su idioma).
    #[serde(default)]
    pub user_text: Option<String>,
    /// Nombre del asset y de la entrada de la biblioteca.
    pub name: String,
    pub duration_s: f64,
    pub seed: i64,
    /// `true`: el avance va al hueso `root`; `false`: en el sitio.
    pub root_motion: bool,
}

/// Avance que se enseña en la tarjeta del trabajo.
#[derive(Debug, Clone, PartialEq)]
pub struct GenerateProgress {
    pub stage: &'static str,
    pub progress: Option<f64>,
    pub note: String,
}

/// Resultado: la animación horneada y la carpeta con FBX y metadatos lista para la biblioteca.
#[derive(Debug, Clone, PartialEq)]
pub struct GenerateOutcome {
    pub sequence: String,
    pub animation: String,
    pub staging_dir: std::path::PathBuf,
    pub root_end_cm: Option<Value>,
}

/// Qué significa una línea del log de Kimodo/AnimGenOffline.
#[derive(Debug, Clone, PartialEq)]
pub enum LogSignal {
    /// La generación empezó (el cambio la disparó).
    Started,
    /// Progreso de la descarga del codificador, en %.
    Download(f64),
    /// Cargando o recargando el modelo (tras 15 min sin uso tarda ~50 s).
    Loading,
    Complete,
    Cancelled,
    /// Error, con el paso de la guía (REQ-132) que lo arregla.
    Failed(String),
    Other,
}

/// Quita cualquier token de Hugging Face (`hf_…`) de un texto que va a la consola o a la conversación. @spec REQ-132
pub fn redact(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(start) = rest.find("hf_") {
        out.push_str(&rest[..start]);
        let tail = &rest[start + 3..];
        let len = tail.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(tail.len());
        out.push_str(if len >= 8 { "hf_***" } else { &rest[start..start + 3 + len] });
        rest = &tail[len..];
    }
    out.push_str(rest);
    out
}

/// Interpreta una línea del log. Los textos de error salen de Epic (P-38) y se traducen al paso de la guía. @spec REQ-134
pub fn classify(line: &str) -> LogSignal {
    let lower = line.to_lowercase();
    if lower.contains("does not have access to the gated") || lower.contains("cannot access gated repo") {
        LogSignal::Failed("Your Hugging Face account has no access yet to meta-llama/Meta-Llama-3-8B-Instruct: request it (step 1 of «How to set up Kimodo»); if it shows PENDING, wait for Meta's approval.".into())
    } else if lower.contains("token is wrong or expired") || lower.contains("invalid user token") || lower.contains("401 client error") {
        LogSignal::Failed("The Hugging Face token is wrong or expired: create a Read token and paste it in Editor Preferences → Plugins → Kimodo (steps 2 and 3).".into())
    } else if lower.contains("generation was cancelled") {
        LogSignal::Cancelled
    } else if lower.contains("[kimodo] generation complete") {
        LogSignal::Complete
    } else if lower.contains("[kimodo] description:") {
        LogSignal::Started
    } else if let Some(percent) = download_percent(line) {
        LogSignal::Download(percent)
    } else if lower.contains("[kimodo] loading") || lower.contains("[kimodo] preparing") {
        LogSignal::Loading
    } else if lower.contains("animgenoffline: error") || lower.contains("loganimgenoffline: error") {
        LogSignal::Failed(redact(line.split("Error:").nth(1).unwrap_or(line).trim()))
    } else {
        LogSignal::Other
    }
}

/// «Downloading text encoder: 592.2 MB of ~17.5 GB» → % (P-38).
fn download_percent(line: &str) -> Option<f64> {
    let rest = line.split("Downloading text encoder:").nth(1)?;
    let mut parts = rest.split_whitespace();
    let done: f64 = parts.next()?.parse().ok()?;
    let done_unit = parts.next()?;
    let total: f64 = parts.nth(1)?.trim_start_matches('~').parse().ok()?;
    let total_unit = parts.next()?;
    let to_mb = |value: f64, unit: &str| if unit.eq_ignore_ascii_case("GB") { value * 1024.0 } else { value };
    let total_mb = to_mb(total, total_unit);
    (total_mb > 0.0).then(|| (to_mb(done, done_unit) / total_mb * 100.0).clamp(0.0, 100.0))
}

/// Marca de tiempo de una línea del log (`[2026.11.29-20.05.21:560]`), que se ordena como texto.
fn timestamp(line: &str) -> Option<&str> {
    line.strip_prefix('[').and_then(|l| l.get(..23))
}

/// Líneas del log del editor posteriores a `since`, por MCP (el fichero tarda en volcarse: lección de S171).
fn new_log_lines(editor: &mut impl KimodoEditor, since: &str) -> Result<Vec<String>, String> {
    let value = editor.tool(LOG_TOOLSET, "GetLogEntries", json_args(&[("pattern", "(?i)\\[Kimodo\\]|AnimGenOffline|gated|hugging face".into()), ("maxEntries", 200.into()), ("maxCharsPerEntry", 600.into())]))?;
    let lines = match value {
        Value::Array(items) => items.into_iter().filter_map(|v| v.as_str().map(str::to_string)).collect::<Vec<_>>(),
        Value::String(text) => serde_json::from_str::<Vec<String>>(&text).unwrap_or_default(),
        _ => Vec::new(),
    };
    Ok(lines.into_iter().filter(|l| timestamp(l).is_some_and(|t| t > since)).collect())
}

/// Marca de tiempo de la última línea del log ahora mismo: solo cuentan las líneas posteriores.
fn log_marker(editor: &mut impl KimodoEditor) -> String {
    let value = editor
        .tool(LOG_TOOLSET, "GetLogEntries", json_args(&[("maxEntries", 1.into()), ("maxCharsPerEntry", 40.into())]))
        .unwrap_or(Value::Null);
    let last = match value {
        Value::Array(items) => items.last().and_then(Value::as_str).map(str::to_string),
        Value::String(text) => serde_json::from_str::<Vec<String>>(&text).ok().and_then(|v| v.last().cloned()),
        _ => None,
    };
    last.and_then(|l| timestamp(&l).map(str::to_string)).unwrap_or_default()
}

fn json_args(pairs: &[(&str, Value)]) -> Value {
    Value::Object(pairs.iter().map(|(k, v)| ((*k).to_string(), v.clone())).collect())
}

/// Llama a `dbv_unreal_ai.animation.<function>(**payload)` y exige `success`.
fn animation_call(editor: &mut impl KimodoEditor, function: &str, payload: Value) -> Result<Value, String> {
    let value = editor.python(&super::animation_tools::code("animation", function, &payload))?;
    if value.get("success") != Some(&Value::Bool(true)) {
        return Err(format!("{function}: {}", value.get("error").and_then(Value::as_str).unwrap_or("failed in the editor")));
    }
    Ok(value)
}

/// Pregunta por una operación asíncrona hasta que acaba (`step`), con un tope.
fn until_done(editor: &mut impl KimodoEditor, job: &str, limit_secs: f64) -> Result<Value, String> {
    let mut waited = 0.0;
    let mut last = Value::Null;
    while waited <= limit_secs {
        last = animation_call(editor, "step", serde_json::json!({ "job": job }))?;
        if last.get("done") == Some(&Value::Bool(true)) {
            break;
        }
        editor.wait(POLL_SECS / 2.0);
        waited += POLL_SECS / 2.0;
    }
    let result = if last.get("done") == Some(&Value::Bool(true)) { Ok(last) } else { Err(format!("the editor did not finish {job} in {limit_secs} s")) };
    result
}

/// Cambia el generador de Kimodo con la herramienta de Epic (Python no ve su clase: P-38 a).
fn set_generator(editor: &mut impl KimodoEditor, generator: &str, values: Value) -> Result<(), String> {
    let set = editor.tool("EditorToolset.ObjectToolset", "SetProperties", serde_json::json!({ "instance": { "refPath": generator }, "values": values.to_string() }))?;
    let result = if set == Value::Bool(false) { Err(format!("the editor refused to change {generator}")) } else { Ok(()) };
    result
}

/// Variable de la 5.9 (plugin Unreal Canvas) que deja al editor a ritmo completo en segundo plano «para que el
/// trabajo de los agentes no se retrase». Con el editor ralentizado, la generación automática de AnimGenOffline,
/// que vive en el tick del modo de edición, tardó de 55 a más de 160 s en arrancar; sin la ralentización, 0,6 s
/// (S173 en vivo).
pub const THROTTLE_CVAR: &str = "UnrealCanvas.ThrottleInBackground";

/// Genera una animación de punta a punta con el Kimodo de Epic: secuencia propia, texto, generación vigilada en el
/// log, horneado, root motion opcional y exportación a FBX con metadatos en `staging_dir`. Mientras dura, quita la
/// ralentización del editor en segundo plano ([`THROTTLE_CVAR`]) y la deja como estaba al acabar, también si
/// falla. Sin esa variable, sigue con las esperas largas. @spec REQ-134
pub fn generate(editor: &mut impl KimodoEditor, request: &GenerateRequest, staging_dir: &Path, report: &mut impl FnMut(GenerateProgress)) -> Result<GenerateOutcome, String> {
    let previous = editor
        .tool(CONSOLE_TOOLSET, "GetCVarValue", serde_json::json!({ "name": THROTTLE_CVAR }))
        .ok()
        .and_then(|v| v.as_str().map(str::to_string));
    if previous.is_some() {
        let _ = editor.tool(CONSOLE_TOOLSET, "SetCVarValue", serde_json::json!({ "name": THROTTLE_CVAR, "value": "false" }));
    }
    let outcome = generate_steps(editor, request, staging_dir, report);
    if let Some(value) = previous {
        let _ = editor.tool(CONSOLE_TOOLSET, "SetCVarValue", serde_json::json!({ "name": THROTTLE_CVAR, "value": value }));
    }
    outcome
}

/// Los pasos de [`generate`].
fn generate_steps(editor: &mut impl KimodoEditor, request: &GenerateRequest, staging_dir: &Path, report: &mut impl FnMut(GenerateProgress)) -> Result<GenerateOutcome, String> {
    let frames = (request.duration_s.clamp(1.0, 20.0) * f64::from(MODEL_FPS)).round() as i64;
    report(GenerateProgress { stage: "running", progress: Some(2.0), note: format!("creating the sequence for {}", request.actor) });
    let created = animation_call(editor, "create_generation", serde_json::json!({ "actor_label": request.actor, "name": request.name, "frames": frames }))?;
    let job = created["job"].as_str().unwrap_or_default().to_string();
    let section = until_done(editor, &job, 60.0)?;
    let generator = section["pose_generator"].as_str().ok_or("the generated section has no Kimodo generator")?.to_string();
    let track = section["track"].as_str().unwrap_or_default().to_string();
    let sequence = section["sequence"].as_str().unwrap_or_default().to_string();
    editor.wait(AFTER_OPEN_SECS);
    let since = log_marker(editor);
    let values = serde_json::json!({ "animDescriptionOverride": request.prompt, "randomSeed": request.seed, "numVariations": 1, "movementSource": "GeneratedAnimation" });
    set_generator(editor, &generator, values)?;
    report(GenerateProgress { stage: "running", progress: Some(5.0), note: format!("text sent to Kimodo: {}", request.prompt) });
    let mut waited = 0.0;
    let mut started = false;
    let mut retried = false;
    let mut finished: Option<Result<(), String>> = None;
    while finished.is_none() && waited <= GENERATION_TIMEOUT_SECS {
        editor.wait(POLL_SECS);
        waited += POLL_SECS;
        for line in new_log_lines(editor, &since)? {
            match classify(&line) {
                LogSignal::Started => started = true,
                LogSignal::Download(percent) => report(GenerateProgress { stage: "downloading", progress: Some(5.0 + percent * 0.7), note: format!("first use: downloading the Llama 3 text encoder ({percent:.0}%)") }),
                LogSignal::Loading => report(GenerateProgress { stage: "running", progress: None, note: "loading the Kimodo model (about a minute after 15 idle minutes)".into() }),
                LogSignal::Complete if started => finished = Some(Ok(())),
                LogSignal::Cancelled => finished = Some(Err("the generation was cancelled in the editor (the section was edited while it ran?)".into())),
                LogSignal::Failed(reason) => finished = Some(Err(reason)),
                _ => {}
            }
        }
        if !started && !retried && waited >= TRIGGER_WAIT_SECS {
            // Un cambio al mismo tiempo que se abre la secuencia no dispara la generación (S171): se repite una vez,
            // con dos cambios seguidos que el retardo de Epic agrupa en una sola generación con la semilla pedida.
            set_generator(editor, &generator, serde_json::json!({ "randomSeed": request.seed + 1 }))?;
            set_generator(editor, &generator, serde_json::json!({ "randomSeed": request.seed }))?;
            retried = true;
        } else if !started && retried && waited >= 5.0 * TRIGGER_WAIT_SECS {
            finished = Some(Err("Kimodo did not start: «Live Updates» seems to be off (Sequencer → AnimGenOffline menu → Options → Live Updates, step 4 of «How to set up Kimodo»).".into()));
        }
    }
    finished.unwrap_or_else(|| Err(format!("Kimodo did not finish in {} minutes", GENERATION_TIMEOUT_SECS / 60.0)))?;
    report(GenerateProgress { stage: "downloading", progress: Some(80.0), note: "baking the animation".into() });
    let bake = animation_call(editor, "bake_start", serde_json::json!({ "track_path": track, "actor_label": request.actor, "name": request.name }))?;
    let baked = until_done(editor, bake["job"].as_str().unwrap_or_default(), 120.0)?;
    let animation = baked["animation"].as_str().unwrap_or_default().to_string();
    let root_end_cm = if request.root_motion {
        let moved = animation_call(editor, "write_root_motion", serde_json::json!({ "sequence_path": sequence, "actor_label": request.actor, "animation_path": animation }))?;
        moved.get("end_cm").cloned()
    } else {
        None
    };
    report(GenerateProgress { stage: "downloading", progress: Some(92.0), note: "exporting to FBX for the Library".into() });
    let extra = serde_json::json!({ "prompt": request.prompt, "user_text": request.user_text, "seed": request.seed, "name": request.name, "actor": request.actor, "sequence": sequence, "provider": "kimodo" });
    animation_call(editor, "export_animation", serde_json::json!({ "asset_path": animation, "out_dir": staging_dir.to_string_lossy(), "extra": extra }))?;
    let result = GenerateOutcome { sequence, animation, staging_dir: staging_dir.to_path_buf(), root_end_cm };
    Ok(result)
}

// ─── El editor real y el trabajo en segundo plano (REQ-134) ──────────────────

/// `KimodoEditor` sobre una sesión MCP propia (el trabajo corre en su hilo, sin la sesión de quien lo lanzó).
pub struct SessionEditor {
    session: super::mcp_client::McpSession,
    dbv: String,
}

impl SessionEditor {
    /// Abre una sesión con el editor de `url` y localiza el toolset DBV.
    pub fn connect(url: &str) -> Result<Self, String> {
        let session = super::mcp_client::McpSession::connect(url).map_err(|e| e.to_string())?;
        let dbv = session
            .list_toolsets()
            .map_err(|e| e.to_string())?
            .into_iter()
            .find(|t| t.name.contains("DBVUnrealAI"))
            .map(|t| t.name)
            .ok_or("the DBV Unreal AI toolset is not installed: prepare the project in the app")?;
        Ok(SessionEditor { session, dbv })
    }
}

/// El editor rechaza las llamadas mientras hace una tarea lenta (comprimir la animación recién horneada, exportar…):
/// «Not run: the Unreal Editor is running a slow task… This call made no changes». Se reintenta sin riesgo (S173).
const SLOW_TASK: &str = "running a slow task";
const SLOW_TASK_RETRIES: u32 = 60;

impl SessionEditor {
    /// Llama a una herramienta y, si el editor estaba en una tarea lenta, espera y repite.
    fn call_retrying(&self, toolset: &str, tool: &str, arguments: Value, timeout: std::time::Duration) -> Result<super::mcp_client::ToolResult, String> {
        let mut attempt = 0;
        let mut ran = self.session.call_toolset_tool(toolset, tool, arguments.clone(), timeout).map_err(|e| e.to_string());
        while attempt < SLOW_TASK_RETRIES && matches!(&ran, Ok(r) if r.text.contains(SLOW_TASK)) {
            std::thread::sleep(std::time::Duration::from_secs(2));
            attempt += 1;
            ran = self.session.call_toolset_tool(toolset, tool, arguments.clone(), timeout).map_err(|e| e.to_string());
        }
        ran
    }
}

impl KimodoEditor for SessionEditor {
    fn python(&mut self, code: &str) -> Result<Value, String> {
        let ran = self.call_retrying(&self.dbv.clone(), "run_python", serde_json::json!({ "code": code }), std::time::Duration::from_secs(120))?;
        let report = ran.value.ok_or_else(|| format!("unexpected answer from the editor: {}", redact(&ran.text)))?;
        let result = match report.get("result").filter(|v| !v.is_null()) {
            Some(value) => Ok(value.clone()),
            None => Err(redact(report.get("error").and_then(Value::as_str).unwrap_or("the editor ran the code but returned nothing"))),
        };
        result
    }

    fn tool(&mut self, toolset: &str, tool: &str, arguments: Value) -> Result<Value, String> {
        let ran = self.call_retrying(toolset, tool, arguments, std::time::Duration::from_secs(60))?;
        let result = match (ran.is_error, ran.value) {
            (true, _) => Err(redact(&ran.text)),
            (false, Some(value)) => Ok(value),
            (false, None) => Ok(Value::String(ran.text)),
        };
        result
    }

    fn wait(&mut self, seconds: f64) {
        std::thread::sleep(std::time::Duration::from_secs_f64(seconds));
    }
}

/// Editores con una generación en marcha (por URL): una a la vez por editor (REQ-134).
static RUNNING: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Lanza una generación en segundo plano como trabajo de `generation_jobs` (proveedor `kimodo`, coste 0) y devuelve su
/// id. Al acabar, la animación queda en la biblioteca. @spec REQ-134
pub fn start_job(url: &str, request: GenerateRequest, board: crate::generation::jobs::JobBoard, library: crate::library::Library, source: &str, hook: crate::generation::jobs::Hook) -> Result<String, String> {
    if !claim_editor(url) {
        return Err("another animation is being generated in this editor: wait for it to finish (generation_jobs)".into());
    }
    let now = crate::library::now_secs();
    let millis = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let mut record = crate::generation::jobs::JobRecord {
        id: format!("kimodo-{millis}"),
        source: source.into(),
        kind: "text_to_animation".into(),
        name: request.name.clone(),
        prompt: request.prompt.clone(),
        endpoint: KIMODO_ENDPOINT.into(),
        request: serde_json::to_value(&request).unwrap_or(Value::Null),
        stage: "running".into(),
        progress: Some(0.0),
        task_id: None,
        estimated_credits: 0.0,
        submitted: false,
        refunded: false,
        parent: None,
        output: Value::Null,
        credits: Some(0.0),
        started_at: now,
        updated_at: now,
        entry_id: None,
        error: None,
        log: vec![format!("+0s Kimodo (UE 5.9): {}", request.prompt)],
    };
    let publish = move |record: &crate::generation::jobs::JobRecord, board: &crate::generation::jobs::JobBoard| {
        let _ = board.write(record);
        hook(record);
    };
    publish(&record, &board);
    let id = record.id.clone();
    let url = url.to_string();
    std::thread::spawn(move || {
        let staging = std::env::temp_dir().join(format!("dbv_kimodo_{}", record.id));
        let outcome = SessionEditor::connect(&url).and_then(|mut editor| {
            generate(&mut editor, &request, &staging, &mut |step: GenerateProgress| {
                record.stage = step.stage.into();
                record.progress = step.progress.or(record.progress);
                record.updated_at = crate::library::now_secs();
                record.log.push(format!("+{}s {}", record.updated_at.saturating_sub(record.started_at), redact(&step.note)));
                publish(&record, &board);
            })
        });
        let saved = outcome.and_then(|done| {
            let entry = library.import_animation(&done.staging_dir, Some(&request.name)).map_err(|e| e.to_string())?;
            Ok((done, entry))
        });
        match saved {
            Ok((done, entry)) => {
                record.stage = "done".into();
                record.progress = Some(100.0);
                record.entry_id = Some(entry.id);
                record.output = serde_json::json!({ "animation": done.animation, "sequence": done.sequence, "root_end_cm": done.root_end_cm });
            }
            Err(error) => {
                record.stage = "failed".into();
                record.error = Some(redact(&error));
            }
        }
        record.updated_at = crate::library::now_secs();
        publish(&record, &board);
        let _ = std::fs::remove_dir_all(&staging);
        release_editor(&url);
    });
    Ok(id)
}

/// Reserva el editor para una generación; `false` si ya tiene una en marcha. @spec REQ-134
fn claim_editor(url: &str) -> bool {
    RUNNING
        .lock()
        .map(|mut running| {
            let free = !running.iter().any(|u| u == url);
            if free {
                running.push(url.to_string());
            }
            free
        })
        .unwrap_or(false)
}

/// Deja libre el editor al acabar la generación, bien o mal.
fn release_editor(url: &str) {
    if let Ok(mut running) = RUNNING.lock() {
        running.retain(|u| u != url);
    }
}

/// Endpoint con el que los trabajos de Kimodo se distinguen de los de Tripo y World Labs (`JobRecord::service`).
pub const KIMODO_ENDPOINT: &str = "kimodo://AnimGenOffline";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unreal::discovery::PluginEntry;

    const SECRET: &str = "hf_SECRETO1234567890abcdef";

    /// Una generación a la vez por editor; otro editor no espera, y al acabar se puede volver a generar. @spec REQ-134
    #[test]
    fn una_generacion_a_la_vez_por_editor() {
        let (a, b) = ("http://127.0.0.1:18990/mcp", "http://127.0.0.1:18991/mcp");
        assert!(claim_editor(a));
        assert!(!claim_editor(a), "el mismo editor ya está generando");
        assert!(claim_editor(b), "otro editor no espera");
        release_editor(a);
        assert!(claim_editor(a), "al acabar, se puede volver a generar");
        release_editor(a);
        release_editor(b);
    }

    fn engine(root: &Path, minor: u32) -> EngineInstall {
        EngineInstall { version: format!("5.{minor}.0"), major: 5, minor, patch: 0, root: root.to_string_lossy().to_string(), editor: String::new(), editor_exists: true }
    }

    fn project(enabled: &[&str]) -> UProject {
        let plugins = enabled.iter().map(|n| PluginEntry { name: (*n).into(), enabled: true }).collect();
        UProject { path: String::new(), name: "Demo".into(), engine_association: "5.9".into(), modules: vec![], plugins, has_cpp: false, engine_version: String::new() }
    }

    fn engine_with_plugins(dir: &Path) -> PathBuf {
        let root = dir.join("UE_5.9");
        for (folder, name) in [("Kimodo", "Kimodo"), ("AnimGenOffline", "AnimGenOffline")] {
            let p = root.join("Engine/Plugins/Experimental/Animation").join(folder);
            std::fs::create_dir_all(&p).unwrap();
            std::fs::write(p.join(format!("{name}.uplugin")), "{}").unwrap();
        }
        root
    }

    /// Editor simulado que responde como `PruebaUnreal59` en P-38 y S171. `trigger_on` es el número de `SetProperties`
    /// que dispara la generación (2 = el primero se pierde, como al abrir la secuencia); `log` son las líneas que
    /// aparecen después.
    struct FakeEditor {
        trigger_on: usize,
        log: Vec<&'static str>,
        sets: Vec<Value>,
        steps: usize,
        calls: Vec<String>,
        cvars: Vec<String>,
    }

    impl FakeEditor {
        fn new(trigger_on: usize, log: Vec<&'static str>) -> Self {
            FakeEditor { trigger_on, log, sets: vec![], steps: 0, calls: vec![], cvars: vec![] }
        }
    }

    impl KimodoEditor for FakeEditor {
        fn python(&mut self, code: &str) -> Result<Value, String> {
            let function = code.rsplit("_a.").next().unwrap_or("").split('(').next().unwrap_or("").to_string();
            self.calls.push(function.clone());
            let generator = "/Game/DBV/Animations/Sequences/LS_zz.LS_zz:MovieScene_0.MovieSceneAnimationMixerTrack_0.AnimGenOfflineGeneratorSection_0.KimodoPoseGenerator_0";
            let value = match function.as_str() {
                "create_generation" => serde_json::json!({ "success": true, "job": "LS_zz-1" }),
                "bake_start" => serde_json::json!({ "success": true, "job": "zz-bake" }),
                "step" => {
                    self.steps += 1;
                    let done = self.steps.is_multiple_of(2);
                    serde_json::json!({ "success": true, "done": done, "pose_generator": generator, "track": "/Game/T", "sequence": "/Game/DBV/Animations/Sequences/LS_zz.LS_zz", "animation": "/Game/DBV/Animations/zz.zz" })
                }
                "write_root_motion" => serde_json::json!({ "success": true, "end_cm": [1.2, 120.9, 0.0] }),
                "export_animation" => serde_json::json!({ "success": true }),
                _ => serde_json::json!({ "success": false, "error": "unexpected" }),
            };
            Ok(value)
        }

        fn tool(&mut self, toolset: &str, tool: &str, arguments: Value) -> Result<Value, String> {
            let value = match (toolset, tool) {
                ("EditorToolset.ObjectToolset", "SetProperties") => {
                    self.sets.push(serde_json::from_str(arguments["values"].as_str().unwrap_or("{}")).unwrap_or(Value::Null));
                    Value::Bool(true)
                }
                (_, "GetCVarValue") => Value::String("true".into()),
                (_, "SetCVarValue") => {
                    self.cvars.push(arguments["value"].as_str().unwrap_or("").to_string());
                    Value::Null
                }
                (LOG_TOOLSET, "GetLogEntries") if arguments["maxEntries"] == 1 => serde_json::json!(["[2026.11.29-20.03.59:605][282]LogAssetEditorSubsystem: Opening Asset editor"]),
                (LOG_TOOLSET, "GetLogEntries") => {
                    let old = "[2026.11.29-19.37.15:032][240]LogLearning: Display: Subprocess: [Kimodo] Generation complete.";
                    let mut lines = vec![old.to_string()];
                    if self.sets.len() >= self.trigger_on {
                        lines.extend(self.log.iter().map(|l| (*l).to_string()));
                    }
                    serde_json::json!(lines)
                }
                _ => Value::Null,
            };
            Ok(value)
        }

        fn wait(&mut self, _seconds: f64) {}
    }

    fn request(root_motion: bool) -> GenerateRequest {
        GenerateRequest { actor: "zz_Manny_Kimodo".into(), prompt: "A person jumps forward twice and then raises both arms.".into(), user_text: Some("salta dos veces".into()), name: "zz_Saltos".into(), duration_s: 5.0, seed: 21, root_motion }
    }

    const STARTED: &str = "[2026.11.29-20.04.23:920][370]LogLearning: Display: Subprocess: [Kimodo] Description: 'A person jumps forward twice and then raises both arms.'";
    const COMPLETE: &str = "[2026.11.29-20.05.21:560][638]LogLearning: Display: Subprocess: [Kimodo] Generation complete.";

    /// El primer cambio se pierde (secuencia recién abierta), se repite una vez y la generación sigue hasta el FBX;
    /// una línea vieja de «Generation complete» no cuenta. @spec REQ-134
    #[test]
    fn genera_reintenta_una_vez_y_hornea_con_root_motion() {
        let mut editor = FakeEditor::new(2, vec![STARTED, "[2026.11.29-20.04.37:717][399]LogLearning: Display: Subprocess: [Kimodo] Loading text encoder: Unloading and merging model (435 / 645)", COMPLETE]);
        let mut notes = Vec::new();
        let outcome = generate(&mut editor, &request(true), Path::new("C:/tmp/zz"), &mut |p| notes.push(p.note)).unwrap();
        assert_eq!(outcome.animation, "/Game/DBV/Animations/zz.zz");
        assert_eq!(outcome.root_end_cm, Some(serde_json::json!([1.2, 120.9, 0.0])));
        assert_eq!(editor.sets[0]["animDescriptionOverride"], "A person jumps forward twice and then raises both arms.");
        assert_eq!((editor.sets[0]["randomSeed"].as_i64(), editor.sets[0]["movementSource"].as_str()), (Some(21), Some("GeneratedAnimation")));
        assert_eq!(editor.sets.last().unwrap()["randomSeed"].as_i64(), Some(21), "the retry ends on the requested seed");
        assert_eq!(editor.calls, ["create_generation", "step", "step", "bake_start", "step", "step", "write_root_motion", "export_animation"]);
        assert!(notes.iter().any(|n| n.contains("loading the Kimodo model")));
        assert_eq!(editor.cvars, ["false", "true"], "throttling is lifted during the generation and restored");
    }

    /// En el sitio, sin `write_root_motion`. @spec REQ-134
    #[test]
    fn en_el_sitio_no_escribe_root_motion() {
        let mut editor = FakeEditor::new(1, vec![STARTED, COMPLETE]);
        let outcome = generate(&mut editor, &request(false), Path::new("C:/tmp/zz"), &mut |_| {}).unwrap();
        assert_eq!(outcome.root_end_cm, None);
        assert!(!editor.calls.contains(&"write_root_motion".to_string()));
        assert_eq!(editor.sets.len(), 1);
    }

    /// Acceso pendiente a Llama 3 (texto real de P-38) → el paso de la guía; sin hornear. @spec REQ-134, REQ-132
    #[test]
    fn el_acceso_pendiente_se_explica_con_la_guia() {
        let mut editor = FakeEditor::new(1, vec![STARTED, "[2026.11.29-20.04.30:325][ 85]AnimGenOffline: Error: Your Hugging Face token does not have access to the gated text encoder repo."]);
        let error = generate(&mut editor, &request(true), Path::new("C:/tmp/zz"), &mut |_| {}).unwrap_err();
        assert!(error.contains("PENDING") && error.contains("step 1"), "{error}");
        assert!(!editor.calls.contains(&"bake_start".to_string()));
        assert_eq!(editor.cvars, ["false", "true"], "restored even when the generation fails");
    }

    /// Si ni el reintento la dispara, es que «Live Updates» está desactivado. @spec REQ-134
    #[test]
    fn sin_live_updates_lo_dice() {
        let mut editor = FakeEditor::new(99, vec![STARTED, COMPLETE]);
        let error = generate(&mut editor, &request(true), Path::new("C:/tmp/zz"), &mut |_| {}).unwrap_err();
        assert!(error.contains("Live Updates"), "{error}");
        assert_eq!(editor.sets.len(), 3);
    }

    /// Descarga en % (texto de P-38), cancelación y el token nunca sale en claro. @spec REQ-134, REQ-132
    #[test]
    fn clasifica_las_lineas_y_oculta_el_token() {
        assert_eq!(classify("[2026.11.29-19.24.25:617][850]LogLearning: Display: Subprocess: [Kimodo] Downloading text encoder: 592.2 MB of ~17.5 GB"), LogSignal::Download(592.2 / (17.5 * 1024.0) * 100.0));
        assert_eq!(classify("AnimGenOffline: Generation was cancelled."), LogSignal::Cancelled);
        assert_eq!(classify("[x] LogAnimGenOffline: Display: IK Rig applied"), LogSignal::Other);
        assert_eq!(redact(&format!("token {SECRET} and hf_ab")), "token hf_*** and hf_ab");
        match classify(&format!("[x] AnimGenOffline: Error: bad header {SECRET}")) {
            LogSignal::Failed(reason) => assert!(!reason.contains(SECRET) && reason.contains("hf_***"), "{reason}"),
            other => panic!("{other:?}"),
        }
    }

    /// Los toolsets de Epic que usa la generación existen en la 5.9 final (en la Preview tenían otro nombre). @spec REQ-143
    #[test]
    fn los_toolsets_que_usa_existen_en_la_5_9_final() {
        let list = include_str!("../../../tests/fixtures/unreal-mcp/ue-5.9.0/list_toolsets.response.json");
        for toolset in [LOG_TOOLSET, CONSOLE_TOOLSET, "EditorToolset.ObjectToolset"] {
            assert!(list.contains(&format!("- {toolset}: ")), "{toolset}");
        }
    }

    /// EN VIVO, a mano: `cargo test --lib generacion_en_vivo -- --ignored --nocapture` con `PruebaUnreal59` (5.9)
    /// abierto en el puerto de `DBV_LIVE_PORT` (8000 si falta), el toolset con `animation.py` y un actor `zz_Manny_Kimodo`. Recorre el camino real de punta
    /// a punta con una sesión MCP propia. @spec REQ-134
    #[test]
    #[ignore]
    fn generacion_en_vivo_en_prueba_unreal_59() {
        let mut editor = SessionEditor::connect(&format!("http://127.0.0.1:{}/mcp", std::env::var("DBV_LIVE_PORT").unwrap_or_else(|_| "8000".into()))).expect("editor 5.9 abierto");
        let staging = std::env::temp_dir().join("dbv_kimodo_live");
        let request = GenerateRequest { actor: "zz_Manny_Kimodo".into(), prompt: "A person sits down on the floor and then stands up.".into(), user_text: Some("se sienta en el suelo y se levanta".into()), name: "zz_S173_SitStand".into(), duration_s: 6.0, seed: 5, root_motion: true };
        let outcome = generate(&mut editor, &request, &staging, &mut |p| println!("[{}] {:?} {}", p.stage, p.progress, p.note)).expect("generación");
        println!("{outcome:?}");
        assert!(staging.join("animation_metadata.json").is_file());
        let meta: Value = serde_json::from_str(&std::fs::read_to_string(staging.join("animation_metadata.json")).unwrap()).unwrap();
        assert_eq!((meta["frames"].as_u64(), meta["fps"].as_u64()), (Some(180), Some(30)));
        assert_eq!(meta["prompt"], "A person sits down on the floor and then stands up.");
    }

    /// La 5.8 no genera, aunque el `.uproject` citara los plugins. @spec REQ-132
    #[test]
    fn en_la_58_no_se_genera() {
        let dir = tempfile::tempdir().unwrap();
        let root = engine_with_plugins(dir.path());
        let found = status(&dir.path().join("Demo"), &project(&PLUGINS), Some(&engine(&root, 8)));
        assert_eq!(found.state, KimodoState::NotUe59);
        assert!(!found.engine_has_plugins);
    }

    /// 5.9 sin los plugins en el motor, con ellos sin activar y con ellos activados. @spec REQ-132
    #[test]
    fn resuelve_motor_y_uproject_en_orden() {
        let dir = tempfile::tempdir().unwrap();
        let bare = dir.path().join("UE_5.9_bare");
        std::fs::create_dir_all(bare.join("Engine/Plugins")).unwrap();
        assert_eq!(status(dir.path(), &project(&[]), Some(&engine(&bare, 9))).state, KimodoState::MissingPlugins);
        let root = engine_with_plugins(dir.path());
        assert_eq!(status(dir.path(), &project(&["Kimodo"]), Some(&engine(&root, 9))).state, KimodoState::NotEnabled);
        let ready = status(dir.path(), &project(&PLUGINS), Some(&engine(&root, 9)));
        assert!(ready.engine_has_plugins && ready.enabled);
        assert!(matches!(ready.state, KimodoState::NoToken | KimodoState::Ready));
    }

    /// El token de los ajustes cuenta sin salir de la comprobación, y «Live Updates» se lee del mismo `.ini`. @spec REQ-132
    #[test]
    fn token_y_live_updates_del_ini_sin_exponer_el_valor() {
        let ini_text = format!("[/Script/Kimodo.KimodoSettings]\nHuggingFaceToken={SECRET}\n\n[{LIVE_UPDATES_SECTION}]\nbLiveUpdateEnabled=True\n");
        assert!(token_in_settings(&ini_text));
        assert!(!token_in_settings("[/Script/Kimodo.KimodoSettings]\nHuggingFaceToken=\n"));
        assert_eq!(live_updates(&ini_text), Some(true));
        assert_eq!(live_updates("[Other]\nX=1\n"), None);
        let dir = tempfile::tempdir().unwrap();
        let cfg = dir.path().join("Saved/Config/WindowsEditor");
        std::fs::create_dir_all(&cfg).unwrap();
        std::fs::write(cfg.join("EditorPerProjectUserSettings.ini"), &ini_text).unwrap();
        let root = engine_with_plugins(dir.path());
        let found = status(dir.path(), &project(&PLUGINS), Some(&engine(&root, 9)));
        assert!(found.token_present);
        assert_eq!(found.live_updates, Some(true));
        assert!(!format!("{found:?}").contains(SECRET) && !serde_json::to_string(&found).unwrap().contains(SECRET));
    }

    /// `$HF_HOME/token` o la caché del perfil, y un fichero vacío no cuenta. @spec REQ-132
    #[test]
    fn token_de_la_cache_de_hugging_face() {
        let dir = tempfile::tempdir().unwrap();
        assert!(!token_in_cache(None, Some(dir.path())));
        let cache = dir.path().join(".cache/huggingface");
        std::fs::create_dir_all(&cache).unwrap();
        std::fs::write(cache.join("token"), "").unwrap();
        assert!(!token_in_cache(None, Some(dir.path())));
        std::fs::write(cache.join("token"), SECRET).unwrap();
        assert!(token_in_cache(None, Some(dir.path())));
        let custom = dir.path().join("hf");
        std::fs::create_dir_all(&custom).unwrap();
        std::fs::write(custom.join("token"), SECRET).unwrap();
        assert!(token_in_cache(Some(custom.to_str().unwrap()), None));
    }

    /// La sonda manda: sin montar pide reiniciar; montados y con token, listo; sin token, el paso del token. @spec REQ-132
    #[test]
    fn la_sonda_del_editor_completa_el_estado() {
        let dir = tempfile::tempdir().unwrap();
        let root = engine_with_plugins(dir.path());
        let offline = status(dir.path(), &project(&PLUGINS), Some(&engine(&root, 9)));
        let unmounted: KimodoProbe = serde_json::from_value(serde_json::json!({ "mounted": { "Kimodo": false, "AnimGenOffline": false }, "token_present": true })).unwrap();
        assert_eq!(with_probe(&offline, &unmounted).state, KimodoState::RestartNeeded);
        // Respuesta grabada en `PruebaUnreal59` el 2026-11-29 (P-38), con el token pegado en Editor Preferences.
        let live: KimodoProbe = serde_json::from_value(serde_json::json!({ "mounted": { "AnimGenOffline": true, "Kimodo": true }, "token_present": true, "token_sources": ["settings", "cache"], "engine_version": "5.9.0-60738873+++UE5+Release-5.9" })).unwrap();
        let ready = with_probe(&offline, &live);
        assert_eq!((ready.state, ready.mounted), (KimodoState::Ready, Some(true)));
        let no_token = KimodoProbe { token_present: false, ..live };
        assert_eq!(with_probe(&offline, &no_token).state, KimodoState::NoToken);
    }
}
