// =============================================================================
// DBV Unreal AI — Qué toolset de UEFN cumple cada función, según la versión
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-142
//
// Epic cambia los nombres entre versiones: la 44.00 sustituyó los toolsets de Verse, Scene Graph y dispositivos de la
// 43.10 (fixtures en `tests/fixtures/unreal-mcp/`). Los nombres conocidos viven solo aquí.

use crate::unreal::mcp_client::{McpSession, ToolsetSummary};

/// Toolset de Verse (`ListFiles`, `ReadFile`, `WriteFile`, `Replace`, `Delete`, `BuildAll`), el más nuevo primero. Las
/// herramientas que usa la app tienen los mismos argumentos y respuestas en los dos.
pub const VERSE: [&str; 2] = ["SolarisEditor.VerseSourceEditorSubsystem", "VerseToolset.VerseToolset"];

/// Para la IA: cómo reconocer cada toolset sin fijar un nombre.
pub const GUIDE: &str = "Toolset names change between UEFN versions: use the ones unreal_list_toolsets shows. Verse source (WriteFile, BuildAll): SolarisEditor.VerseSourceEditorSubsystem (UEFN 44) or VerseToolset.VerseToolset (43). Scene Graph entities and prefabs: EntityEditor.SceneGraphEditorSubsystem (44) or ValkyrieToolset.EntityToolset and PrefabToolset (43). Creative devices: CreativeDeviceTools.CreativeDeviceSubsystem (44; place a device with EditorToolset.LevelToolset AddToSceneFromAsset) or ValkyrieFortniteToolset.DeviceToolset (43; PlaceDevice).";

/// ¿Es UEFN el editor que responde? Solo UEFN publica toolsets `Valkyrie*`. No por `serverInfo` (vacío en la 43.10) ni
/// por `instructions` (el usuario puede escribir las suyas), ni por una lista exacta, que falló con la 44.
pub fn is_uefn(toolsets: &[ToolsetSummary]) -> bool {
    toolsets.iter().any(|t| t.name.starts_with("Valkyrie"))
}

/// El toolset de Verse que publica este editor.
pub fn verse(toolsets: &[ToolsetSummary]) -> Option<&'static str> {
    VERSE.into_iter().find(|known| toolsets.iter().any(|t| t.name == *known))
}

/// Conecta con el UEFN de `url` y da su toolset de Verse, o por qué no se puede.
pub fn connect_verse(url: &str) -> Result<(McpSession, &'static str), String> {
    let session = McpSession::connect(url).map_err(|e| e.to_string())?;
    let toolsets = session.list_toolsets().map_err(|e| e.to_string())?;
    let toolset = verse(&toolsets);
    match (is_uefn(&toolsets), toolset) {
        (false, _) => Err("the editor on the MCP port is not UEFN".into()),
        (true, None) => Err(format!("this UEFN version does not publish a Verse toolset the app knows ({}): update DBV Unreal AI", VERSE.join(" or "))),
        (true, Some(toolset)) => Ok((session, toolset)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unreal::mcp_client::parse_toolset_list;

    fn recorded(version: &str) -> Vec<ToolsetSummary> {
        let path = format!("{}/../tests/fixtures/unreal-mcp/{version}/list_toolsets.response.json", env!("CARGO_MANIFEST_DIR"));
        let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        parse_toolset_list(value.pointer("/result/content/0/text").and_then(serde_json::Value::as_str).unwrap())
    }

    /// @spec REQ-142, REQ-123 Las dos versiones de UEFN se reconocen; los editores de UE, no.
    #[test]
    fn reconoce_uefn_43_y_44_y_no_un_editor_de_ue() {
        assert!(is_uefn(&recorded("uefn-43.10")) && is_uefn(&recorded("uefn-44.00")));
        for ue in ["ue-5.8.4", "ue-5.9"] {
            assert!(!recorded(ue).is_empty() && !is_uefn(&recorded(ue)), "{ue}");
        }
    }

    /// @spec REQ-142
    #[test]
    fn cada_version_tiene_su_toolset_de_verse() {
        assert_eq!(verse(&recorded("uefn-43.10")), Some("VerseToolset.VerseToolset"));
        assert_eq!(verse(&recorded("uefn-44.00")), Some("SolarisEditor.VerseSourceEditorSubsystem"));
        assert_eq!(verse(&recorded("ue-5.9")), None);
    }

    /// Lo que se le cuenta a la IA existe de verdad en alguna de las versiones grabadas. @spec REQ-142
    #[test]
    fn la_guia_solo_cita_toolsets_que_existen() {
        let (old, new) = (recorded("uefn-43.10"), recorded("uefn-44.00"));
        let names: Vec<&str> = GUIDE.split([' ', '(', ')', ';', ',']).map(|w| w.trim_end_matches(['.', ':'])).filter(|w| w.contains('.')).collect();
        assert!(names.len() >= 7, "{names:?}");
        for name in names {
            assert!(old.iter().chain(&new).any(|t| t.name == name), "{name}");
        }
    }
}
