// =============================================================================
// DBV Unreal AI — Medidas de una isla de UEFN antes de publicar
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-153
//
// Informe de memoria a partir del último cálculo de UEFN (`MemoryCalculationToolset`, visto en vivo en S193):
//   · Los peores puntos del mapa (`ListSamples`), y en el peor, qué lo ocupa por tipo de asset y por actor
//     (`ListPackageGroups`). Lo que se liberaría (`exclusiveBytes`) es una estimación y en la prueba salió 0:
//     con 0 se dice «no se sabe», nunca «no libera nada». Los grupos por actor se solapan (en vivo, tres efectos de
//     23,3 MiB cada uno con los mismos paquetes del juego base): el informe pide no sumarlos.
//   · Compara con el cálculo anterior si lo hay. Sin cálculos (UEFN los olvida al cerrarse) explica cómo lanzarlo.
//   · Solo lee: nunca lanza un cálculo.

use serde::Serialize;
use serde_json::{json, Value};

use super::publish::{call, Failure, MEMORY};
use crate::unreal::mcp_client::{McpSession, DEFAULT_TIMEOUT};

pub const MEMORY_REPORT: &str = "uefn_publish_memory";
/// Peores puntos y grupos que se enseñan: bastan para decidir qué quitar sin llenar la conversación.
const POINTS: u64 = 5;
const GROUPS: u64 = 8;
const MIB: f64 = 1024.0 * 1024.0;
const HOW: &str = "In UEFN, run Project > Launch Memory Calculation (it works from the editor, without a running session, and can take minutes; the result also shows in the Map Memory tab); then ask again. UEFN forgets the calculations when it closes.";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Point {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub bytes: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub name: String,
    pub bytes: f64,
    /// Lo que se liberaría al quitarlo; `None` si UEFN no lo sabe (da 0).
    pub frees: Option<f64>,
    pub packages: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Previous {
    pub peak_bytes: f64,
    pub result_time: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MemoryReport {
    pub peak_bytes: f64,
    pub limit_bytes: f64,
    pub result_time: String,
    pub world: String,
    pub previous: Option<Previous>,
    pub points: Vec<Point>,
    pub by_type: Vec<Group>,
    pub by_actor: Vec<Group>,
}

fn number(value: &Value, key: &str) -> f64 {
    value.get(key).and_then(Value::as_f64).unwrap_or(0.0)
}

fn text(value: &Value, key: &str) -> String {
    value.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn mib(bytes: f64) -> String {
    format!("{:.1} MiB", bytes / MIB)
}

/// El mundo que manda en el cálculo (`bGoverning`), o el primero. @spec REQ-153
pub fn governing_world(result: &Value) -> (i64, String) {
    let worlds = result.get("worlds").and_then(Value::as_array).cloned().unwrap_or_default();
    let world = worlds.iter().find(|w| w.get("bGoverning").and_then(Value::as_bool) == Some(true)).or(worlds.first()).cloned().unwrap_or(Value::Null);
    (world.get("world").and_then(Value::as_i64).unwrap_or(0), text(&world, "name"))
}

/// Puntos de `ListSamples`, el peor primero. @spec REQ-153
pub fn points_of(samples: &Value) -> Vec<Point> {
    let mut points: Vec<Point> = samples.as_array().cloned().unwrap_or_default().iter().map(|s| {
        let at = s.get("location").cloned().unwrap_or(Value::Null);
        Point { x: number(&at, "x"), y: number(&at, "y"), z: number(&at, "z"), bytes: number(s, "bytes") }
    }).collect();
    points.sort_by(|a, b| b.bytes.total_cmp(&a.bytes));
    points
}

/// Grupos de `ListPackageGroups` sin la lista de clases (larga y sin interés para decidir). @spec REQ-153
pub fn groups_of(value: &Value) -> Vec<Group> {
    value.get("groups").and_then(Value::as_array).cloned().unwrap_or_default().iter().map(|g| {
        let frees = number(g, "exclusiveBytes");
        Group { id: text(g, "id"), name: text(g, "name"), bytes: number(g, "bytes"), frees: (frees > 0.0).then_some(frees), packages: g.get("numPackages").and_then(Value::as_u64).unwrap_or(0) }
    }).collect()
}

/// Arma el informe con las respuestas de UEFN; `None` si no hay ningún cálculo. @spec REQ-153
pub fn report_of(results: &Value, samples: &Value, by_type: &Value, by_actor: &Value) -> Option<MemoryReport> {
    let list = results.as_array().cloned().unwrap_or_default();
    let newest = list.first()?;
    let previous = list.get(1).map(|p| Previous { peak_bytes: number(p, "peakBytes"), result_time: text(p, "resultTime") });
    Some(MemoryReport {
        peak_bytes: number(newest, "peakBytes"),
        limit_bytes: number(newest, "thresholdBytes"),
        result_time: text(newest, "resultTime"),
        world: governing_world(newest).1,
        previous,
        points: points_of(samples),
        by_type: groups_of(by_type),
        by_actor: groups_of(by_actor),
    })
}

fn group_lines(title: &str, groups: &[Group]) -> String {
    let lines: Vec<String> = groups.iter().map(|g| {
        let frees = g.frees.map(|f| format!("removing it frees about {}", mib(f))).unwrap_or_else(|| "what removing it frees is unknown (shared with other things)".to_string());
        format!("- {}: {} in {} packages; {frees}", g.name, mib(g.bytes), g.packages)
    }).collect();
    format!("{title}:\n{}", if lines.is_empty() { "- (nothing)".to_string() } else { lines.join("\n") })
}

/// El informe en texto para la IA. @spec REQ-153
pub fn render(report: Option<&MemoryReport>) -> String {
    let Some(r) = report else {
        return format!("No memory calculation in this UEFN session. {HOW}");
    };
    let change = r.previous.as_ref().map(|p| {
        let delta = r.peak_bytes - p.peak_bytes;
        let sign = if delta >= 0.0 { "+" } else { "-" };
        format!("\nCompared with the previous calculation ({}): {sign}{}.", p.result_time, mib(delta.abs()))
    }).unwrap_or_default();
    let points: Vec<String> = r.points.iter().map(|p| format!("- ({:.0}, {:.0}, {:.0}): {}", p.x, p.y, p.z, mib(p.bytes))).collect();
    let header = format!("Memory: {} of {} at the worst point of {} (calculated {}).{change}", mib(r.peak_bytes), mib(r.limit_bytes), r.world, r.result_time);
    let note = "Values are UEFN's estimate; data layers that start unloaded are not counted. Actor groups overlap (devices of the same kind share base-game packages): never add them up. Recommend only from these data, naming the asset type or actor.";
    format!("{header}\nWorst points (x, y, z in cm):\n{}\n{}\n{}\n{note}", if points.is_empty() { "- (none)".to_string() } else { points.join("\n") }, group_lines("At the worst point, by asset type", &r.by_type), group_lines("At the worst point, by actor", &r.by_actor))
}

fn failure_text(failure: Failure) -> String {
    let text = match failure {
        Failure::DialogOpen => "A window is open in UEFN: close it and ask again.".to_string(),
        Failure::MissingToolset => "This UEFN version has no memory calculation tools.".to_string(),
        Failure::Other(text) => text,
    };
    text
}

/// Lee el último cálculo de memoria del editor de `url`. Solo lee. @spec REQ-153
pub fn memory_report(url: &str) -> Result<Option<MemoryReport>, String> {
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let ask = |tool: &str, args: Value| call(&session, MEMORY, tool, args, DEFAULT_TIMEOUT).map_err(failure_text);
    let results = ask("ListResults", json!({ "maxResults": 2 }))?;
    let Some(newest) = results.as_array().and_then(|l| l.first()).cloned() else {
        return Ok(None);
    };
    let id = newest.get("resultId").and_then(Value::as_i64).unwrap_or(0);
    let (world, _) = governing_world(&newest);
    let samples = ask("ListSamples", json!({ "resultId": id, "world": world, "maxResults": POINTS }))?;
    let worst = points_index(&samples);
    let groups = |by: &str| ask("ListPackageGroups", json!({ "filter": { "resultId": id, "sampleIndex": worst }, "groupBy": by, "maxResults": GROUPS }));
    let (by_type, by_actor) = (groups("AssetType")?, groups("Actor")?);
    Ok(report_of(&results, &samples, &by_type, &by_actor))
}

/// El `sampleIndex` del peor punto. @spec REQ-153
fn points_index(samples: &Value) -> i64 {
    let list = samples.as_array().cloned().unwrap_or_default();
    let worst = list.iter().max_by(|a, b| number(a, "bytes").total_cmp(&number(b, "bytes")));
    worst.and_then(|s| s.get("sampleIndex")).and_then(Value::as_i64).unwrap_or(-1)
}

/// Definición de las herramientas de medida. @spec REQ-153
pub fn tool_specs() -> Vec<Value> {
    vec![json!({
        "name": MEMORY_REPORT,
        "description": "Read-only memory report of the open UEFN island from UEFN's last memory calculation: the worst points of the map and, at the worst one, what fills it by asset type and by actor, with what removing it would free when UEFN knows it; and the change since the previous calculation. If there is no calculation, it says how to run one. Recommend only from these data, naming the asset or actor.",
        "inputSchema": { "type": "object", "properties": {}, "required": [] },
        "annotations": { "readOnlyHint": true }
    })]
}

#[cfg(test)]
mod tests {
    use super::super::fake_mcp::{recorded_from, serve, text_result, tool_name};
    use super::*;

    fn returned(file: &str) -> Value {
        let result = recorded_from("uefn-44.00", file);
        result.get("structuredContent").and_then(|s| s.get("returnValue")).cloned().unwrap_or(Value::Null)
    }

    fn fixture(tool: &str, body: &Value) -> Value {
        let file = match tool {
            "ListResults" => "call_tool.MemoryCalculationToolset.ListResults.ok.response.json",
            "ListSamples" => "call_tool.MemoryCalculationToolset.ListSamples.ok.response.json",
            _ if body.to_string().contains("\"Actor\"") => "call_tool.MemoryCalculationToolset.ListPackageGroups.actor.response.json",
            _ => "call_tool.MemoryCalculationToolset.ListPackageGroups.type.response.json",
        };
        recorded_from("uefn-44.00", file)
    }

    #[test]
    fn informe_con_dos_calculos_peores_puntos_y_grupos() {
        let url = serve(|body| fixture(tool_name(body).as_str(), body));
        let report = memory_report(&url).unwrap().unwrap();
        assert_eq!(report.world, "/TestIsland/TestLevel");
        assert_eq!(report.points.len(), 3);
        assert!(report.points[0].bytes >= report.points[1].bytes);
        assert_eq!(report.by_type[0].name, "Static Mesh");
        assert_eq!(report.by_actor[0].name, "Island_VFX_NitroAura");
        assert_eq!(report.by_actor[0].frees, None, "exclusiveBytes 0 is unknown, not zero");
        let text = render(Some(&report));
        assert!(text.contains("82.0 MiB of 300.0 MiB") && text.contains("previous calculation") && text.contains("+0.0 MiB"), "{text}");
        assert!(text.contains("what removing it frees is unknown"), "{text}");
        assert!(!text.contains("/Script/Engine.AnimMontage"), "the class lists stay out");
        assert!(text.contains("never add them up"));
    }

    #[test]
    fn un_solo_calculo_no_compara_y_lo_liberable_se_dice_si_se_sabe() {
        let results = returned("call_tool.MemoryCalculationToolset.ListResults.ok.response.json");
        let one = json!([results[0].clone()]);
        let groups = json!({ "groups": [{ "id": "a", "name": "Big_Rock", "bytes": 4.0 * MIB, "exclusiveBytes": 2.0 * MIB, "numPackages": 3 }] });
        let report = report_of(&one, &json!([]), &groups, &groups).unwrap();
        assert_eq!(report.previous, None);
        let text = render(Some(&report));
        assert!(!text.contains("previous calculation"));
        assert!(text.contains("Big_Rock: 4.0 MiB in 3 packages; removing it frees about 2.0 MiB"), "{text}");
    }

    #[test]
    fn sin_calculo_explica_como_lanzarlo() {
        let url = serve(|body| if tool_name(body) == "ListResults" { text_result(r#"{"returnValue":[]}"#) } else { text_result("unexpected") });
        let report = memory_report(&url).unwrap();
        assert_eq!(report, None);
        assert!(render(None).contains("Launch Memory Calculation"));
    }

    /// En vivo con UEFN abierto (solo lee): `cargo test --lib memoria_en_vivo -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn memoria_en_vivo() {
        let report = memory_report("http://127.0.0.1:8000/mcp").unwrap();
        println!("{}", render(report.as_ref()));
    }

    #[test]
    fn ventana_abierta_lo_dice() {
        let url = serve(|_| json!({ "content": [{ "type": "text", "text": "a modal window is open" }], "isError": true }));
        assert!(memory_report(&url).unwrap_err().contains("window is open"));
    }
}
