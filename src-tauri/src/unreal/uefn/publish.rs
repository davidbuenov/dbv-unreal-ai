// =============================================================================
// DBV Unreal AI — Revisión de publicación de una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-152
//
// Revisa lo que la app puede comprobar antes de publicar (§3.30), con las herramientas de UEFN 44 vistas en vivo
// (S193, `tests/fixtures/unreal-mcp/uefn-44.00/`). Solo lee: nunca lanza cálculos ni cambia nada.
//   · Cada comprobación acaba en Correcto, Aviso, Bloquea o Sin comprobar. Lo que no se pudo comprobar nunca sale
//     como correcto, y los límites se leen de UEFN, nunca del código (Epic los cambia).
//   · Con una ventana modal abierta, UEFN rechaza todas las llamadas: la revisión entera se para y lo dice (R-74).
//   · El tamaño del proyecto puede tardar minutos: la revisión solo lee el último guardado (`SIZE_FILE`); se pide
//     aparte con `fetch_size`, en su propia conexión, para no bloquear al agente (S195).
//   · La frase final nunca dice «lista para publicar»: lo deciden el Publishing Report y la moderación de Epic.

use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use serde::Serialize;
use serde_json::{json, Value};

use crate::unreal::mcp_client::{McpSession, DEFAULT_TIMEOUT};

pub const CHECK: &str = "uefn_publish_check";
pub(super) const MEMORY: &str = "ValkyrieFortniteToolset.MemoryCalculationToolset";
const SIZE: &str = "ValkyrieEditor.ValkyrieProjectSize";
const ASSETS: &str = "EditorToolset.AssetToolset";
const REVISION: &str = "ValkyrieEditor.ValkyrieRevisionControl";
/// Último tamaño del proyecto pedido desde la app (lo escribe S195), relativo a la carpeta del proyecto.
pub const SIZE_FILE: &str = "dbv-unreal-ai/publish/tamano.json";
/// Cuántos assets se validan como mucho en una revisión: los de una isla normal caben de sobra (81 en la prueba).
const MAX_ASSETS: u64 = 5000;
const MIB: f64 = 1024.0 * 1024.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Ok,
    Warning,
    Blocks,
    Unchecked,
}

/// Una comprobación: `reason` y `fix` en inglés para la IA; `data` lleva los valores para la vista. @spec REQ-152
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Check {
    pub id: &'static str,
    pub status: Status,
    pub reason: String,
    pub fix: String,
    pub data: Value,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    pub checks: Vec<Check>,
    /// UEFN tenía una ventana abierta y no contestó: no se ha comprobado nada.
    pub dialog_open: bool,
    pub summary: String,
}

/// Por qué falló una llamada a UEFN.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// Una ventana modal bloquea el editor. *Texto no verificado en vivo (S193): se reconoce por «modal».*
    DialogOpen,
    /// Esta versión de UEFN no tiene ese toolset («Toolset '…' not found», visto en la 44.00).
    MissingToolset,
    Other(String),
}

/// El error de una llamada en una frase para la persona y la IA. @spec REQ-152
pub fn failure_message(text: &str) -> String {
    let message = match classify(text) {
        Failure::DialogOpen => "A window is open in UEFN: close it and try again.".to_string(),
        Failure::MissingToolset => "This UEFN version does not have that tool.".to_string(),
        Failure::Other(other) => other,
    };
    message
}

/// Clasifica el texto de error de una llamada. @spec REQ-152
pub fn classify(text: &str) -> Failure {
    let lower = text.to_ascii_lowercase();
    let failure = if lower.contains("modal") {
        Failure::DialogOpen
    } else if lower.starts_with("toolset '") && lower.contains("not found") {
        Failure::MissingToolset
    } else {
        Failure::Other(text.chars().take(300).collect())
    };
    failure
}

fn check(id: &'static str, status: Status, reason: impl Into<String>, fix: impl Into<String>, data: Value) -> Check {
    Check { id, status, reason: reason.into(), fix: fix.into(), data }
}

/// Lo que se dice cuando una llamada falló sin una ventana abierta.
fn unchecked(id: &'static str, what: &str, failure: &Failure) -> Check {
    let reason = match failure {
        Failure::MissingToolset => format!("this UEFN version has no {what} tool"),
        Failure::Other(text) => format!("UEFN did not answer the {what} check: {text}"),
        Failure::DialogOpen => "a window is open in UEFN".to_string(),
    };
    check(id, Status::Unchecked, reason, "Check it in UEFN (Tools > Publishing Report) after uploading a private version.", json!({}))
}

fn mib(bytes: f64) -> String {
    format!("{:.1} MiB", bytes / MIB)
}

/// Segundos Unix de una fecha ISO 8601 en UTC (`2026-12-16T21:24:16.319Z`), como las da UEFN.
pub fn iso_seconds(text: &str) -> Option<i64> {
    let (date, time) = text.trim().trim_end_matches('Z').split_once('T')?;
    let mut d = date.splitn(3, '-').map(|p| p.parse::<i64>().ok());
    let (year, month, day) = (d.next()??, d.next()??, d.next()??);
    let mut t = time.split(':');
    let hours = t.next()?.parse::<i64>().ok()?;
    let minutes = t.next()?.parse::<i64>().ok()?;
    let seconds = t.next()?.split('.').next()?.parse::<i64>().ok()?;
    // Días desde 1970-01-01 (algoritmo de Howard Hinnant, calendario gregoriano proléptico).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + hours * 3600 + minutes * 60 + seconds)
}

// ─── Interpretar respuestas (puras, probadas con lo grabado en vivo) ─────────────────────────────────────────────

/// Compila y API experimentales a partir de `BuildAll` (REQ-127, aviso 2304). @spec REQ-152
pub fn verse_checks(build: &Result<super::verse::VerseBuild, String>) -> (Check, Check) {
    let session = "a play-test session is running, so Verse was not compiled";
    let stop = "Stop the session (uefn_session_stop) and check again.";
    let result = match build {
        Ok(b) if b.session_running => (check("verse", Status::Unchecked, session, stop, json!({})), check("experimental", Status::Unchecked, session, stop, json!({}))),
        Ok(b) => {
            let errors: Vec<String> = b.errors.iter().take(5).map(|e| format!("{}:{} {}", e.relative, e.line, e.message)).collect();
            let compile = if b.ok {
                check("verse", Status::Ok, "Verse compiles", "", json!({ "warnings": b.warnings.len() }))
            } else {
                check("verse", Status::Blocks, format!("Verse does not compile ({} errors): {}", b.errors.len(), errors.join(" | ")), "Fix the errors (verse_build shows them all) and check again.", json!({ "errors": b.errors.len() }))
            };
            let experimental = if b.experimental {
                check("experimental", Status::Blocks, "the Verse code uses @experimental APIs (warning 2304): Epic does not publish islands that use them", "Replace the experimental API with a released one.", json!({}))
            } else {
                check("experimental", Status::Ok, "no @experimental Verse APIs (other experimental features are only checked by the Publishing Report)", "", json!({}))
            };
            (compile, experimental)
        }
        Err(text) => {
            let failure = Failure::Other(text.chars().take(300).collect());
            (unchecked("verse", "Verse build", &failure), unchecked("experimental", "Verse build", &failure))
        }
    };
    result
}

/// Memoria: el último cálculo de `ListResults` frente a su límite. `last_change`: segundos Unix del último cambio
/// guardado en `Content/`; un cálculo anterior se marca como antiguo. @spec REQ-152
pub fn memory_check(results: &Value, last_change: Option<i64>) -> Check {
    let how = "In UEFN, run the memory calculation (it runs when you upload a private version), then check again.";
    let newest = results.as_array().and_then(|list| list.first());
    let Some(newest) = newest else {
        return check("memory", Status::Unchecked, "no memory calculation in this UEFN session (UEFN forgets them when it closes)", how, json!({}));
    };
    let number = |k: &str| newest.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let (peak, limit) = (number("peakBytes"), number("thresholdBytes"));
    let date = newest.get("resultTime").and_then(Value::as_str).unwrap_or("");
    let calculated = iso_seconds(date);
    let data = json!({ "peakBytes": peak, "limitBytes": limit, "resultTime": date });
    let values = format!("{} of {} at the worst point (calculated {date})", mib(peak), mib(limit));
    let unloaded = "UEFN does not count data layers that start unloaded, so staying under the limit is not a guarantee.";
    let result = if newest.get("bIsRecalculating").and_then(Value::as_bool) == Some(true) {
        check("memory", Status::Unchecked, "UEFN is recalculating the memory", "Wait for it to finish and check again.", data)
    } else if limit <= 0.0 {
        check("memory", Status::Unchecked, "UEFN gave no memory limit", how, data)
    } else if newest.get("bWithinBudget").and_then(Value::as_bool) != Some(true) || peak > limit {
        check("memory", Status::Blocks, format!("memory over the limit: {values}"), "Ask for the memory report (worst points and what fills them) and reduce it.", data)
    } else if matches!((calculated, last_change), (Some(at), Some(changed)) if changed > at) {
        check("memory", Status::Warning, format!("{values}, but the calculation is older than your last saved change"), how, data)
    } else {
        check("memory", Status::Ok, format!("{values}. {unloaded}"), "", data)
    };
    result
}

/// Descarga y subida: el último tamaño pedido (`FetchProjectSizeStats`) frente a `FetchProjectLimits`. Desde UEFN 44.10
/// trae `sizeSource`: con `Staged` solo da lo que mandaría la próxima subida, sin descarga (REQ-160). @spec REQ-152, REQ-160
pub fn size_check(limits: &Value, stats: Option<&Value>) -> Check {
    let how = "Ask for the project size in the publishing view (it can take minutes), then check again.";
    let Some(stats) = stats else {
        return check("size", Status::Unchecked, "the project size has not been calculated from the app yet", how, json!({}));
    };
    if stats.get("bIsValid").and_then(Value::as_bool) != Some(true) {
        return check("size", Status::Unchecked, "the project has never been uploaded, so UEFN has no size for it", "Upload a private version first (Project > Upload Private Version).", json!({}));
    }
    let modules = stats.get("moduleSizes").and_then(Value::as_array).cloned().unwrap_or_default();
    let sum = |k: &str| modules.iter().filter_map(|m| m.get(k).and_then(Value::as_f64)).sum::<f64>();
    let (download, upload) = (sum("downloadSizeBytes"), sum("uploadSizeBytes"));
    let limit = |k: &str| limits.get(k).and_then(Value::as_f64).unwrap_or(0.0);
    let (max_download, max_upload) = (limit("publishingDownloadSize"), limit("projectUploadSize"));
    let uploaded = stats.get("lastUploaded").and_then(Value::as_str).unwrap_or("");
    let source = stats.get("sizeSource").and_then(Value::as_str).unwrap_or("Uploaded");
    let staged = source == "Staged";
    let data = json!({ "downloadBytes": download, "uploadBytes": upload, "downloadLimit": max_download, "uploadLimit": max_upload, "lastUploaded": uploaded, "source": source });
    let values = if staged {
        format!("staged upload {} of {} (what the next upload would send; UEFN gives no download size for staged data)", mib(upload), mib(max_upload))
    } else {
        format!("download {} of {}, upload {} of {} (last upload {uploaded})", mib(download), mib(max_download), mib(upload), mib(max_upload))
    };
    let fix = "Remove or reduce the largest assets (the Project Size tab in UEFN lists them). To see what the next upload would send, set the source of the Project Size tab to Staged after launching a session (UEFN 44.10).";
    let result = if max_download <= 0.0 || max_upload <= 0.0 {
        check("size", Status::Unchecked, "UEFN gave no size limits", how, data)
    } else if (!staged && download > max_download) || upload > max_upload {
        check("size", Status::Blocks, format!("over the size limit: {values}"), fix, data)
    } else {
        check("size", Status::Ok, values, "", data)
    };
    result
}

/// Número de ficheros y el mayor de `Content/` frente a los límites. @spec REQ-152
pub fn files_check(limits: &Value, count: u64, largest: Option<(String, u64)>) -> Check {
    let max_count = limits.get("fileCount").and_then(Value::as_u64).unwrap_or(0);
    let max_kb = limits.get("individualFileSizeKb").and_then(Value::as_u64).unwrap_or(0);
    let (name, bytes) = largest.unwrap_or_default();
    let data = json!({ "count": count, "countLimit": max_count, "largest": name, "largestBytes": bytes, "fileLimitKb": max_kb });
    let result = if max_count == 0 || max_kb == 0 {
        check("files", Status::Unchecked, "UEFN gave no file limits", "", data)
    } else if count > max_count || bytes / 1024 > max_kb {
        check("files", Status::Blocks, format!("{count} files (limit {max_count}); largest {name} ({})", mib(bytes as f64)), "Remove files from Content/ or split the largest one.", data)
    } else {
        check("files", Status::Ok, format!("{count} files of {max_count}; largest {name} ({})", mib(bytes as f64)), "", data)
    };
    result
}

/// Assets validados (`ValidateAssets`): errores bloquean, avisos se enseñan con su ruta. @spec REQ-152
pub fn assets_check(value: &Value) -> Check {
    let list = |k: &str| value.get(k).and_then(Value::as_array).cloned().unwrap_or_default();
    let (errors, warnings) = (list("errors"), list("warnings"));
    let line = |v: &Value| format!("{}: {}", v.get("assetPath").and_then(Value::as_str).unwrap_or("?"), v.get("message").and_then(Value::as_str).unwrap_or("").lines().next().unwrap_or("").chars().take(160).collect::<String>());
    let checked = value.get("numChecked").and_then(Value::as_u64).unwrap_or(0);
    let data = json!({ "checked": checked, "errors": errors.len(), "warnings": warnings.len() });
    let shown = |items: &[Value]| items.iter().take(5).map(line).collect::<Vec<_>>().join(" | ");
    let result = if !value.is_object() {
        check("assets", Status::Unchecked, "UEFN answered ValidateAssets in an unknown format", "", json!({}))
    } else if !errors.is_empty() {
        check("assets", Status::Blocks, format!("{} asset errors: {}", errors.len(), shown(&errors)), "Open each asset in UEFN and fix it, then check again.", data)
    } else if !warnings.is_empty() {
        check("assets", Status::Warning, format!("{checked} assets checked, {} warnings: {}", warnings.len(), shown(&warnings)), "Open the asset in UEFN and look at the warning; resave it once fixed.", data)
    } else {
        check("assets", Status::Ok, format!("{checked} assets checked, no errors or warnings"), "", data)
    };
    result
}

/// Una textura de la isla, de `GetAssetTags` (S193).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Texture {
    pub name: String,
    pub width: u64,
    pub height: u64,
    /// `PowerOfTwoMode`: `None`, `StretchToPowerOfTwo`, `PadToPowerOfTwo`…
    pub power_mode: String,
    /// Fichero de origen (`AssetImportData`), si se sabe.
    pub source: String,
}

/// Lee una textura de sus etiquetas del registro de assets.
pub fn texture_of(path: &str, tags: &Value) -> Option<Texture> {
    let (width, height) = tags.get("Dimensions").and_then(Value::as_str)?.split_once('x').and_then(|(w, h)| Some((w.trim().parse().ok()?, h.trim().parse().ok()?)))?;
    let source = tags.get("AssetImportData").and_then(Value::as_str).and_then(|t| serde_json::from_str::<Value>(t).ok()).and_then(|v| v.pointer("/0/RelativeFilename").and_then(Value::as_str).map(str::to_string)).unwrap_or_default();
    let name = path.rsplit('/').next().unwrap_or(path).split('.').next().unwrap_or(path).to_string();
    Some(Texture { name, width, height, power_mode: tags.get("PowerOfTwoMode").and_then(Value::as_str).unwrap_or("None").to_string(), source })
}

/// Texturas sin potencia de 2 y sin modo de ajuste: sin mipmaps ni *streaming*, ocupan más y UEFN pide arreglarlas
/// (pedido por el usuario el 2026-12-17: las imágenes generadas salen a 1376×768). @spec REQ-152
pub fn textures_check(textures: &[Texture]) -> Check {
    let pot = |n: u64| n > 0 && n.is_power_of_two();
    let odd: Vec<&Texture> = textures.iter().filter(|t| !(pot(t.width) && pot(t.height))).collect();
    let unfixed: Vec<&&Texture> = odd.iter().filter(|t| t.power_mode.eq_ignore_ascii_case("none") || t.power_mode.is_empty()).collect();
    let listed: Vec<String> = unfixed.iter().take(10).map(|t| format!("{} ({}x{}{})", t.name, t.width, t.height, if t.source.replace('\\', "/").contains("dbv-unreal-ai/publish/") { ", imported from the island page images" } else { "" })).collect();
    let data = json!({ "textures": textures.len(), "notPowerOfTwo": odd.len(), "unfixed": unfixed.iter().map(|t| &t.name).collect::<Vec<_>>() });
    let result = if unfixed.is_empty() {
        check("textures", Status::Ok, format!("{} textures; {} are not a power of two but have a Power Of Two Mode set", textures.len(), odd.len()), "", data)
    } else {
        check("textures", Status::Warning, format!("{} textures are not a power of two and have no Power Of Two Mode, so they get no mipmaps or streaming: {}", unfixed.len(), listed.join(", ")), "In each texture set Power Of Two Mode to Stretch To Power Of Two and Mip Gen Settings to From Texture Group (or re-import it at a power-of-two size), then save it.", data)
    };
    result
}

/// Restos de pruebas: actores `zz_`, ficheros `zz_*.verse` y líneas `ZZTEST`. @spec REQ-152
pub fn leftovers_check(actors: &[String], files: &[String], lines: &[String]) -> Check {
    let data = json!({ "actors": actors, "files": files, "lines": lines.len() });
    let result = if actors.is_empty() && files.is_empty() && lines.is_empty() {
        check("leftovers", Status::Ok, "no zz_ test entities, files or ZZTEST lines", "", data)
    } else {
        let mut parts = Vec::new();
        if !actors.is_empty() {
            parts.push(format!("test entities: {}", actors.join(", ")));
        }
        if !files.is_empty() {
            parts.push(format!("test files: {}", files.join(", ")));
        }
        if !lines.is_empty() {
            parts.push(format!("ZZTEST lines: {}", lines.iter().take(5).cloned().collect::<Vec<_>>().join(", ")));
        }
        check("leftovers", Status::Warning, parts.join("; "), "Remove them before publishing, unless the user wants them.", data)
    };
    result
}

/// Control de versiones: lo que dice UEFN (`GetRevisionControlStatus`) o, sin él, Git. @spec REQ-152, REQ-147
pub fn versioning_check(live: Option<&Value>, git_changes: Option<usize>) -> Check {
    let provider = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::trim).filter(|p| !p.is_empty() && !p.eq_ignore_ascii_case("none")).map(str::to_string);
    let save = "Save a version in the Project view of DBV Unreal AI (Version control card) before publishing.";
    let result = match (live, git_changes) {
        (Some(v), _) if provider(v, "activeProvider").is_some() => {
            let name = provider(v, "activeProvider").unwrap_or_default();
            if v.get("bHasChangesToCheckIn").and_then(Value::as_bool) == Some(true) {
                check("versioning", Status::Warning, format!("{name} has changes that are not saved as a version"), save, json!({ "provider": name, "pending": true }))
            } else {
                check("versioning", Status::Ok, format!("{name}: everything is saved as a version"), "", json!({ "provider": name, "pending": false }))
            }
        }
        (_, Some(0)) => check("versioning", Status::Ok, "Git: no unsaved changes", "", json!({ "provider": "Git", "pending": false })),
        (_, Some(changes)) => check("versioning", Status::Warning, format!("Git: {changes} files not saved in a commit"), save, json!({ "provider": "Git", "pending": true })),
        _ => check("versioning", Status::Warning, "the project has no version control: if publishing goes wrong, there is no saved version to go back to", "Turn on Lore in the Project view of DBV Unreal AI.", json!({ "provider": null })),
    };
    result
}

/// Frase final: nunca «lista para publicar». @spec REQ-152
pub fn summary(checks: &[Check]) -> String {
    let count = |s: Status| checks.iter().filter(|c| c.status == s).count();
    let (blocks, warnings, unchecked) = (count(Status::Blocks), count(Status::Warning), count(Status::Unchecked));
    let head = if blocks > 0 {
        format!("{blocks} problems block publishing.")
    } else if warnings + unchecked > 0 {
        format!("Nothing blocks publishing in what the app can check, but there are {warnings} warnings and {unchecked} checks not done.")
    } else {
        "No problems in what the app can check.".to_string()
    };
    format!("{head} The Publishing Report in UEFN and Epic's review decide whether the island can be published; the app cannot see Cooked for Platforms or experimental features outside Verse.")
}

/// Texto para la IA. @spec REQ-152
pub fn render(review: &Review) -> String {
    let text = if review.dialog_open {
        "A window is open in UEFN and it rejects every call, so nothing was checked. Tell the user: close the open window in UEFN, then check again.".to_string()
    } else {
        let label = |s: Status| match s {
            Status::Ok => "OK",
            Status::Warning => "WARNING",
            Status::Blocks => "BLOCKS",
            Status::Unchecked => "NOT CHECKED",
        };
        let lines: Vec<String> = review.checks.iter().map(|c| format!("- [{}] {}: {}{}", label(c.status), c.id, c.reason, if c.fix.is_empty() { String::new() } else { format!(" → {}", c.fix) })).collect();
        format!("Publishing review (read-only):\n{}\n{}", lines.join("\n"), review.summary)
    };
    text
}

// ─── Disco ───────────────────────────────────────────────────────────────────

/// Lo que se lee de `Content/` en una pasada: ficheros, el mayor, el cambio más reciente y los restos de pruebas.
#[derive(Debug, Default)]
pub struct ContentScan {
    pub count: u64,
    pub largest: Option<(String, u64)>,
    pub last_change: Option<i64>,
    pub test_files: Vec<String>,
    pub test_lines: Vec<String>,
}

/// Recorre `Content/` del proyecto. @spec REQ-152
pub fn scan_content(project_dir: &Path) -> ContentScan {
    let content = project_dir.join("Content");
    let mut scan = ContentScan::default();
    for entry in walkdir::WalkDir::new(&content).into_iter().flatten().filter(|e| e.file_type().is_file()) {
        let path = entry.path();
        let relative = path.strip_prefix(project_dir).unwrap_or(path).to_string_lossy().replace('\\', "/");
        let meta = entry.metadata().ok();
        let bytes = meta.as_ref().map_or(0, std::fs::Metadata::len);
        let modified = meta.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64);
        scan.count += 1;
        if scan.largest.as_ref().is_none_or(|(_, b)| bytes > *b) {
            scan.largest = Some((relative.clone(), bytes));
        }
        scan.last_change = scan.last_change.max(modified);
        let name = path.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if name.ends_with(".verse") {
            if name.starts_with("zz_") {
                scan.test_files.push(relative.clone());
            }
            let text = std::fs::read_to_string(path).unwrap_or_default();
            scan.test_lines.extend(text.lines().enumerate().filter(|(_, l)| l.contains("ZZTEST")).map(|(i, _)| format!("{relative}:{}", i + 1)));
        }
    }
    scan
}

/// Último tamaño guardado por la app (`SIZE_FILE`).
fn saved_size(project_dir: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(project_dir.join(SIZE_FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

// ─── Editor ──────────────────────────────────────────────────────────────────

/// Una llamada que se para si hay una ventana abierta.
pub(super) fn call(session: &McpSession, toolset: &str, tool: &str, args: Value, timeout: Duration) -> Result<Value, Failure> {
    let answer = match session.call_toolset_tool(toolset, tool, args, timeout) {
        Err(error) => Err(classify(&error.to_string())),
        Ok(r) if r.is_error => Err(classify(&r.text)),
        Ok(r) => Ok(r.value.unwrap_or(Value::Null)),
    };
    answer
}

/// Para la revisión con una ventana abierta; cualquier otro fallo se queda en la comprobación.
fn stop_on_dialog<T>(result: Result<T, Failure>) -> Result<Result<T, Failure>, ()> {
    match result {
        Err(Failure::DialogOpen) => Err(()),
        other => Ok(other),
    }
}

fn dialog_review() -> Review {
    Review { checks: Vec::new(), dialog_open: true, summary: "Close the open window in UEFN, then check again.".to_string() }
}

/// Assets de la isla y su validación: `ValidateAssets` no acepta carpetas (S193), así que se listan antes.
fn validate(session: &McpSession, module: &str) -> Result<Value, Failure> {
    let found = call(session, ASSETS, "FindAssets", json!({ "filter": { "folderPath": format!("/{module}"), "bRecursive": true, "maxResults": MAX_ASSETS } }), DEFAULT_TIMEOUT)?;
    let paths = found.as_array().cloned().unwrap_or_default();
    let value = if paths.is_empty() { Ok(json!({ "numChecked": 0, "errors": [], "warnings": [] })) } else { call(session, ASSETS, "ValidateAssets", json!({ "assetPaths": paths }), Duration::from_secs(300)) };
    value
}

/// Texturas de la isla con sus medidas: `FindAssets` por tipo y `GetAssetTags` de cada una.
fn textures(session: &McpSession, module: &str) -> Result<Vec<Texture>, Failure> {
    let found = call(session, ASSETS, "FindAssets", json!({ "filter": { "folderPath": format!("/{module}"), "bRecursive": true, "assetType": { "refPath": "/Script/Engine.Texture2D" }, "maxResults": MAX_ASSETS } }), DEFAULT_TIMEOUT)?;
    let mut list = Vec::new();
    for path in found.as_array().cloned().unwrap_or_default().iter().filter_map(Value::as_str) {
        let tags = call(session, ASSETS, "GetAssetTags", json!({ "assetPath": path }), DEFAULT_TIMEOUT)?;
        list.extend(texture_of(path, &tags));
    }
    Ok(list)
}

/// Revisa el proyecto UEFN `project` (`.uefnproject`) en el editor de `url`. Solo lee. @spec REQ-152
pub fn review(url: &str, project: &Path, git: Option<&Path>) -> Result<Review, String> {
    let dir: PathBuf = project.parent().map(Path::to_path_buf).unwrap_or_default();
    let module = super::discovery::read_uefnproject(project).map(|p| super::verse::module_of(&p)).unwrap_or_default();
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let Ok(limits) = stop_on_dialog(call(&session, SIZE, "FetchProjectLimits", json!({}), DEFAULT_TIMEOUT)) else { return Ok(dialog_review()) };
    let Ok(memory) = stop_on_dialog(call(&session, MEMORY, "ListResults", json!({ "maxResults": 2 }), DEFAULT_TIMEOUT)) else { return Ok(dialog_review()) };
    let Ok(assets) = stop_on_dialog(validate(&session, &module)) else { return Ok(dialog_review()) };
    let Ok(textures) = stop_on_dialog(textures(&session, &module)) else { return Ok(dialog_review()) };
    let Ok(live) = stop_on_dialog(call(&session, REVISION, "GetRevisionControlStatus", json!({}), DEFAULT_TIMEOUT)) else { return Ok(dialog_review()) };
    let build = super::verse::build_all(url, &module);
    if build.as_ref().err().is_some_and(|text| classify(text) == Failure::DialogOpen) {
        return Ok(dialog_review());
    }
    let scan = scan_content(&dir);
    let actors = super::session::test_actors(&session);
    let git_changes = if live.as_ref().ok().is_some_and(|v| v.get("activeProvider").and_then(Value::as_str).is_some_and(|p| !p.eq_ignore_ascii_case("none") && !p.is_empty())) {
        None
    } else {
        crate::unreal::versioning::git_state(git, &dir).map(|g| g.changes.len())
    };
    let (compile, experimental) = verse_checks(&build);
    let limits_or = |id: &'static str, what: &str, f: &dyn Fn(&Value) -> Check| limits.as_ref().map(f).unwrap_or_else(|failure| unchecked(id, what, failure));
    let checks = vec![
        compile,
        experimental,
        memory.as_ref().map(|v| memory_check(v, scan.last_change)).unwrap_or_else(|f| unchecked("memory", "memory calculation", f)),
        limits_or("size", "project limits", &|l| size_check(l, saved_size(&dir).as_ref())),
        limits_or("files", "project limits", &|l| files_check(l, scan.count, scan.largest.clone())),
        assets.as_ref().map(assets_check).unwrap_or_else(|f| unchecked("assets", "asset validation", f)),
        textures.as_ref().map(|t| textures_check(t)).unwrap_or_else(|f| unchecked("textures", "texture", f)),
        leftovers_check(&actors, &scan.test_files, &scan.test_lines),
        versioning_check(live.as_ref().ok(), git_changes),
    ];
    let summary = summary(&checks);
    Ok(Review { checks, dialog_open: false, summary })
}

/// Lo que tarda como mucho el tamaño del proyecto: UEFN puede tener que cocinar módulos (minutos).
const SIZE_TIMEOUT: Duration = Duration::from_secs(1200);

/// Guarda el tamaño en `SIZE_FILE`, con la fecha en que se pidió. @spec REQ-152
pub fn save_size(project_dir: &Path, stats: &Value, now: u64) -> Result<(), String> {
    let file = project_dir.join(SIZE_FILE);
    let mut stored = stats.clone();
    if let Some(map) = stored.as_object_mut() {
        map.insert("dbvFetchedAt".to_string(), json!(now));
    }
    let text = serde_json::to_string_pretty(&stored).map_err(|e| e.to_string())?;
    file.parent().map(std::fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
    crate::paths::replace_file(&file.with_extension("json.tmp"), &file, text.as_bytes()).map_err(|e| e.to_string())
}

/// Pide a UEFN el tamaño del proyecto, en una conexión propia, lo guarda y devuelve la comprobación. Puede tardar
/// minutos (`bRefresh` recalcula). Si la persona deja de esperar, la llamada sigue y el valor se guarda igual al
/// acabar: la vista lo dice («UEFN puede seguir calculando»). @spec REQ-152
pub fn fetch_size(url: &str, project: &Path, refresh: bool) -> Result<Check, String> {
    let dir = project.parent().map(Path::to_path_buf).unwrap_or_default();
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let limits = call(&session, SIZE, "FetchProjectLimits", json!({}), DEFAULT_TIMEOUT);
    let stats = call(&session, SIZE, "FetchProjectSizeStats", json!({ "bRefresh": refresh }), SIZE_TIMEOUT);
    let result = match (limits, stats) {
        (Err(Failure::DialogOpen), _) | (_, Err(Failure::DialogOpen)) => Err("A window is open in UEFN: close it and try again.".to_string()),
        (Ok(limits), Ok(stats)) => {
            let now = std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            save_size(&dir, &stats, now).map(|()| size_check(&limits, Some(&stats)))
        }
        (Err(failure), _) | (_, Err(failure)) => Ok(unchecked("size", "project size", &failure)),
    };
    result
}

/// Definición de la herramienta, la misma para la conversación y el `--mcp`. @spec REQ-152
pub fn tool_specs() -> Vec<Value> {
    vec![json!({
        "name": CHECK,
        "description": "Read-only publishing review of the open UEFN island: Verse compiles, no @experimental APIs, memory against its limit, download/upload size, file limits, asset validation, textures that are not a power of two, zz_ test leftovers and unsaved versions. Each check is OK, WARNING, BLOCKS or NOT CHECKED. Call it before giving any opinion on whether the island is ready. Never tell the user the island is ready to publish or will pass Epic's review: the Publishing Report and Epic decide.",
        "inputSchema": { "type": "object", "properties": {}, "required": [] },
        "annotations": { "readOnlyHint": true }
    })].into_iter().chain(super::measure::tool_specs()).chain(super::profiler::tool_specs()).chain(super::publish_images::tool_specs()).collect()
}

/// Si `name` es una herramienta de publicación (revisión o medidas). @spec REQ-152, REQ-153
pub fn is_tool(name: &str) -> bool {
    use super::profiler::{PROFILE, PROFILE_START, PROFILE_STOP};
    use super::publish_images::{CAPTURE, FIT, IMAGES};
    [CHECK, super::measure::MEMORY_REPORT, PROFILE, PROFILE_START, PROFILE_STOP, IMAGES, FIT, CAPTURE].contains(&name)
}

/// Ejecuta la herramienta para la IA. @spec REQ-152, REQ-153, REQ-157
pub fn run(name: &str, args: &Value, url: &str, project: Option<&Path>, git: Option<&Path>) -> Result<String, String> {
    let project = project.ok_or_else(|| "no UEFN project is open in DBV Unreal AI".to_string())?;
    let result = match name {
        CHECK => review(url, project, git).map(|r| render(&r)),
        super::measure::MEMORY_REPORT => super::measure::memory_report(url).map(|r| super::measure::render(r.as_ref())),
        images if super::publish_images::tool_specs().iter().any(|s| s["name"] == images) => super::publish_images::run(images, args, url, project.parent().unwrap_or(Path::new("."))),
        // Las del profiler; `profiler::run` rechaza cualquier otro nombre.
        other => super::profiler::run(other, url, project.parent().unwrap_or(Path::new("."))),
    };
    result
}

#[cfg(test)]
mod tests {
    /// La eval de publicación (`scripts/eval/publish-eval.mjs`) usa estas definiciones desde un fixture: si cambian,
    /// hay que regenerarlo (`UPDATE_FIXTURES=1 cargo test publish::`). @spec REQ-156
    #[test]
    fn las_definiciones_coinciden_con_el_fixture_de_la_eval() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/publish/tool_specs.json");
        let current = serde_json::to_string_pretty(&tool_specs()).unwrap() + "\n";
        if std::env::var("UPDATE_FIXTURES").is_ok() {
            std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
            std::fs::write(path, &current).unwrap();
        }
        let saved = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
        assert_eq!(saved, current, "regenera tests/fixtures/publish/tool_specs.json con UPDATE_FIXTURES=1");
    }

    use super::super::fake_mcp::{recorded_from, serve, text_result, tool_name};
    use super::super::verse::{VerseBuild, VerseDiagnostic};
    use super::*;

    fn returned(file: &str) -> Value {
        let result = recorded_from("uefn-44.00", file);
        result.get("structuredContent").and_then(|s| s.get("returnValue")).cloned().unwrap_or(Value::Null)
    }

    fn build(ok: bool, experimental: bool, session: bool) -> Result<VerseBuild, String> {
        let error = VerseDiagnostic { severity: "Error".into(), code: 3506, message: "unknown identifier".into(), verse_path: "/m/a.verse".into(), relative: "Content/a.verse".into(), line: 4, column: 1 };
        Ok(VerseBuild { ok, session_running: session, errors: if ok { vec![] } else { vec![error] }, warnings: vec![], experimental })
    }

    #[test]
    fn fecha_iso_de_uefn_a_segundos() {
        assert_eq!(iso_seconds("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(iso_seconds("2026-12-16T21:24:16.319Z"), Some(1_797_456_256));
        assert_eq!(iso_seconds("ayer"), None);
    }

    #[test]
    fn clasifica_ventana_abierta_toolset_ausente_y_lo_demas() {
        let missing = recorded_from("uefn-44.00", "call_tool.NoToolset.Foo.missing.response.json");
        assert_eq!(classify(missing["content"][0]["text"].as_str().unwrap()), Failure::MissingToolset);
        assert_eq!(classify("Cannot run: a modal dialog is open"), Failure::DialogOpen);
        assert!(matches!(classify("Asset or folder does not exist: /x"), Failure::Other(_)));
    }

    #[test]
    fn verse_compila_no_compila_experimental_y_con_sesion() {
        let (c, e) = verse_checks(&build(true, false, false));
        assert_eq!((c.status, e.status), (Status::Ok, Status::Ok));
        let (c, _) = verse_checks(&build(false, false, false));
        assert_eq!(c.status, Status::Blocks);
        assert!(c.reason.contains("Content/a.verse:4"), "{}", c.reason);
        let (_, e) = verse_checks(&build(true, true, false));
        assert_eq!(e.status, Status::Blocks);
        let (c, e) = verse_checks(&build(false, false, true));
        assert_eq!((c.status, e.status), (Status::Unchecked, Status::Unchecked));
        let (c, _) = verse_checks(&Err("timeout".into()));
        assert_eq!(c.status, Status::Unchecked);
    }

    #[test]
    fn memoria_correcta_superada_antigua_y_sin_calculo() {
        let results = returned("call_tool.MemoryCalculationToolset.ListResults.ok.response.json");
        let calculated = iso_seconds("2026-12-16T21:24:16.319Z").unwrap();
        let ok = memory_check(&results, Some(calculated - 60));
        assert_eq!(ok.status, Status::Ok);
        assert!(ok.reason.contains("82.0 MiB of 300.0 MiB") && ok.reason.contains("data layers"), "{}", ok.reason);
        assert_eq!(memory_check(&results, Some(calculated + 60)).status, Status::Warning);
        let mut over = results.clone();
        over[0]["bWithinBudget"] = json!(false);
        over[0]["peakBytes"] = json!(400.0 * MIB);
        assert_eq!(memory_check(&over, None).status, Status::Blocks);
        assert_eq!(memory_check(&json!([]), None).status, Status::Unchecked);
        assert_eq!(memory_check(&Value::Null, None).status, Status::Unchecked);
    }

    #[test]
    fn tamano_dentro_nunca_subido_y_sin_pedir() {
        let limits = returned("call_tool.ValkyrieProjectSize.FetchProjectLimits.ok.response.json");
        let stats = returned("call_tool.ValkyrieProjectSize.FetchProjectSizeStats.cached.response.json");
        let ok = size_check(&limits, Some(&stats));
        assert_eq!(ok.status, Status::Ok, "{}", ok.reason);
        assert!(ok.reason.contains("download 9.9 MiB of 400.0 MiB"), "{}", ok.reason);
        let never = size_check(&limits, Some(&json!({ "bIsValid": false })));
        assert_eq!(never.status, Status::Unchecked);
        assert!(never.reason.contains("never been uploaded"));
        assert_eq!(size_check(&limits, None).status, Status::Unchecked);
        let mut big = stats.clone();
        big["moduleSizes"][0]["downloadSizeBytes"] = json!(500.0 * MIB);
        let blocked = size_check(&limits, Some(&big));
        assert_eq!(blocked.status, Status::Blocks);
        assert!(blocked.fix.contains("Staged"), "{}", blocked.fix);
    }

    /// UEFN 44.10: con la fuente `Staged` solo hay subida (lo que mandaría la próxima). @spec REQ-160
    #[test]
    fn tamano_staged_solo_cuenta_la_subida() {
        let limits = returned("call_tool.ValkyrieProjectSize.FetchProjectLimits.ok.response.json");
        let mut staged = returned("call_tool.ValkyrieProjectSize.FetchProjectSizeStats.cached.response.json");
        staged["sizeSource"] = json!("Staged");
        staged["moduleSizes"][0]["downloadSizeBytes"] = json!(500.0 * MIB);
        let ok = size_check(&limits, Some(&staged));
        assert_eq!(ok.status, Status::Ok, "{}", ok.reason);
        assert!(ok.reason.starts_with("staged upload") && !ok.reason.contains("download 500"), "{}", ok.reason);
        assert_eq!(ok.data["source"], "Staged");
        staged["moduleSizes"][0]["uploadSizeBytes"] = json!(5000.0 * MIB);
        assert_eq!(size_check(&limits, Some(&staged)).status, Status::Blocks);
        // Sin el campo (44.00), es lo subido.
        let old = returned("call_tool.ValkyrieProjectSize.FetchProjectSizeStats.cached.response.json");
        assert_eq!(size_check(&limits, Some(&old)).data["source"], "Uploaded");
    }

    #[test]
    fn ficheros_dentro_y_fuera_del_limite() {
        let limits = returned("call_tool.ValkyrieProjectSize.FetchProjectLimits.ok.response.json");
        assert_eq!(files_check(&limits, 120, Some(("Content/a.uasset".into(), 1024))).status, Status::Ok);
        assert_eq!(files_check(&limits, 30_000, None).status, Status::Blocks);
        assert_eq!(files_check(&json!({}), 1, None).status, Status::Unchecked);
    }

    #[test]
    fn assets_con_el_aviso_real_de_la_isla() {
        let warn = assets_check(&returned("call_tool.AssetToolset.ValidateAssets.project.response.json"));
        assert_eq!(warn.status, Status::Warning);
        assert!(warn.reason.contains("81 assets checked, 1 warnings") && warn.reason.contains("/TestIsland/Race.Race"), "{}", warn.reason);
        assert_eq!(assets_check(&returned("call_tool.AssetToolset.ValidateAssets.level.response.json")).status, Status::Ok);
        assert_eq!(assets_check(&json!({ "numChecked": 2, "errors": [{ "assetPath": "/m/a", "message": "broken" }], "warnings": [] })).status, Status::Blocks);
    }

    #[test]
    fn texturas_sin_potencia_de_dos_con_lo_visto_en_la_isla() {
        let logo = texture_of("/TestIsland/IslandAssets/Textures/T_IslandRidgeLogo.T_IslandRidgeLogo", &returned("call_tool.AssetToolset.GetAssetTags.logo.response.json")).unwrap();
        assert_eq!((logo.width, logo.height, logo.power_mode.as_str()), (1440, 608, "None"));
        let stretched = Texture { name: "T_Cup".into(), width: 1376, height: 768, power_mode: "StretchToPowerOfTwo".into(), source: String::new() };
        let square = Texture { name: "T_Ok".into(), width: 1024, height: 512, power_mode: "None".into(), source: String::new() };
        let warn = textures_check(&[logo, stretched.clone(), square.clone()]);
        assert_eq!(warn.status, Status::Warning);
        assert!(warn.reason.contains("T_IslandRidgeLogo (1440x608, imported from the island page images)"), "{}", warn.reason);
        assert!(!warn.reason.contains("T_Cup"));
        assert_eq!(textures_check(&[stretched, square]).status, Status::Ok);
        assert_eq!(texture_of("/m/T.T", &json!({})), None);
    }

    #[test]
    fn restos_de_pruebas_y_control_de_versiones() {
        assert_eq!(leftovers_check(&[], &[], &[]).status, Status::Ok);
        let left = leftovers_check(&["zz_cubo".into()], &["Content/zz_test.verse".into()], &["Content/a.verse:3".into()]);
        assert_eq!(left.status, Status::Warning);
        assert!(left.reason.contains("zz_cubo") && left.reason.contains("a.verse:3"));
        assert_eq!(versioning_check(Some(&json!({ "activeProvider": "Lore", "bHasChangesToCheckIn": false })), None).status, Status::Ok);
        assert_eq!(versioning_check(Some(&json!({ "activeProvider": "Lore", "bHasChangesToCheckIn": true })), None).status, Status::Warning);
        assert_eq!(versioning_check(Some(&json!({ "activeProvider": "None" })), Some(0)).status, Status::Ok);
        assert_eq!(versioning_check(None, Some(3)).status, Status::Warning);
        assert_eq!(versioning_check(None, None).status, Status::Warning);
    }

    #[test]
    fn la_frase_final_nunca_dice_lista_para_publicar() {
        let ok = vec![check("verse", Status::Ok, "", "", json!({}))];
        let text = summary(&ok);
        assert!(text.starts_with("No problems in what the app can check.") && text.contains("Publishing Report"));
        assert!(!text.to_lowercase().contains("ready to publish"));
        assert!(summary(&[check("memory", Status::Unchecked, "", "", json!({}))]).contains("1 checks not done"));
        assert!(summary(&[check("assets", Status::Blocks, "", "", json!({}))]).starts_with("1 problems block"));
    }

    #[test]
    fn contenido_cuenta_ficheros_y_encuentra_restos() {
        let dir = std::env::temp_dir().join(format!("dbv-publish-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Content/sub")).unwrap();
        std::fs::write(dir.join("Content/zz_test.verse"), "x := 1\nPrint(\"ZZTEST v1\")\n").unwrap();
        std::fs::write(dir.join("Content/sub/game.verse"), "a\nb\n").unwrap();
        std::fs::write(dir.join("Content/sub/big.uasset"), vec![0u8; 4096]).unwrap();
        let scan = scan_content(&dir);
        assert_eq!(scan.count, 3);
        assert_eq!(scan.largest, Some(("Content/sub/big.uasset".to_string(), 4096)));
        assert_eq!(scan.test_files, vec!["Content/zz_test.verse".to_string()]);
        assert_eq!(scan.test_lines, vec!["Content/zz_test.verse:2".to_string()]);
        assert!(scan.last_change.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tamano_se_pide_aparte_se_guarda_y_la_revision_lo_usa() {
        let dir = std::env::temp_dir().join(format!("dbv-publish-size-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Isla.uefnproject"), "{}").unwrap();
        let project = dir.join("Isla.uefnproject");
        let url = serve(|body| {
            let file = if tool_name(body) == "FetchProjectLimits" { "call_tool.ValkyrieProjectSize.FetchProjectLimits.ok.response.json" } else { "call_tool.ValkyrieProjectSize.FetchProjectSizeStats.cached.response.json" };
            recorded_from("uefn-44.00", file)
        });
        let size = fetch_size(&url, &project, false).unwrap();
        assert_eq!(size.status, Status::Ok, "{}", size.reason);
        let saved = saved_size(&dir).unwrap();
        assert!(saved["dbvFetchedAt"].as_u64().unwrap() > 0);
        assert_eq!(saved["bIsValid"], json!(true));
        let limits = returned("call_tool.ValkyrieProjectSize.FetchProjectLimits.ok.response.json");
        assert_eq!(size_check(&limits, saved_size(&dir).as_ref()).status, Status::Ok);

        let never = serve(|body| if tool_name(body) == "FetchProjectLimits" { recorded_from("uefn-44.00", "call_tool.ValkyrieProjectSize.FetchProjectLimits.ok.response.json") } else { text_result(r#"{"returnValue":{"bIsValid":false,"moduleSizes":[]}}"#) });
        assert_eq!(fetch_size(&never, &project, false).unwrap().status, Status::Unchecked);
        let blocked = serve(|_| json!({ "content": [{ "type": "text", "text": "a modal window is open" }], "isError": true }));
        assert!(fetch_size(&blocked, &project, false).unwrap_err().contains("window is open"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// En vivo con UEFN abierto: `DBV_UEFN_PROJECT=<.uefnproject> cargo test --lib publicar_en_vivo -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn publicar_en_vivo() {
        let project = std::env::var("DBV_UEFN_PROJECT").unwrap_or_default();
        let review = review("http://127.0.0.1:8000/mcp", Path::new(&project), crate::ai::detect::which("git").as_deref()).unwrap();
        println!("{}", render(&review));
    }

    /// Revisión completa contra un UEFN simulado con lo grabado en vivo, y la parada con una ventana abierta.
    #[test]
    fn revision_completa_y_ventana_abierta() {
        let dir = std::env::temp_dir().join(format!("dbv-publish-review-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Content")).unwrap();
        std::fs::write(dir.join("Isla.uefnproject"), r#"{"bindings":{"modules":{"TestIsland":{}}}}"#).unwrap();
        let project = dir.join("Isla.uefnproject");
        let url = serve(|body| {
            let file = match tool_name(body).as_str() {
                "FetchProjectLimits" => "call_tool.ValkyrieProjectSize.FetchProjectLimits.ok.response.json",
                "ListResults" => "call_tool.MemoryCalculationToolset.ListResults.ok.response.json",
                "FindAssets" if body.to_string().contains("Texture2D") => "call_tool.AssetToolset.FindAssets.textures.response.json",
                "FindAssets" => "call_tool.AssetToolset.FindAssets.all.response.json",
                "GetAssetTags" => "call_tool.AssetToolset.GetAssetTags.logo.response.json",
                "ValidateAssets" => "call_tool.AssetToolset.ValidateAssets.project.response.json",
                "GetSessionStatus" => "call_tool.SessionToolset.GetSessionStatus.response.json",
                "BuildAll" => "call_tool.VerseSourceEditorSubsystem.BuildAll.ok.response.json",
                "GetRevisionControlStatus" => return text_result(r#"{"returnValue":{"activeProvider":"Lore","bConnected":true,"bHasChangesToCheckIn":true}}"#),
                "FindActors" => return text_result(r#"{"returnValue":[]}"#),
                "list_toolsets" => "list_toolsets.response.json",
                _ => return json!({ "content": [{ "type": "text", "text": "no grabado" }], "isError": true }),
            };
            recorded_from("uefn-44.00", file)
        });
        let review = review(&url, &project, None).unwrap();
        let status = |id: &str| review.checks.iter().find(|c| c.id == id).map(|c| c.status);
        assert!(!review.dialog_open);
        assert_eq!(status("memory"), Some(Status::Ok), "{review:?}");
        assert_eq!(status("size"), Some(Status::Unchecked));
        assert_eq!(status("assets"), Some(Status::Warning));
        assert_eq!(status("versioning"), Some(Status::Warning));
        assert_eq!(status("leftovers"), Some(Status::Ok));
        assert_eq!(status("textures"), Some(Status::Warning));
        assert!(render(&review).contains("Publishing review (read-only)"));

        let blocked = serve(|_| json!({ "content": [{ "type": "text", "text": "Not run: a modal dialog is open in the editor" }], "isError": true }));
        let stopped = super::review(&blocked, &project, None).unwrap();
        assert!(stopped.dialog_open && stopped.checks.is_empty());
        assert!(render(&stopped).contains("close the open window in UEFN"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
