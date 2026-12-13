// =============================================================================
// DBV Unreal AI — Qué hay instalado según el Epic Games Launcher (el nuevo y el antiguo)
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-140
//
// El Launcher nuevo (0.134, diciembre de 2026) ya no escribe `LauncherInstalled.dat`: guarda las instalaciones en
// `%LOCALAPPDATA%\com.epicgames.eglv2\installations.jsonl` (la carpeta está en el registro). La primera línea es una
// cabecera y las demás, cambios: vale la última de cada `installationId`, y `"deleted": true` la borra.
//
// Solo se lee ese fichero: nunca `auth\` ni nada más de la carpeta. `launchCommand` puede llevar credenciales, así que ni
// siquiera se lee en `Installation`: no puede llegar al log, a la interfaz ni a la IA.

use std::collections::HashMap;
use std::path::PathBuf;

use serde_json::Value;

const NEW_FOLDER: &str = "com.epicgames.eglv2";
const NEW_FILE: &str = "installations.jsonl";

/// Algo instalado con el Launcher (un motor de UE, Fortnite, UEFN…).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installation {
    /// `UE_5.9`, `Fortnite`, `Fortnite_Studio`…
    pub artifact_id: String,
    pub namespace: String,
    pub item_id: String,
    pub version: String,
    pub dir: PathBuf,
}

/// Una entrada, con los nombres de clave de cada formato. `None` si le falta la carpeta o el nombre.
fn installation(entry: &Value, keys: [&str; 5]) -> Option<Installation> {
    let text = |key: &str| entry.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let [artifact, namespace, item, version, dir] = keys.map(text);
    let complete = !artifact.is_empty() && !dir.is_empty();
    complete.then(|| Installation { artifact_id: artifact, namespace, item_id: item, version, dir: PathBuf::from(dir) })
}

/// Las instalaciones de `installations.jsonl`. Las líneas rotas se saltan; una actualización a medias
/// (`complete: false` con `version`) cuenta, porque lo instalado sigue ahí; sin `version`, aún no está instalado.
pub fn parse_jsonl(text: &str) -> Vec<Installation> {
    let mut order: Vec<String> = Vec::new();
    let mut current: HashMap<String, Option<Installation>> = HashMap::new();
    for entry in text.trim_start_matches('\u{feff}').lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
        let Some(id) = entry.get("installationId").and_then(Value::as_str) else { continue };
        let deleted = entry.get("deleted").and_then(Value::as_bool).unwrap_or(false);
        let value = if deleted { None } else { installation(&entry, ["artifactId", "namespace", "itemId", "version", "dir"]).filter(|i| !i.version.is_empty()) };
        if current.insert(id.to_string(), value).is_none() {
            order.push(id.to_string());
        }
    }
    order.iter().filter_map(|id| current.remove(id).flatten()).collect()
}

/// Las instalaciones de `LauncherInstalled.dat` (Launcher antiguo).
pub fn parse_legacy(text: &str) -> Vec<Installation> {
    let parsed: Option<Value> = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok();
    let list = parsed.as_ref().and_then(|v| v.get("InstallationList")).and_then(Value::as_array).cloned().unwrap_or_default();
    list.iter().filter_map(|entry| installation(entry, ["AppName", "NamespaceId", "ItemId", "AppVersion", "InstallLocation"])).collect()
}

/// Dónde puede estar `installations.jsonl`: la carpeta que dice el registro y la habitual.
fn new_files() -> Vec<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    #[cfg(windows)]
    {
        let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        let registered = hkcu
            .open_subkey_with_flags(r"Software\Epic Games\EpicGamesLauncher", winreg::enums::KEY_READ)
            .and_then(|key| key.get_value::<String, _>("AppDataPath"));
        folders.extend(registered.ok().map(PathBuf::from));
        folders.extend(dirs::data_local_dir().map(|d| d.join(NEW_FOLDER)));
    }
    folders.dedup();
    folders.into_iter().map(|folder| folder.join(NEW_FILE)).collect()
}

/// `LauncherInstalled.dat` en esta plataforma.
fn legacy_file() -> Option<PathBuf> {
    let base = if cfg!(target_os = "windows") {
        Some(std::env::var_os("PROGRAMDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData")))
    } else {
        std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
    };
    base.map(|b| b.join("Epic").join("UnrealEngineLauncher").join("LauncherInstalled.dat"))
}

/// Junta las dos fuentes. Primero la nueva: si el equipo conserva un `.dat` viejo, sus entradas solo completan.
pub fn merge(new_text: Option<&str>, legacy_text: Option<&str>) -> Vec<Installation> {
    let mut all = new_text.map(parse_jsonl).unwrap_or_default();
    for old in legacy_text.map(parse_legacy).unwrap_or_default() {
        if !all.iter().any(|i| i.artifact_id == old.artifact_id) {
            all.push(old);
        }
    }
    all
}

/// Lo instalado con el Launcher en esta máquina.
pub fn installations() -> Vec<Installation> {
    let new_text = new_files().iter().find_map(|file| std::fs::read_to_string(file).ok());
    let legacy_text = legacy_file().and_then(|file| std::fs::read_to_string(file).ok());
    merge(new_text.as_deref(), legacy_text.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    const JSONL: &str = include_str!("../../../tests/fixtures/launcher/installations.jsonl");
    const LEGACY: &str = r#"{"InstallationList": [
        {"InstallLocation": "C:\\Program Files\\Epic Games\\Fortnite", "NamespaceId": "fn", "ItemId": "1e8bda5cfbb641b9a9aea8bd62285f73", "ArtifactId": "Fortnite_Studio", "AppVersion": "++Fortnite+Release-43.10-CL-60458657-Windows", "AppName": "Fortnite_Studio"},
        {"InstallLocation": "D:\\Epic\\UE_5.8", "AppVersion": "5.8.4-1+++UE5+Release-5.8", "AppName": "UE_5.8"}
    ]}"#;

    fn names(list: &[Installation]) -> Vec<&str> {
        list.iter().map(|i| i.artifact_id.as_str()).collect()
    }

    /// @spec REQ-140 Vale el último cambio, lo borrado no sale, la línea cortada se salta y lo que aún no tiene versión no cuenta.
    #[test]
    fn lee_el_registro_de_cambios_del_launcher_nuevo() {
        let list = parse_jsonl(JSONL);
        assert_eq!(names(&list), vec!["Fortnite", "Fortnite_Studio", "UE_5.9"]);
        let studio = &list[1];
        assert_eq!(studio.version, "++Fortnite+Release-44.00-CL-61384392-Windows", "una actualización a medias cuenta, con lo que hay instalado");
        assert_eq!((studio.namespace.as_str(), studio.item_id.as_str()), ("fn", "1e8bda5cfbb641b9a9aea8bd62285f73"));
        assert_eq!(list[2].dir, PathBuf::from(r"D:\Epic\UE_5.9"));
    }

    /// @spec REQ-140 `launchCommand` puede llevar credenciales: no se guarda en ningún campo.
    #[test]
    fn la_orden_de_lanzamiento_no_se_conserva() {
        assert!(JSONL.contains("SECRETO"));
        assert!(!format!("{:?}", parse_jsonl(JSONL)).contains("SECRETO"));
    }

    /// @spec REQ-140 Algo que se borró y se volvió a instalar cuenta una sola vez.
    #[test]
    fn lo_reinstalado_sale_una_vez() {
        let line = r#"{"installationId":"x","dir":"D:\\A","artifactId":"UE_5.9","version":"5.9.0"}"#;
        let text = format!("{line}\n{{\"installationId\":\"x\",\"deleted\":true}}\n{line}\n");
        assert_eq!(parse_jsonl(&text).len(), 1);
    }

    /// @spec REQ-01, REQ-140 El Launcher antiguo nombraba un motor con otro producto y no siempre ponía la versión: vale la carpeta.
    #[test]
    fn el_fichero_antiguo_vale_aunque_no_nombre_el_motor() {
        let text = "\u{feff}{\"InstallationList\":[{\"InstallLocation\":\"d:\\\\Program Files\\\\Epic Games\\\\UE_5.8\",\"AppName\":\"QuixelBridge_5.8\"},{\"AppName\":\"x\"}]}";
        let dirs: Vec<PathBuf> = parse_legacy(text).into_iter().map(|i| i.dir).collect();
        assert_eq!(dirs, vec![PathBuf::from(r"d:\Program Files\Epic Games\UE_5.8")]);
    }

    /// @spec REQ-140 Solo el antiguo, los dos y ninguno.
    #[test]
    fn junta_las_dos_fuentes_y_gana_la_nueva() {
        assert_eq!(names(&merge(None, Some(LEGACY))), vec!["Fortnite_Studio", "UE_5.8"]);
        let both = merge(Some(JSONL), Some(LEGACY));
        assert_eq!(names(&both), vec!["Fortnite", "Fortnite_Studio", "UE_5.9", "UE_5.8"]);
        assert!(both[1].version.contains("44.00"));
        assert!(merge(None, None).is_empty());
        assert!(merge(Some("no es json"), Some("tampoco")).is_empty());
    }
}
