// =============================================================================
// DBV Unreal AI — Prueba de eficiencia de una isla de UEFN con el Spatial Profiler
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-153
//
// Lee lo medido por el *Spatial Profiler* de UEFN 44 (`SpatialProfilerToolset.ProfilerToolset`, visto en S193) y guía
// una prueba nueva:
//   · El verde no basta: UEFN pinta cada métrica por su mediana. El informe da también el peor valor, el porcentaje
//     de muestras fuera de presupuesto y las zonas peores (`GetMetricHotspots`).
//   · Puede haber varias fuentes (clientes de sesiones ya cerradas, la del editor): se usa la conectada con datos, si
//     no la remota más reciente con datos, y se dice cuál.
//   · Prueba guiada: `start` guarda antes en `STATE_FILE` cómo estaba todo (si se muestreaba y qué métricas tenía la
//     fuente), activa las métricas mínimas y empieza; `stop` para, lee y deja todo como estaba, también si leer falla.
//     Si la app se cierra a mitad, el fichero sigue ahí y `stop` restaura igual.
//   · Nunca se llama a `ClearSamples`: borraría lo que *Monitor Performance* y el panel hubieran medido.
//   · Activar métricas con el muestreo en marcha no está verificado: si se estaba muestreando, se para, se cambian y se
//     vuelve a empezar (y lo mismo al restaurar).

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::publish::{call, Failure};
use crate::unreal::mcp_client::{McpSession, DEFAULT_TIMEOUT};

pub const PROFILE: &str = "uefn_publish_profile";
pub const PROFILE_START: &str = "uefn_publish_profile_start";
pub const PROFILE_STOP: &str = "uefn_publish_profile_stop";
const PROFILER: &str = "SpatialProfilerToolset.ProfilerToolset";
/// Cómo estaba el profiler antes de la prueba guiada, relativo a la carpeta del proyecto.
pub const STATE_FILE: &str = "dbv-unreal-ai/publish/profiler-previo.json";
/// Las métricas mínimas de REQ-153: fotograma, juego, render, GPU, memoria, llamadas de dibujo y actores.
const REQUIRED: [&str; 7] = [
    "/Script/SpatialMetrics.SpatialMetricsFrameTime",
    "/Script/SpatialMetrics.SpatialMetricsGameUpdateTime",
    "/Script/SpatialMetrics.SpatialMetricsRenderTime",
    "/Script/SpatialMetrics.SpatialMetricsGpuTime",
    "/Script/SpatialMetrics.SpatialMetricsMemoryUsage",
    "/Script/SpatialMetrics.SpatialMetricsDrawCallCount",
    "/Script/SpatialMetrics.SpatialMetricsActorCount",
];
const HOTSPOTS: u64 = 5;
/// `StartSampling` espera hasta 30 s a que empiece (lo dice su descripción).
const START_TIMEOUT: Duration = Duration::from_secs(60);
const HOW: &str = "Start a session from UEFN (Launch Session), wait until the client is in the island, then ask to start the guided efficiency test and go through the whole island for about 2 minutes, including the busiest areas.";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hotspot {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub value: f64,
    pub exceeds: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Metric {
    pub label: String,
    pub unit: String,
    pub median: f64,
    pub worst: f64,
    pub values: u64,
    pub outside: u64,
    pub threshold: Option<f64>,
    pub higher_is_better: bool,
    pub hotspots: Vec<Hotspot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Within,
    Spikes,
    Over,
    NoBudget,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub source: String,
    pub remote: bool,
    pub alive: bool,
    pub sampling: bool,
    pub others: Vec<String>,
    pub metrics: Vec<Metric>,
}

/// Cómo estaba el profiler antes de la prueba guiada (`STATE_FILE`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Previous {
    pub source: Value,
    pub label: String,
    pub enabled: Vec<String>,
    pub was_sampling: bool,
    pub monitor_performance: bool,
}

fn number(value: &Value, key: &str) -> f64 {
    value.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn flag(value: &Value, key: &str) -> bool {
    value.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn label(value: &Value) -> String {
    value.get("label").and_then(Value::as_str).unwrap_or("").to_string()
}

/// La fuente a leer: con datos, la conectada primero, luego la remota, luego la más reciente. @spec REQ-153
pub fn pick_source(sources: &Value) -> Option<(Value, Vec<String>)> {
    let list = sources.as_array().cloned().unwrap_or_default();
    let session = |s: &Value| s["handle"]["sessionIndex"].as_i64().unwrap_or(-1);
    let rank = |s: &Value| (flag(s, "bIsAlive"), flag(s, "bIsRemote"), session(s), number(s, "numLocationSamples") as i64);
    let chosen = list.iter().filter(|s| flag(s, "bHasQuantityData")).max_by_key(|s| rank(s)).cloned();
    chosen.map(|c| {
        let others = list.iter().filter(|s| s["handle"] != c["handle"]).map(label).collect();
        (c, others)
    })
}

/// Una métrica de `GetMetricStats` con sus zonas peores. @spec REQ-153
pub fn metric_of(stats: &Value, hotspots: &Value) -> Metric {
    let numbers = stats.get("stats").cloned().unwrap_or(Value::Null);
    let higher_is_better = flag(stats, "bIsHigherBetter");
    let worst = if higher_is_better { number(&numbers, "minValue") } else { number(&numbers, "maxValue") };
    let spots = hotspots.as_array().cloned().unwrap_or_default().iter().map(|h| {
        let at = h.get("location").cloned().unwrap_or(Value::Null);
        Hotspot { x: number(&at, "x"), y: number(&at, "y"), z: number(&at, "z"), value: number(h, "value"), exceeds: flag(h, "bExceedsThreshold") }
    }).collect();
    Metric {
        label: label(stats),
        unit: stats.get("unit").and_then(Value::as_str).unwrap_or("").to_string(),
        median: number(&numbers, "medianValue"),
        worst,
        values: numbers.get("numValues").and_then(Value::as_u64).unwrap_or(0),
        outside: numbers.get("numValuesOutsideThreshold").and_then(Value::as_u64).unwrap_or(0),
        threshold: flag(stats, "bHasThreshold").then(|| number(stats, "thresholdValue")).filter(|t| *t > 0.0),
        higher_is_better,
        hotspots: spots,
    }
}

/// Mediana fuera de presupuesto, dentro con picos (más del 1 % fuera) o dentro. @spec REQ-153
pub fn verdict(metric: &Metric) -> Verdict {
    let Some(threshold) = metric.threshold else {
        return Verdict::NoBudget;
    };
    let median_out = if metric.higher_is_better { metric.median < threshold } else { metric.median > threshold };
    let share = if metric.values == 0 { 0.0 } else { metric.outside as f64 / metric.values as f64 };
    let result = if median_out {
        Verdict::Over
    } else if share > 0.01 {
        Verdict::Spikes
    } else {
        Verdict::Within
    };
    result
}

/// Un valor en su unidad: microsegundos en ms, bytes en MiB, recuentos tal cual.
fn show(value: f64, unit: &str) -> String {
    let text = match unit {
        "B" => format!("{:.0} MiB", value / (1024.0 * 1024.0)),
        u if u.ends_with('s') && u != "s" => format!("{:.1} ms", value / 1000.0),
        _ => format!("{value:.0}"),
    };
    text
}

/// El informe en texto para la IA. @spec REQ-153
pub fn render(profile: Option<&Profile>) -> String {
    let Some(p) = profile else {
        return format!("No profiler samples in this UEFN session. {HOW}");
    };
    let kind = if p.remote { "game client" } else { "editor" };
    let state = match (p.alive, p.sampling) {
        (true, true) => "connected, sampling now",
        (true, false) => "connected",
        _ => "from a session that has ended",
    };
    let others = if p.others.is_empty() { String::new() } else { format!(" Other sources not used: {}.", p.others.join(", ")) };
    let lines: Vec<String> = p.metrics.iter().map(|m| {
        let share = if m.values == 0 { 0.0 } else { 100.0 * m.outside as f64 / m.values as f64 };
        let budget = m.threshold.map(|t| format!(" (budget {})", show(t, &m.unit))).unwrap_or_default();
        let what = match verdict(m) {
            Verdict::Over => "OVER BUDGET",
            Verdict::Spikes => "median within budget, but with spikes",
            Verdict::Within => "within budget",
            Verdict::NoBudget => "no budget",
        };
        let worst_word = if m.higher_is_better { "lowest" } else { "worst" };
        let spots: Vec<String> = m.hotspots.iter().filter(|h| h.exceeds).map(|h| format!("({:.0}, {:.0}, {:.0}) {}", h.x, h.y, h.z, show(h.value, &m.unit))).collect();
        let zones = if spots.is_empty() { String::new() } else { format!("; worst zones (x, y, z in cm): {}", spots.join(", ")) };
        format!("- {}: {what}. Median {}{budget}, {worst_word} {}, {} of {} samples outside ({share:.1}%){zones}", m.label, show(m.median, &m.unit), show(m.worst, &m.unit), m.outside, m.values)
    }).collect();
    let note = "UEFN colours each metric by its median, so a green metric can still hide spikes. These values are for this computer and this run: recommend testing on a phone or a modest computer too, and never claim it runs well on a platform that was not tested. Recommend only from these data, naming the zone.";
    format!("Spatial Profiler, source «{}» ({kind}, {state}).{others}\n{}\n{note}", p.source, if lines.is_empty() { "- (no metric has data)".to_string() } else { lines.join("\n") })
}

fn failure_text(failure: Failure) -> String {
    let text = match failure {
        Failure::DialogOpen => "A window is open in UEFN: close it and ask again.".to_string(),
        Failure::MissingToolset => "This UEFN version has no Spatial Profiler tools.".to_string(),
        Failure::Other(text) => text,
    };
    text
}

fn ask(session: &McpSession, tool: &str, args: Value, timeout: Duration) -> Result<Value, String> {
    call(session, PROFILER, tool, args, timeout).map_err(failure_text)
}

/// Lee las métricas con datos de una fuente. @spec REQ-153
fn read_source(session: &McpSession, source: &Value, others: Vec<String>, sampling: bool) -> Result<Profile, String> {
    let handle = source["handle"].clone();
    let metrics = ask(session, "ListMetrics", json!({ "source": handle }), DEFAULT_TIMEOUT)?;
    let mut list = Vec::new();
    for info in metrics.as_array().cloned().unwrap_or_default().iter().filter(|m| flag(m, "bHasData")) {
        let id = info["metric"].clone();
        let mut stats = ask(session, "GetMetricStats", json!({ "source": handle, "metric": id }), DEFAULT_TIMEOUT)?;
        stats["bIsHigherBetter"] = json!(flag(info, "bIsHigherBetter"));
        let outside = stats["stats"]["numValuesOutsideThreshold"].as_u64().unwrap_or(0);
        let spots = if outside > 0 { ask(session, "GetMetricHotspots", json!({ "source": handle, "metric": id, "maxResults": HOTSPOTS }), DEFAULT_TIMEOUT)? } else { json!([]) };
        list.push(metric_of(&stats, &spots));
    }
    Ok(Profile { source: label(source), remote: flag(source, "bIsRemote"), alive: flag(source, "bIsAlive"), sampling, others, metrics: list })
}

/// Lo ya medido, sin empezar nada. `None` si ninguna fuente tiene datos. Solo lee. @spec REQ-153
pub fn profile_report(url: &str) -> Result<Option<Profile>, String> {
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let status = ask(&session, "GetSamplingStatus", json!({}), DEFAULT_TIMEOUT)?;
    let sources = ask(&session, "ListSources", json!({}), DEFAULT_TIMEOUT)?;
    let result = match pick_source(&sources) {
        None => Ok(None),
        Some((source, others)) => read_source(&session, &source, others, flag(&status, "bIsSampling")).map(Some),
    };
    result
}

// ─── Prueba guiada ───────────────────────────────────────────────────────────

fn state_path(project_dir: &Path) -> std::path::PathBuf {
    project_dir.join(STATE_FILE)
}

fn save_state(project_dir: &Path, previous: &Previous) -> Result<(), String> {
    let file = state_path(project_dir);
    let text = serde_json::to_string_pretty(previous).map_err(|e| e.to_string())?;
    file.parent().map(std::fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
    crate::paths::replace_file(&file.with_extension("json.tmp"), &file, text.as_bytes()).map_err(|e| e.to_string())
}

/// El estado guardado de una prueba sin terminar, si lo hay. @spec REQ-153
pub fn saved_state(project_dir: &Path) -> Option<Previous> {
    let text = std::fs::read_to_string(state_path(project_dir)).ok()?;
    serde_json::from_str(&text).ok()
}

fn metric_ids(paths: &[String]) -> Value {
    Value::Array(paths.iter().map(|p| json!({ "classPath": p })).collect())
}

/// Las métricas que se activan: las que ya tenía más las mínimas que la fuente ofrece. @spec REQ-153
pub fn metrics_to_enable(available: &Value) -> (Vec<String>, Vec<String>) {
    let list = available.as_array().cloned().unwrap_or_default();
    let path = |m: &Value| m["metric"]["classPath"].as_str().unwrap_or("").to_string();
    let enabled: Vec<String> = list.iter().filter(|m| flag(m, "bIsEnabled")).map(path).collect();
    let offered: Vec<String> = list.iter().map(path).collect();
    let mut wanted = enabled.clone();
    wanted.extend(REQUIRED.iter().map(|r| r.to_string()).filter(|r| offered.contains(r) && !enabled.contains(r)));
    (enabled, wanted)
}

/// Deja el profiler como estaba en `previous`. Devuelve lo que no pudo restaurar. Nunca llama a `ClearSamples`.
fn restore(session: &McpSession, previous: &Previous) -> Vec<String> {
    let mut problems = Vec::new();
    if let Err(e) = ask(session, "StopSampling", json!({}), DEFAULT_TIMEOUT) {
        problems.push(format!("could not stop sampling: {e}"));
    }
    if let Err(e) = ask(session, "SetEnabledMetrics", json!({ "source": previous.source["handle"], "metricIds": metric_ids(&previous.enabled) }), DEFAULT_TIMEOUT) {
        problems.push(format!("could not set the metrics of «{}» back (the session may have ended): {e}", previous.label));
    }
    if previous.was_sampling {
        if let Err(e) = ask(session, "StartSampling", json!({}), START_TIMEOUT) {
            problems.push(format!("could not start sampling again, so Monitor Performance warnings stay off: turn it back on in UEFN ({e})"));
        }
    }
    problems
}

/// Prepara las métricas y empieza a muestrear la fuente conectada. Guarda antes cómo estaba. Cambia el estado del
/// profiler (pide permiso). @spec REQ-153
pub fn start(url: &str, project_dir: &Path) -> Result<String, String> {
    if saved_state(project_dir).is_some() {
        return Err("A guided test is already running: stop it first (uefn_publish_profile_stop), which also restores the profiler.".to_string());
    }
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let status = ask(&session, "GetSamplingStatus", json!({}), DEFAULT_TIMEOUT)?;
    let monitor = ask(&session, "GetMonitorPerformanceEnabled", json!({}), DEFAULT_TIMEOUT)?.as_bool().unwrap_or(false);
    let sources = ask(&session, "ListSources", json!({}), DEFAULT_TIMEOUT)?;
    let live = sources.as_array().cloned().unwrap_or_default().into_iter().filter(|s| flag(s, "bIsAlive") && flag(s, "bIsRemote")).max_by_key(|s| s["handle"]["sessionIndex"].as_i64().unwrap_or(-1));
    let Some(source) = live else {
        return Err(format!("No game client is connected to the profiler. {HOW} If the client still does not appear, open the Spatial Profiler panel in UEFN (Tools) or turn on Monitor Performance, then try again."));
    };
    let available = ask(&session, "ListMetrics", json!({ "source": source["handle"] }), DEFAULT_TIMEOUT)?;
    let (enabled, wanted) = metrics_to_enable(&available);
    let previous = Previous { source: json!({ "handle": source["handle"] }), label: label(&source), enabled, was_sampling: flag(&status, "bIsSampling"), monitor_performance: monitor };
    save_state(project_dir, &previous)?;
    let begin = || -> Result<(), String> {
        if previous.was_sampling {
            ask(&session, "StopSampling", json!({}), DEFAULT_TIMEOUT)?;
        }
        ask(&session, "SetEnabledMetrics", json!({ "source": source["handle"], "metricIds": metric_ids(&wanted) }), DEFAULT_TIMEOUT)?;
        ask(&session, "StartSampling", json!({}), START_TIMEOUT).map(|_| ())
    };
    let result = match begin() {
        Ok(()) => Ok(format!("Sampling {} metrics on «{}». Ask the user to go through the whole island for about 2 minutes, including the busiest areas, and to tell you when done; then call {PROFILE_STOP}.", wanted.len(), previous.label)),
        Err(e) => {
            let problems = restore(&session, &previous);
            let _ = std::fs::remove_file(state_path(project_dir));
            Err(format!("Could not start the test: {e}. The profiler was put back as it was{}.", if problems.is_empty() { String::new() } else { format!(", except: {}", problems.join("; ")) }))
        }
    };
    result
}

/// Para la prueba guiada, lee lo medido y deja el profiler como estaba, también si leer falla. @spec REQ-153
pub fn stop(url: &str, project_dir: &Path) -> Result<String, String> {
    let Some(previous) = saved_state(project_dir) else {
        return Err(format!("No guided test was started from the app. To read what is already measured, use {PROFILE}."));
    };
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let stopped = ask(&session, "StopSampling", json!({}), DEFAULT_TIMEOUT);
    let sources = ask(&session, "ListSources", json!({}), DEFAULT_TIMEOUT);
    let read = stopped.and(sources).and_then(|sources| {
        let list = sources.as_array().cloned().unwrap_or_default();
        let source = list.iter().find(|s| s["handle"] == previous.source["handle"]).cloned();
        let others = list.iter().filter(|s| s["handle"] != previous.source["handle"]).map(label).collect();
        source.ok_or_else(|| format!("the source «{}» is gone", previous.label)).and_then(|s| read_source(&session, &s, others, false))
    });
    let problems = restore(&session, &previous);
    let monitor_now = ask(&session, "GetMonitorPerformanceEnabled", json!({}), DEFAULT_TIMEOUT).ok().and_then(|v| v.as_bool());
    let monitor = match monitor_now {
        Some(now) if now != previous.monitor_performance => format!("\nMonitor Performance was {} before the test and is {} now: tell the user to set it back in UEFN.", on_off(previous.monitor_performance), on_off(now)),
        _ => String::new(),
    };
    let _ = std::fs::remove_file(state_path(project_dir));
    let restored = if problems.is_empty() { "The profiler is back as it was before the test.".to_string() } else { format!("Not everything could be put back: {}.", problems.join("; ")) };
    let result = match read {
        Ok(profile) => Ok(format!("{}\n{restored}{monitor}", render(Some(&profile)))),
        Err(e) => Err(format!("Could not read the test: {e}. {restored}{monitor}")),
    };
    result
}

fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}

/// Definición de las herramientas del profiler. @spec REQ-153
pub fn tool_specs() -> Vec<Value> {
    let empty = json!({ "type": "object", "properties": {}, "required": [] });
    vec![
        json!({
            "name": PROFILE,
            "description": "Read-only report of what UEFN's Spatial Profiler has already measured (the connected source with data, or the latest one): for each metric, the median against its budget, the worst value, the share of samples outside the budget and the worst zones. A green median can hide spikes. If there is nothing measured, it says how to run the guided test.",
            "inputSchema": empty,
            "annotations": { "readOnlyHint": true }
        }),
        json!({
            "name": PROFILE_START,
            "description": "Starts the guided efficiency test on the connected game client: saves how the profiler was, enables the minimum metrics (frame, game, render and GPU time, memory, draw calls, actors) and starts sampling. Needs a running session. Then ask the user to go through the island for about 2 minutes and call uefn_publish_profile_stop.",
            "inputSchema": empty,
            "annotations": { "readOnlyHint": false }
        }),
        json!({
            "name": PROFILE_STOP,
            "description": "Stops the guided efficiency test, reports each metric against its budget (median, worst, share outside, worst zones) and puts the profiler back as it was, Monitor Performance included. Never discards samples.",
            "inputSchema": empty,
            "annotations": { "readOnlyHint": false }
        }),
    ]
}

/// Ejecuta una herramienta del profiler. @spec REQ-153
pub fn run(name: &str, url: &str, project_dir: &Path) -> Result<String, String> {
    let result = match name {
        PROFILE => profile_report(url).map(|p| render(p.as_ref())),
        PROFILE_START => start(url, project_dir),
        PROFILE_STOP => stop(url, project_dir),
        other => Err(format!("unknown profiler tool: {other}")),
    };
    result
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::super::fake_mcp::{recorded_from, serve, text_result, tool_name};
    use super::*;

    fn returned(file: &str) -> Value {
        let result = recorded_from("uefn-44.00", file);
        result.get("structuredContent").and_then(|s| s.get("returnValue")).cloned().unwrap_or(Value::Null)
    }

    fn answer(value: Value) -> Value {
        text_result(&json!({ "returnValue": value }).to_string())
    }

    fn arguments(body: &Value) -> Value {
        body["params"]["arguments"]["arguments"].clone()
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("dbv-profiler-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Un profiler simulado con estado: fuentes grabadas, si muestrea y qué métricas tiene cada fuente.
    struct Fake {
        calls: Mutex<Vec<String>>,
        sampling: Mutex<bool>,
        enabled: Mutex<Vec<String>>,
        sources: Value,
        fail: &'static str,
    }

    fn fake(alive: bool, sampling: bool, fail: &'static str) -> (String, Arc<Fake>) {
        let mut sources = returned("call_tool.ProfilerToolset.ListSources.ok.response.json");
        sources[1]["bIsAlive"] = json!(alive);
        let state = Arc::new(Fake { calls: Mutex::new(Vec::new()), sampling: Mutex::new(sampling), enabled: Mutex::new(vec![REQUIRED[0].to_string()]), sources, fail });
        let shared = state.clone();
        let url = serve(move |body| {
            let tool = tool_name(body);
            shared.calls.lock().unwrap().push(tool.clone());
            if tool == shared.fail {
                return json!({ "content": [{ "type": "text", "text": format!("{tool} failed") }], "isError": true });
            }
            match tool.as_str() {
                "GetSamplingStatus" => answer(json!({ "bIsSampling": *shared.sampling.lock().unwrap() })),
                "GetMonitorPerformanceEnabled" => answer(json!(true)),
                "ListSources" => answer(shared.sources.clone()),
                "ListMetrics" => {
                    let mut list = returned("call_tool.ProfilerToolset.ListMetrics.remote.response.json");
                    let enabled = shared.enabled.lock().unwrap().clone();
                    for m in list.as_array_mut().unwrap() {
                        let path = m["metric"]["classPath"].as_str().unwrap().to_string();
                        m["bIsEnabled"] = json!(enabled.contains(&path));
                        m["bHasData"] = json!(path == REQUIRED[0]);
                    }
                    answer(list)
                }
                "GetMetricStats" => recorded_from("uefn-44.00", "call_tool.ProfilerToolset.GetMetricStats.frametime.response.json"),
                "GetMetricHotspots" => recorded_from("uefn-44.00", "call_tool.ProfilerToolset.GetMetricHotspots.frametime.response.json"),
                "SetEnabledMetrics" => {
                    let ids = arguments(body)["metricIds"].as_array().cloned().unwrap_or_default();
                    *shared.enabled.lock().unwrap() = ids.iter().filter_map(|i| i["classPath"].as_str().map(String::from)).collect();
                    answer(json!([]))
                }
                "StartSampling" => {
                    *shared.sampling.lock().unwrap() = true;
                    answer(json!({}))
                }
                "StopSampling" => {
                    *shared.sampling.lock().unwrap() = false;
                    answer(json!({}))
                }
                _ => text_result("unexpected"),
            }
        });
        (url, state)
    }

    #[test]
    fn la_mediana_en_verde_esconde_los_picos() {
        let stats = returned("call_tool.ProfilerToolset.GetMetricStats.frametime.response.json");
        let metric = metric_of(&stats, &returned("call_tool.ProfilerToolset.GetMetricHotspots.frametime.response.json"));
        assert_eq!(verdict(&metric), Verdict::Spikes);
        let profile = Profile { source: "Player1".into(), remote: true, alive: false, sampling: false, others: vec!["Publish".into()], metrics: vec![metric.clone()] };
        let text = render(Some(&profile));
        assert!(text.contains("Frame Time: median within budget, but with spikes. Median 11.3 ms (budget 16.7 ms), worst 1428.3 ms, 3196 of 8744 samples outside (36.6%)"), "{text}");
        assert!(text.contains("(-400, -200, 1600) 1428.3 ms") && text.contains("Other sources not used: Publish"), "{text}");
        let mut over = metric.clone();
        over.median = 20_000.0;
        assert_eq!(verdict(&over), Verdict::Over);
        let mut calm = metric;
        calm.outside = 10;
        assert_eq!(verdict(&calm), Verdict::Within);
    }

    #[test]
    fn varias_fuentes_usa_la_conectada_y_si_no_la_remota_mas_reciente() {
        let mut sources = returned("call_tool.ProfilerToolset.ListSources.ok.response.json");
        let (chosen, others) = pick_source(&sources).unwrap();
        assert_eq!((label(&chosen).as_str(), others), ("Player1", vec!["Publish".to_string()]));
        sources[0]["bIsAlive"] = json!(true);
        assert_eq!(label(&pick_source(&sources).unwrap().0), "Publish");
        sources[0]["bHasQuantityData"] = json!(false);
        sources[1]["bHasQuantityData"] = json!(false);
        assert!(pick_source(&sources).is_none(), "a source without data is never used");
    }

    #[test]
    fn lee_lo_medido_sin_empezar_nada() {
        let (url, state) = fake(false, false, "");
        let text = render(profile_report(&url).unwrap().as_ref());
        assert!(text.contains("source «Player1» (game client, from a session that has ended)"), "{text}");
        let calls = state.calls.lock().unwrap().clone();
        assert!(!calls.iter().any(|c| ["StartSampling", "StopSampling", "SetEnabledMetrics", "ClearSamples"].contains(&c.as_str())), "{calls:?}");
        assert!(render(None).contains("Launch Session"));
    }

    #[test]
    fn prueba_guiada_activa_las_minimas_y_al_parar_lo_deja_como_estaba() {
        let dir = temp("guiada");
        let (url, state) = fake(true, true, "");
        let started = start(&url, &dir).unwrap();
        assert!(started.contains("Sampling 7 metrics on «Player1»"), "{started}");
        assert_eq!(saved_state(&dir).unwrap().enabled, vec![REQUIRED[0].to_string()]);
        assert_eq!(state.enabled.lock().unwrap().len(), 7);
        assert!(start(&url, &dir).unwrap_err().contains("already running"));
        let report = stop(&url, &dir).unwrap();
        assert!(report.contains("Frame Time") && report.contains("back as it was"), "{report}");
        assert_eq!(*state.enabled.lock().unwrap(), vec![REQUIRED[0].to_string()], "the source keeps its own metrics");
        assert!(*state.sampling.lock().unwrap(), "Monitor Performance was sampling and samples again");
        assert!(saved_state(&dir).is_none());
        assert!(!state.calls.lock().unwrap().contains(&"ClearSamples".to_string()));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sin_cliente_conectado_no_toca_nada() {
        let dir = temp("sin-cliente");
        let (url, state) = fake(false, false, "");
        assert!(start(&url, &dir).unwrap_err().contains("No game client is connected"));
        assert!(saved_state(&dir).is_none());
        assert!(!state.calls.lock().unwrap().iter().any(|c| c == "SetEnabledMetrics" || c == "StartSampling"));
        assert!(stop(&url, &dir).unwrap_err().contains("No guided test"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn si_falla_al_empezar_restaura() {
        let dir = temp("falla-empezar");
        let (url, state) = fake(true, false, "StartSampling");
        assert!(start(&url, &dir).unwrap_err().contains("put back as it was"));
        assert_eq!(*state.enabled.lock().unwrap(), vec![REQUIRED[0].to_string()]);
        assert!(saved_state(&dir).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sesion_cerrada_a_mitad_o_lectura_fallida_restaura_igual() {
        let dir = temp("cerrada");
        let (url, state) = fake(true, true, "GetMetricStats");
        start(&url, &dir).unwrap();
        let error = stop(&url, &dir).unwrap_err();
        assert!(error.contains("Could not read the test") && error.contains("back as it was"), "{error}");
        assert_eq!(*state.enabled.lock().unwrap(), vec![REQUIRED[0].to_string()]);
        assert!(*state.sampling.lock().unwrap());
        assert!(saved_state(&dir).is_none());

        // La app se cerró a mitad: el estado sigue en disco y `stop` restaura con otra conexión.
        let (url, _) = fake(true, true, "");
        start(&url, &dir).unwrap();
        let (gone, after) = fake(false, false, "SetEnabledMetrics");
        let report = stop(&gone, &{ dir.clone() }).unwrap();
        assert!(report.contains("could not set the metrics of «Player1» back"), "{report}");
        assert!(*after.sampling.lock().unwrap(), "sampling was on before the test and is on again");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// En vivo con UEFN abierto, solo lee: `cargo test --lib profiler_en_vivo -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn profiler_en_vivo() {
        println!("{}", render(profile_report("http://127.0.0.1:8000/mcp").unwrap().as_ref()));
    }

    /// Prueba guiada en vivo, en dos pasos (`DBV_PROFILER_PHASE=start` y luego `stop`). Por defecto SOLO con
    /// `DBVUnrealAITest`; otro proyecto, con su permiso, en `DBV_PROFILER_PROJECT` (la carpeta). Si el log del editor
    /// dice que hay otro proyecto abierto, no toca nada. @spec REQ-153
    #[test]
    #[ignore]
    fn prueba_guiada_en_vivo() {
        let folder = std::env::var("DBV_PROFILER_PROJECT").unwrap_or_else(|_| "D:/Programacion/UEFN-Fornite/DBVUnrealAITest".to_string());
        let project = Path::new(&folder);
        let name = project.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let log = crate::unreal::uefn::discovery::editor_log().and_then(|l| std::fs::read_to_string(l).ok()).unwrap_or_default();
        let open = log.lines().rev().find(|l| l.contains("Opening project '")).unwrap_or("");
        assert!(!name.is_empty() && open.contains(&format!("/{name}/")), "UEFN no tiene abierto {name}: no se toca nada");
        let url = "http://127.0.0.1:8000/mcp";
        let phase = std::env::var("DBV_PROFILER_PHASE").unwrap_or_default();
        let result = if phase == "stop" { stop(url, project) } else { start(url, project) };
        println!("{phase}: {result:?}");
    }

    /// Solo lee: las fuentes del profiler tal como las da UEFN, para ver si hay un cliente vivo. @spec REQ-153
    #[test]
    #[ignore]
    fn fuentes_en_vivo() {
        let session = McpSession::connect("http://127.0.0.1:8000/mcp").unwrap();
        let sources = ask(&session, "ListSources", json!({}), DEFAULT_TIMEOUT).unwrap();
        for s in sources.as_array().cloned().unwrap_or_default() {
            println!("alive={} remote={} session={} name_len={}", flag(&s, "bIsAlive"), flag(&s, "bIsRemote"), s["handle"]["sessionIndex"], label(&s).len());
        }
        println!("{}", ask(&session, "GetSamplingStatus", json!({}), DEFAULT_TIMEOUT).unwrap());
    }

    #[test]
    fn nunca_borra_muestras() {
        let all: Vec<String> = tool_specs().iter().map(|s| s.to_string()).collect();
        assert!(!all.iter().any(|s| s.contains("ClearSamples")));
        let source = include_str!("profiler.rs");
        let code = source.split("#[cfg(test)]").next().unwrap_or("");
        let calls = code.matches(&format!("\"{}\"", ["Clear", "Samples"].concat())).count();
        assert_eq!(calls, 0, "ClearSamples is never called");
    }
}
