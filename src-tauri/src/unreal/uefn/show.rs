// =============================================================================
// DBV Unreal AI — «Enséñamelo»: llevar al editor de UEFN un actor o un asset
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-160
//
// UEFN 44.10 añade `ShowObject` a `EditorToolset.EditorAppToolset`: un actor del nivel se encuadra en el viewport y un
// asset se muestra en el Content Browser sin abrirlo. Solo mueve la vista del editor; no cambia el proyecto. Los
// grupos por actor del cálculo de memoria traen en `id` la ruta completa del actor, que es lo que pide (`refPath`).

use super::super::mcp_client::McpSession;
use serde_json::{json, Value};
use std::time::Duration;

pub const TOOLSET: &str = "EditorToolset.EditorAppToolset";
pub const TOOL: &str = "ShowObject";
const TIMEOUT: Duration = Duration::from_secs(20);

/// ¿Tiene esta versión de UEFN `ShowObject`? Sin conexión o sin la herramienta, no.
pub fn available(url: &str) -> bool {
    let found = McpSession::connect(url).ok().and_then(|session| session.describe_toolset(TOOLSET).ok()).is_some_and(|info| info.tools.iter().any(|t| t.name.rsplit('.').next() == Some(TOOL)));
    found
}

/// Lo que se le manda a `ShowObject` para una ruta (`/Isla/Mapa.Mapa:PersistentLevel.Actor` o `/Isla/Asset.Asset`).
pub fn arguments(path: &str) -> Value {
    json!({ "object": { "refPath": path } })
}

/// Una ruta de objeto de la isla: empieza por `/`, sin `..` ni saltos de línea. @spec REQ-160
pub fn valid_path(path: &str) -> bool {
    path.starts_with('/') && !path.contains("..") && !path.contains(['\n', '\r']) && path.len() <= 1024
}

/// Enseña `path` en el editor. Solo mueve la vista. @spec REQ-160
pub fn show(url: &str, path: &str) -> Result<String, String> {
    if !valid_path(path) {
        return Err(format!("not an object path of the island: {path}"));
    }
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let answer = session.call_toolset_tool(TOOLSET, TOOL, arguments(path), TIMEOUT).map_err(|e| e.to_string())?;
    let result = if answer.is_error { Err(super::publish::failure_message(&answer.text)) } else { Ok(format!("Shown in UEFN: {path}")) };
    result
}

#[cfg(test)]
mod tests {
    use super::super::fake_mcp::{serve, text_result, tool_name};
    use super::*;
    use std::sync::{Arc, Mutex};

    const ACTOR: &str = "/TestIsland/TestLevel.TestLevel:PersistentLevel.Device_Powerup_VisualEffect_V2_C_UAID_74563C6BD2C3801E03_1219850054";

    fn describe(with_show: bool) -> Value {
        let mut tools = vec![json!({ "name": "EditorToolset.EditorAppToolset.FocusOnActors", "description": "focus" })];
        if with_show {
            tools.push(json!({ "name": "EditorToolset.EditorAppToolset.ShowObject", "description": "Shows an object to the user." }));
        }
        text_result(&json!({ "toolsets": { TOOLSET: { "name": TOOLSET, "description": "", "tools": tools } } }).to_string())
    }

    #[test]
    fn manda_la_ruta_del_actor_como_refpath() {
        let seen = Arc::new(Mutex::new(Value::Null));
        let copy = seen.clone();
        let url = serve(move |body| {
            if tool_name(body) == TOOL {
                *copy.lock().unwrap() = body["params"]["arguments"].clone();
            }
            text_result("{}")
        });
        assert_eq!(show(&url, ACTOR).unwrap(), format!("Shown in UEFN: {ACTOR}"));
        let args = seen.lock().unwrap().clone();
        assert_eq!(args["toolset_name"], TOOLSET);
        assert_eq!(args["arguments"], json!({ "object": { "refPath": ACTOR } }));
    }

    /// En vivo con UEFN 44.10 abierto: encuadra el actor que más memoria ocupa. Solo mueve la vista del editor.
    /// `cargo test --lib ensenar_en_vivo -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn ensenar_en_vivo() {
        let url = "http://127.0.0.1:8000/mcp";
        assert!(available(url), "this UEFN has no ShowObject");
        let report = super::super::measure::memory_report(url).unwrap().expect("no memory calculation");
        let actor = &report.by_actor[0];
        println!("{} -> {:?}", actor.name, show(url, &actor.id));
    }

    #[test]
    fn solo_rutas_de_la_isla() {
        assert!(valid_path(ACTOR));
        for bad in ["", "Island", "/a/../b", "/a\nb", "C:/x"] {
            assert!(!valid_path(bad), "{bad}");
        }
        assert!(show("http://127.0.0.1:1/mcp", "../x").unwrap_err().contains("not an object path"));
    }

    #[test]
    fn disponible_solo_si_la_version_la_tiene() {
        let with = serve(|body| if tool_name(body).starts_with("describe_toolset") { describe(true) } else { text_result("{}") });
        assert!(available(&with));
        let without = serve(|body| if tool_name(body).starts_with("describe_toolset") { describe(false) } else { text_result("{}") });
        assert!(!available(&without));
        assert!(!available("http://127.0.0.1:1/mcp"));
    }
}
