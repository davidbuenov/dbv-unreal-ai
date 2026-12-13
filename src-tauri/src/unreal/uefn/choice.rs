// =============================================================================
// DBV Unreal AI — Carpeta de UEFN y proyectos UEFN elegidos a mano
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-141
//
// Idea de Rafael Rodríguez Camero: si la detección falla (Fortnite instalado fuera de la carpeta habitual, un Launcher
// que cambia de formato…), el usuario indica dónde está UEFN o cuál es su `.uefnproject`.
// Se guarda en `Documentos/DBV Unreal AI/uefn.json`, al lado de `engine-overrides.json` y por el mismo motivo
// (`engine_choice.rs`). Nunca se escribe en el registro, en los ficheros de Epic ni en el proyecto.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::discovery::{is_studio_root, locate, read_uefnproject, UefnInstall, UefnProject};
use crate::unreal::{io_error, UnrealError};

pub const FILE_NAME: &str = "uefn.json";

/// Lo elegido a mano. Con valores por defecto: un fichero a medias o de otra versión no impide arrancar.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Choice {
    /// Carpeta de Fortnite que tiene UEFN.
    pub folder: Option<PathBuf>,
    /// `.uefnproject` elegidos a mano.
    pub projects: Vec<PathBuf>,
}

/// `Documentos/DBV Unreal AI/uefn.json`.
pub fn choice_file() -> Option<PathBuf> {
    let file = crate::paths::documents_library().and_then(|library| library.parent().map(|p| p.join(FILE_NAME)));
    file
}

/// Lo guardado; vacío si no hay fichero o no se entiende.
pub fn load(file: &Path) -> Choice {
    let choice = std::fs::read_to_string(file).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default();
    choice
}

fn save(file: &Path, choice: &Choice) -> Result<(), UnrealError> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|error| io_error(parent, &error))?;
    }
    let text = serde_json::to_string_pretty(choice).map_err(|error| UnrealError::Format(error.to_string()))?;
    let result = std::fs::write(file, text).map_err(|error| io_error(file, &error));
    result
}

/// La instalación de UEFN que contiene `folder`: vale la carpeta de Fortnite o cualquiera de dentro.
pub fn validate(folder: &Path) -> Result<UefnInstall, UnrealError> {
    let root = folder.ancestors().find(|dir| is_studio_root(dir)).ok_or_else(|| {
        UnrealError::NotFound(format!(
            "{} no tiene UEFN. Elige la carpeta de Fortnite (la que contiene «FortniteGame» y «Engine») y comprueba en el Epic Games Launcher que «Unreal Editor for Fortnite» está instalado",
            folder.display()
        ))
    })?;
    let install = locate(Some(root), &[], &[], None).ok_or_else(|| UnrealError::Format(format!("no se puede leer la versión de UEFN en {}", root.display())));
    install
}

/// Guarda la carpeta de UEFN (ya validada) o, con `None`, vuelve a la detección automática.
pub fn set_folder(file: &Path, root: Option<&Path>) -> Result<(), UnrealError> {
    let choice = Choice { folder: root.map(Path::to_path_buf), ..load(file) };
    save(file, &choice)
}

/// Recuerda un `.uefnproject` elegido a mano, sin repetirlo, y lo devuelve leído.
pub fn add_project(file: &Path, project: &Path) -> Result<UefnProject, UnrealError> {
    if !project.extension().is_some_and(|e| e.eq_ignore_ascii_case("uefnproject")) {
        return Err(UnrealError::Format(format!("{} no es un .uefnproject", project.display())));
    }
    let read = read_uefnproject(project)?;
    let mut choice = load(file);
    let key = |path: &Path| path.to_string_lossy().replace('\\', "/").to_lowercase();
    if !choice.projects.iter().any(|known| key(known) == key(project)) {
        choice.projects.push(project.to_path_buf());
        save(file, &choice)?;
    }
    Ok(read)
}

#[cfg(test)]
mod tests {
    use super::super::discovery::tests::{fake_fortnite, write_project};
    use super::*;

    /// @spec REQ-141 Vale la carpeta de Fortnite o una de dentro; solo el juego, u otra cosa, se rechaza explicando qué elegir.
    #[test]
    fn valida_la_carpeta_de_uefn() {
        let temp = tempfile::tempdir().unwrap();
        let studio = fake_fortnite(&temp.path().join("Juegos/Fortnite"), true);
        let install = validate(&studio).unwrap();
        assert_eq!((install.root.as_str(), install.version.version.as_str(), install.chosen), (studio.to_string_lossy().as_ref(), "43.12", true));
        assert_eq!(validate(&studio.join("FortniteGame").join("Binaries")).unwrap().root, install.root, "desde dentro se sube hasta la raíz");
        let game = fake_fortnite(&temp.path().join("SoloJuego"), false);
        assert!(validate(&game).unwrap_err().to_string().contains("no tiene UEFN"));
        assert!(validate(&temp.path().join("nada")).is_err());
    }

    /// @spec REQ-141 La carpeta se guarda y se quita sin perder los proyectos, y al revés.
    #[test]
    fn guarda_y_quita_la_carpeta_sin_tocar_los_proyectos() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("DBV Unreal AI").join(FILE_NAME);
        assert_eq!(load(&file), Choice::default());
        let project = write_project(temp.path(), "Isla", "Isla", "");
        add_project(&file, &project).unwrap();
        set_folder(&file, Some(Path::new("E:/Fortnite"))).unwrap();
        assert_eq!(load(&file), Choice { folder: Some("E:/Fortnite".into()), projects: vec![project.clone()] });
        set_folder(&file, None).unwrap();
        assert_eq!(load(&file), Choice { folder: None, projects: vec![project] });
        std::fs::write(&file, "{ roto").unwrap();
        assert_eq!(load(&file), Choice::default(), "un fichero ilegible no impide arrancar");
    }

    /// @spec REQ-141 Solo entran `.uefnproject` legibles, y una sola vez aunque cambien las barras o las mayúsculas.
    #[test]
    fn recuerda_los_proyectos_elegidos_sin_repetirlos() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join(FILE_NAME);
        let project = write_project(temp.path(), "Isla", "Isla", "");
        assert_eq!(add_project(&file, &project).unwrap().title, "Isla");
        add_project(&file, Path::new(&project.to_string_lossy().replace('\\', "/"))).unwrap();
        assert_eq!(load(&file).projects.len(), 1);
        assert!(add_project(&file, &temp.path().join("Isla/Isla.uplugin")).is_err());
        assert!(add_project(&file, &temp.path().join("no-existe.uefnproject")).is_err());
        assert_eq!(load(&file).projects.len(), 1);
    }
}
