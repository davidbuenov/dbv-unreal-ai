// =============================================================================
// DBV Unreal AI — Progreso de la guía de publicación de una isla de UEFN
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-154
//
// También lee los `.md` de `publish/` que escribe la IA (`PUBLISH_MD`).
// Guarda y lee el progreso de la guía (`GUIDE_FILE`, en la carpeta del proyecto) y da la huella del proyecto para saber
// si cambió después de marcar los pasos 1 a 4. La lógica de los pasos vive en `src/unreal/publishGuide.js`.
//   · Solo se escribe esa ruta fija: el comando no acepta rutas. Se guarda un objeto JSON de hasta `MAX_BYTES`.
//   · La huella es la fecha del último cambio en `Content/` y, con Git, la del último commit y los cambios sin
//     guardar. Sin Git es aproximada (copiar una carpeta cambia las fechas) y se dice.

use std::path::Path;

use serde::Serialize;
use serde_json::Value;

pub const GUIDE_FILE: &str = "dbv-unreal-ai/publish/guia.json";
/// Los `.md` de `publish/` que escribe la IA y lee la vista (REQ-155, REQ-157).
pub const PUBLISH_MD: [&str; 2] = ["ficha.md", "capturas.md"];
/// Una guía de 8 pasos ocupa menos de 2 KB: lo que pase de aquí no es una guía.
const MAX_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fingerprint {
    /// La que se compara: cambia si cambia el proyecto.
    pub key: String,
    pub last_change: Option<i64>,
    pub last_commit: Option<i64>,
    /// Sin control de versiones que la app lea: solo fechas de ficheros.
    pub approximate: bool,
}

/// Huella a partir de lo leído. @spec REQ-154
pub fn fingerprint_of(last_change: Option<i64>, git: Option<(Option<i64>, usize)>) -> Fingerprint {
    let show = |v: Option<i64>| v.map_or("-".to_string(), |n| n.to_string());
    let key = match git {
        Some((commit, changes)) => format!("git:{}:{changes}:{}", show(commit), show(last_change)),
        None => format!("files:{}", show(last_change)),
    };
    Fingerprint { key, last_change, last_commit: git.and_then(|(c, _)| c), approximate: git.is_none() }
}

/// Huella del proyecto de la carpeta `project_dir`. @spec REQ-154
pub fn fingerprint(project_dir: &Path, git: Option<&Path>) -> Fingerprint {
    let scan = super::publish::scan_content(project_dir);
    let state = crate::unreal::versioning::git_state(git, project_dir).filter(|s| s.problem.as_deref() != Some("noGit") && s.problem.as_deref() != Some("error"));
    fingerprint_of(scan.last_change, state.map(|s| (s.last_commit, s.changes.len())))
}

/// El progreso guardado, si lo hay y es un objeto. @spec REQ-154
pub fn load(project_dir: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(project_dir.join(GUIDE_FILE)).ok()?;
    serde_json::from_str::<Value>(&text).ok().filter(Value::is_object)
}

/// Guarda el progreso en `GUIDE_FILE`. @spec REQ-154
pub fn save(project_dir: &Path, guide: &Value) -> Result<(), String> {
    if !guide.is_object() {
        return Err("the guide must be a JSON object".to_string());
    }
    let text = serde_json::to_string_pretty(guide).map_err(|e| e.to_string())?;
    if text.len() > MAX_BYTES {
        return Err("the guide is too large".to_string());
    }
    let file = project_dir.join(GUIDE_FILE);
    file.parent().map(std::fs::create_dir_all).transpose().map_err(|e| e.to_string())?;
    crate::paths::replace_file(&file.with_extension("json.tmp"), &file, text.as_bytes()).map_err(|e| e.to_string())
}

/// Lee `publish/<name>` si es uno de `PUBLISH_MD`; `None` si no existe. @spec REQ-155, REQ-157
pub fn read_md(project_dir: &Path, name: &str) -> Result<Option<String>, String> {
    if !PUBLISH_MD.contains(&name) {
        return Err(format!("only {} can be read from dbv-unreal-ai/publish/", PUBLISH_MD.join(", ")));
    }
    let file = project_dir.join("dbv-unreal-ai/publish").join(name);
    let text = std::fs::read_to_string(&file).ok();
    Ok(text)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn huella_con_git_y_sin_el() {
        let with = fingerprint_of(Some(100), Some((Some(90), 2)));
        assert_eq!((with.key.as_str(), with.approximate), ("git:90:2:100", false));
        let without = fingerprint_of(Some(100), None);
        assert_eq!((without.key.as_str(), without.approximate), ("files:100", true));
        assert_ne!(fingerprint_of(Some(101), None).key, without.key, "a later change changes the key");
        assert_eq!(fingerprint_of(None, None).key, "files:-");
    }

    #[test]
    fn guarda_y_lee_solo_objetos_en_su_ruta() {
        let dir = std::env::temp_dir().join(format!("dbv-guide-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load(&dir), None);
        let guide = json!({ "version": 1, "steps": { "review": { "done": true, "at": 1, "fingerprint": "files:1" } } });
        save(&dir, &guide).unwrap();
        assert!(dir.join("dbv-unreal-ai/publish/guia.json").is_file());
        assert_eq!(load(&dir), Some(guide));
        assert!(save(&dir, &json!([1, 2])).is_err());
        assert!(save(&dir, &json!({ "big": "x".repeat(MAX_BYTES) })).is_err());
        std::fs::write(dir.join(GUIDE_FILE), "[]").unwrap();
        assert_eq!(load(&dir), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn solo_lee_la_ficha_y_la_lista_de_tomas() {
        let dir = std::env::temp_dir().join(format!("dbv-guide-md-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("dbv-unreal-ai/publish")).unwrap();
        std::fs::write(dir.join("dbv-unreal-ai/publish/ficha.md"), "# Ficha").unwrap();
        assert_eq!(read_md(&dir, "ficha.md").unwrap().as_deref(), Some("# Ficha"));
        assert_eq!(read_md(&dir, "capturas.md").unwrap(), None);
        assert!(read_md(&dir, "../../secret.md").is_err());
        assert!(read_md(&dir, "guia.json").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn huella_de_una_carpeta_sin_git() {
        let dir = std::env::temp_dir().join(format!("dbv-guide-fp-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Content")).unwrap();
        std::fs::write(dir.join("Content/a.verse"), "x").unwrap();
        let print = fingerprint(&dir, None);
        assert!(print.approximate && print.last_change.is_some(), "{print:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
