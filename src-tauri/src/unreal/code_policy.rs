// =============================================================================
// DBV Unreal AI — Qué ficheros del proyecto puede cambiar la IA
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-22, R-30
//
// Una sola definición, que se aplica donde la IA propone o escribe: la propuesta de la conversación
// (`applyChange` con `checkPath`), el permiso de un agente (`permissionRefusal`) y su escritura (`stageWrite`). No
// en la escritura a disco (`ai_write_file`): ahí también pasa «Deshacer», que tiene que poder devolver un fichero a
// como estaba aunque un agente lo hubiese tocado por su cuenta. Solo texto del proyecto: `Source/**` (C++ y `*.Build.cs`), `Content/Python/**`,
// `Config/*.ini`, la documentación de `dbv-unreal-ai/docs/**` y `docs/**` (`DOC_EXTENSIONS`) y los `.md` de la raíz (README, CHANGELOG…). Nunca `.uasset`/`.umap`, nada fuera del proyecto ni en `Plugins/` (los de la app la mantiene ella;
// los del usuario quedan fuera por decisión suya, 2026-11-01). Los mensajes van en inglés: los lee el modelo.

/// Plugins que instala y actualiza la app en el proyecto.
pub const APP_PLUGINS: [&str; 2] = ["DBVUnrealAI", "DBVUnrealAICpp"];

const SOURCE_EXTENSIONS: [&str; 6] = ["h", "hpp", "cpp", "c", "inl", "cs"];

/// Documentación de `dbv-unreal-ai/docs/**` (la carpeta de la IA en el proyecto) y `docs/**`: Markdown y lo que usa un manual en Typst (su tema, bibliografía, tablas y figuras). Nada
/// que se ejecute: los scripts y los PDF los lanza o los genera el agente, con su permiso.
const DOC_EXTENSIONS: [&str; 7] = ["md", "typ", "txt", "toml", "bib", "csv", "svg"];

/// La memoria y el plan tienen sus herramientas, que enseñan el cambio en una tarjeta y no pisan lo que hay.
const MEMORY_HINT: &str = "the project memory and plan are changed only with project_memory_propose, project_tasks_propose and project_task_update";

const ALLOWED: &str = "only Source/** (C++ and *.Build.cs), Content/Python/** (.py), Config/*.ini, documentation text (*.md, *.typ, *.txt, *.toml, *.bib, *.csv, *.svg) under dbv-unreal-ai/docs/** or docs/** and the *.md files at the project root can be changed";

/// Ruta relativa con `/`, sin `./` delante.
fn normalized(relative: &str) -> String {
    let unified = relative.trim().replace('\\', "/");
    unified.trim_start_matches("./").to_string()
}

/// Motivo por el que la IA no puede cambiar `relative` (relativa a la carpeta del `.uproject`), o `None` si puede.
pub fn code_path_problem(relative: &str) -> Option<String> {
    let path = normalized(relative);
    let parts: Vec<&str> = path.split('/').collect();
    let lower: Vec<String> = parts.iter().map(|p| p.to_ascii_lowercase()).collect();
    let extension = path.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).filter(|ext| !ext.contains('/')).unwrap_or_default();
    let outside = path.is_empty() || path.starts_with('/') || path.contains(':') || parts.iter().any(|p| p.is_empty() || *p == "." || *p == "..");
    if outside {
        return Some(format!("{relative}: the path must be relative to the project folder, without '..'"));
    }
    if parts.iter().any(|p| p.starts_with('.')) {
        return Some(format!("{path}: hidden files and folders cannot be changed"));
    }
    if matches!(extension.as_str(), "uasset" | "umap") {
        return Some(format!("{path}: .uasset and .umap are binary assets; change them with the editor tools, never as text"));
    }
    let allowed = match lower[0].as_str() {
        "source" => parts.len() > 1 && SOURCE_EXTENSIONS.contains(&extension.as_str()),
        "content" => parts.len() > 2 && lower[1] == "python" && extension == "py",
        "config" => parts.len() == 2 && extension == "ini",
        "docs" => parts.len() > 1 && DOC_EXTENSIONS.contains(&extension.as_str()),
        crate::project_memory::FOLDER => parts.len() > 2 && lower[1] == "docs" && DOC_EXTENSIONS.contains(&extension.as_str()),
        _ => parts.len() == 1 && extension == "md",
    };
    let app_plugin = lower[0] == "plugins" && parts.len() > 1 && APP_PLUGINS.iter().any(|p| p.eq_ignore_ascii_case(parts[1]));
    let result = if app_plugin {
        Some(format!("{path}: the {} plugin is installed and updated by DBV Unreal AI; never change it", parts[1]))
    } else if allowed {
        None
    } else if parts.len() == 2 && lower[0] == crate::project_memory::FOLDER && matches!(lower[1].as_str(), "memory.md" | "task.md") {
        Some(format!("{path}: {MEMORY_HINT}"))
    } else {
        Some(format!("{path}: {ALLOWED}"))
    };
    result
}

const UEFN_ALLOWED: &str = "only Verse files under Content/ (*.verse), documentation text (*.md, *.typ, *.txt, *.toml, *.bib, *.csv, *.svg) under dbv-unreal-ai/docs/** or docs/**, the *.md files of dbv-unreal-ai/publish/ (island page and shot list) and the *.md files at the project root can be changed in a UEFN project";

/// Motivo por el que la IA no puede cambiar `relative` en un proyecto UEFN, o `None` si puede. En UEFN el código es
/// Verse y vive en `Content/`; los `.uasset` y `.umap` se cambian con las herramientas del editor. @spec REQ-127
pub fn uefn_code_path_problem(relative: &str) -> Option<String> {
    let path = normalized(relative);
    let parts: Vec<&str> = path.split('/').collect();
    let lower: Vec<String> = parts.iter().map(|p| p.to_ascii_lowercase()).collect();
    let extension = path.rsplit_once('.').map(|(_, ext)| ext.to_ascii_lowercase()).filter(|ext| !ext.contains('/')).unwrap_or_default();
    let outside = path.is_empty() || path.starts_with('/') || path.contains(':') || parts.iter().any(|p| p.is_empty() || *p == "." || *p == "..");
    let hidden = parts.iter().any(|p| p.starts_with('.'));
    let allowed = match lower[0].as_str() {
        "content" => parts.len() > 1 && extension == "verse",
        "docs" => parts.len() > 1 && DOC_EXTENSIONS.contains(&extension.as_str()),
        // La ficha y la lista de tomas de la publicación (REQ-155, REQ-157): solo `.md` directos en `publish/`.
        crate::project_memory::FOLDER => (parts.len() > 2 && lower[1] == "docs" && DOC_EXTENSIONS.contains(&extension.as_str())) || (parts.len() == 3 && lower[1] == "publish" && extension == "md"),
        _ => parts.len() == 1 && extension == "md",
    };
    let result = if outside {
        Some(format!("{relative}: the path must be relative to the project folder, without '..'"))
    } else if hidden {
        Some(format!("{path}: hidden files and folders cannot be changed"))
    } else if matches!(extension.as_str(), "uasset" | "umap") {
        Some(format!("{path}: .uasset and .umap are binary assets; change them with the UEFN editor tools, never as text"))
    } else if allowed {
        None
    } else if parts.len() == 2 && lower[0] == crate::project_memory::FOLDER && matches!(lower[1].as_str(), "memory.md" | "task.md") {
        Some(format!("{path}: {MEMORY_HINT}"))
    } else {
        Some(format!("{path}: {UEFN_ALLOWED}"))
    };
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// @spec REQ-22
    #[test]
    fn deja_el_codigo_el_python_y_la_configuracion_del_proyecto() {
        for path in [
            "Source/Demo/DemoActor.h",
            "Source/Demo/Private/DemoActor.cpp",
            "Source/Demo/Demo.Build.cs",
            "Source/Demo.Target.cs",
            r"Source\Demo\DemoActor.cpp",
            "./Content/Python/tools/spawn.py",
            "Config/DefaultEngine.ini",
            "source/demo/x.CPP",
            "README.md",
            "CHANGELOG.en.md",
            "./Notas.MD",
            "docs/arquitectura.md",
            "Docs/guia/instalacion.MD",
            "docs/manual/main.typ",
            "dbv-unreal-ai/docs/manual/main.typ",
        ] {
            assert_eq!(code_path_problem(path), None, "{path}");
        }
    }

    /// @spec REQ-22, R-30
    #[test]
    fn rechaza_assets_binarios_lo_de_fuera_y_los_plugins() {
        let cases = [
            ("Content/Maps/Level.umap", "binary"),
            ("Content/Blueprints/BP_Demo.uasset", "binary"),
            ("../Otro/Source/A.cpp", "relative"),
            ("D:/Unreal/Demo/Source/A.cpp", "relative"),
            ("/etc/passwd", "relative"),
            ("Source/../Config/DefaultEngine.ini", "relative"),
            ("Plugins/DBVUnrealAI/Content/Python/dbv_unreal_ai/editor.py", "installed and updated by DBV Unreal AI"),
            ("plugins/dbvunrealaicpp/Source/X.cpp", "installed and updated by DBV Unreal AI"),
            ("Plugins/MiPlugin/Source/MiPlugin/A.cpp", "only Source/**"),
            ("Config/Windows/WindowsEngine.ini", "only Source/**"),
            ("Content/Python/readme.md", "only Source/**"),
            ("docs/script.py", "only Source/**"),
            ("README.txt", "only Source/**"),
            (".github/README.md", "hidden"),
            (".notas.md", "hidden"),
            ("Demo.uproject", "only Source/**"),
            ("Source/.vs/x.h", "hidden"),
            ("Source", "only Source/**"),
            ("", "relative"),
        ];
        for (path, expected) in cases {
            let problem = code_path_problem(path).unwrap_or_default();
            assert!(problem.contains(expected), "{path}: «{problem}» debería decir «{expected}»");
        }
    }

    /// Regresión (2026-12-13, la vio el usuario): la regla ya dejaba cambiar un `.typ`, pero la barrera de extensiones lo
    /// rechazaba después. Todo lo permitido aquí tiene que poder leerse y escribirse. @spec REQ-22, REQ-127
    #[test]
    fn todo_lo_permitido_pasa_tambien_la_barrera_de_extensiones() {
        for extension in SOURCE_EXTENSIONS.iter().chain(&DOC_EXTENSIONS).chain(&["py", "ini", "verse"]) {
            assert!(crate::ai::files::TEXT_EXTENSIONS.contains(extension), "falta .{extension} en TEXT_EXTENSIONS");
        }
    }

    #[test]
    fn en_uefn_solo_verse_de_content_y_documentacion() {
        // @spec REQ-127
        assert_eq!(uefn_code_path_problem("Content/zz_test.verse"), None);
        assert_eq!(uefn_code_path_problem("Content/Gameplay/zone.verse"), None);
        assert_eq!(uefn_code_path_problem("README.md"), None);
        // El manual en Typst del usuario (2026-12-13): se rechazaba y la IA acababa pidiendo PowerShell.
        for path in ["docs/manual/main.typ", "docs/manual/en/00_overview.typ", "docs/manual/settings/dbv-project.toml", "docs/manual/images/a.svg", "dbv-unreal-ai/docs/manual/main.typ", "dbv-unreal-ai/docs/notas.md"] {
            assert_eq!(uefn_code_path_problem(path), None, "{path}");
        }
        for path in ["docs/manual/build.ps1", "dbv-unreal-ai/docs/build.ps1", "dbv-unreal-ai/otro.md", "docs/a.py", "docs/a.js", "docs/a.html", "docs/manual/dist/guia.pdf", "main.typ", "docs"] {
            assert!(uefn_code_path_problem(path).is_some(), "{path}");
        }
        for problem in [uefn_code_path_problem("dbv-unreal-ai/task.md"), code_path_problem("dbv-unreal-ai/memory.md")] {
            assert!(problem.unwrap().contains("project_tasks_propose"), "dice con qué se cambia");
        }
        assert!(uefn_code_path_problem("Source/a.verse").unwrap().contains("only Verse files under Content/"));
        assert!(uefn_code_path_problem("../fuera/a.verse").is_some());
        assert!(uefn_code_path_problem("Content/Map.umap").unwrap().contains("binary"));
        assert!(uefn_code_path_problem("Content/a.py").is_some());
        assert!(uefn_code_path_problem("Content/.hidden/a.verse").is_some());
        // REQ-155, REQ-157: la ficha y la lista de tomas, y nada más de `publish/` (lo demás lo escribe la app).
        for path in ["dbv-unreal-ai/publish/ficha.md", "dbv-unreal-ai/publish/capturas.md"] {
            assert_eq!(uefn_code_path_problem(path), None, "{path}");
        }
        for path in ["dbv-unreal-ai/publish/guia.json", "dbv-unreal-ai/publish/tamano.json", "dbv-unreal-ai/publish/imagenes/a.md", "dbv-unreal-ai/publish/logo.png", "dbv-unreal-ai/publish/../a.md"] {
            assert!(uefn_code_path_problem(path).is_some(), "{path}");
        }
        // En un proyecto de UE, un .verse no se puede cambiar.
        assert!(code_path_problem("Content/a.verse").is_some());
    }

}
