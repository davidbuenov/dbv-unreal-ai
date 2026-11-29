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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unreal::discovery::PluginEntry;

    const SECRET: &str = "hf_SECRETO1234567890abcdef";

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
