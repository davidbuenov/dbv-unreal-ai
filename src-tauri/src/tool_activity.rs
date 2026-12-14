// =============================================================================
// DBV Unreal AI — Qué está haciendo la IA con cada herramienta
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-150
//
// Los agentes titulan todas sus llamadas igual («dbv-unreal-ai_unreal_call_tool»). El `--mcp` sí sabe qué piden, así que
// deja dos líneas por llamada en `<datos>/tool-activity.jsonl`, al empezar y al acabar, y la ventana las lee mientras
// dura el turno. Solo se anota la acción, el nombre de lo que toca y el error si falla: nunca código, textos ni
// resultados. Se queda en el equipo y rota a los 512 KB, como `tool-usage.jsonl`.

use std::io::Write;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const FILE: &str = "tool-activity.jsonl";
const OLD: &str = "tool-activity.old.jsonl";
const MAX_BYTES: u64 = 512 * 1024;
const MAX_TARGET: usize = 80;
const MAX_ERROR: usize = 300;

/// El principio (`done: false`) o el final de una llamada. Las dos líneas comparten `id`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    pub id: String,
    /// Milisegundos desde 1970.
    pub at: u64,
    pub project: String,
    /// Herramienta de la app y, con `unreal_call_tool`, la del editor.
    pub tool: String,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub done: bool,
    /// Por qué falló; vacío si fue bien.
    #[serde(default)]
    pub error: String,
}

/// Argumentos que nombran lo que se toca, por orden de preferencia. Cualquier otro se ignora: puede llevar contenido.
const NAMES: [&str; 24] = [
    "label", "devicepath", "actor", "entity", "instance", "assetname", "assetpath", "path", "filepath", "blueprint", "graph", "materialorfunction", "toexpression", "expression", "expressionclass", "name",
    "query", "topic", "namefilter", "title", "toolsetname", "toolset", "folderpath", "file",
];

fn clip(text: &str, max: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() > max { line.chars().take(max - 1).chain(['…']).collect() } else { line }
}

/// Nombre corto de una ruta de Unreal: `/Isla/Mapa.Mapa:PersistentLevel.Puerta_C_UAID_74563C…_12` → `Puerta`.
fn short_name(path: &str) -> String {
    let name = if path.starts_with('/') {
        let last = path.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or(path);
        // `Asset.Asset` y `PersistentLevel.Actor` acaban en el nombre; un fichero conserva su extensión.
        if path.contains(':') || last.split_once('.').is_some_and(|(a, b)| a == b || b.strip_suffix("_C") == Some(a)) { last.rsplit('.').next().unwrap_or(last) } else { last }
    } else {
        path
    };
    let name = name.split("_UAID_").next().unwrap_or(name);
    clip(name.strip_suffix("_C").unwrap_or(name), MAX_TARGET)
}

/// Sobre qué actúa una llamada, según sus argumentos. Vacío si no lo dice.
pub fn target(args: &Value) -> String {
    let Some(map) = args.as_object() else { return String::new() };
    NAMES
        .iter()
        .find_map(|wanted| {
            map.iter().filter(|(key, _)| key.replace('_', "").eq_ignore_ascii_case(wanted)).find_map(|(_, value)| {
                let text = value.as_str().or_else(|| value.get("refPath").and_then(Value::as_str))?;
                let name = short_name(text.trim());
                (!name.is_empty()).then_some(name)
            })
        })
        .unwrap_or_default()
}

/// Principio de una llamada. `arguments` son los que mandó la IA.
pub fn started(id: String, at: u64, project: &str, tool: &str, arguments: &Value) -> Activity {
    let inner = tool == "unreal_call_tool";
    let action = if inner { arguments.get("tool").and_then(Value::as_str).unwrap_or("").rsplit('.').next().unwrap_or("") } else { "" };
    let empty = Value::Null;
    let args = if inner { arguments.get("arguments").unwrap_or(&empty) } else { arguments };
    Activity { id, at, project: crate::tool_usage::project_key(project), tool: clip(tool, MAX_TARGET), action: clip(action, MAX_TARGET), target: target(args), done: false, error: String::new() }
}

/// Final de la misma llamada, con el error si el resultado MCP lo es.
pub fn finished(start: &Activity, at: u64, result: &Value) -> Activity {
    let failed = result.get("isError").and_then(Value::as_bool).unwrap_or(false);
    let text = result.pointer("/content/0/text").and_then(Value::as_str).unwrap_or("");
    let error = if failed { Some(clip(text, MAX_ERROR)).filter(|e| !e.is_empty()).unwrap_or_else(|| "error".into()) } else { String::new() };
    Activity { at, done: true, error, ..start.clone() }
}

/// Anota una línea. Un fallo de disco no debe romper la herramienta: se ignora.
pub fn record(data_dir: &Path, entry: &Activity) {
    let path = data_dir.join(FILE);
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = std::fs::rename(&path, data_dir.join(OLD));
    }
    let line = serde_json::to_string(entry).unwrap_or_default();
    let _ = std::fs::create_dir_all(data_dir);
    let _ = std::fs::OpenOptions::new().create(true).append(true).open(&path).and_then(|mut file| writeln!(file, "{line}"));
}

/// Líneas del proyecto desde `since` (ms), en el orden en que se escribieron.
pub fn since(data_dir: &Path, project: &str, since: u64) -> Vec<Activity> {
    let key = crate::tool_usage::project_key(project);
    [OLD, FILE]
        .iter()
        .filter_map(|file| std::fs::read_to_string(data_dir.join(file)).ok())
        .flat_map(|text| text.lines().filter_map(|line| serde_json::from_str::<Activity>(line).ok()).collect::<Vec<_>>())
        .filter(|entry| entry.at >= since && entry.project == key)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn dice_que_se_toca_con_su_nombre_corto() {
        let cases = [
            (json!({ "devicePath": { "refPath": "/Isla/Mapa.Mapa:PersistentLevel.Device_Sportbike_C_UAID_74563C6BD2C33C1E03_18" }, "optionName": "Speed", "value": "1" }), "Device_Sportbike"),
            (json!({ "assetPath": "/Isla/Materials/MI_Nieve.MI_Nieve" }), "MI_Nieve"),
            (json!({ "assetPath": "/Isla/Meshes/SM_Gorila", "name": "Gorila_Meta", "xform": {} }), "SM_Gorila"),
            (json!({ "path": "/Isla/race_hud.verse", "newString": "secreto" }), "race_hud.verse"),
            (json!({ "query": "fort_vehicle" }), "fort_vehicle"),
            (json!({ "code": "import unreal" }), ""),
            (json!(null), ""),
        ];
        for (args, expected) in cases {
            assert_eq!(target(&args), expected, "{args}");
        }
    }

    #[test]
    fn deja_principio_y_final_sin_guardar_contenido() {
        let dir = tempfile::tempdir().unwrap();
        let args = json!({ "toolset": "X", "tool": "WriteFile", "arguments": { "path": "/Isla/a.verse", "content": "secreto" } });
        let start = started("1-1".into(), 10, "D:/P/Isla/Isla.uefnproject", "unreal_call_tool", &args);
        record(dir.path(), &start);
        record(dir.path(), &finished(&start, 20, &json!({ "isError": true, "content": [{ "type": "text", "text": "no\n existe" }] })));
        record(dir.path(), &Activity { project: "otro".into(), ..start.clone() });
        let read = since(dir.path(), "d:\\P\\Isla", 5);
        assert_eq!(read.iter().map(|e| (e.action.as_str(), e.target.as_str(), e.done, e.error.as_str())).collect::<Vec<_>>(), [("WriteFile", "a.verse", false, ""), ("WriteFile", "a.verse", true, "no existe")]);
        assert_eq!(since(dir.path(), "D:/P/Isla", 15).len(), 1);
        assert!(!std::fs::read_to_string(dir.path().join(FILE)).unwrap().contains("secreto"));
    }
}
