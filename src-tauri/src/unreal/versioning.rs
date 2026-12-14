// =============================================================================
// DBV Unreal AI — Control de versiones del proyecto
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-147
//
// Dice si el proyecto tiene control de versiones y, si es Git, crea un punto de guardado (un commit normal en la rama
// actual). Reglas:
//   · Mirar no cambia nada: ni el índice, ni la configuración, ni la red.
//   · El punto de guardado solo incluye la carpeta del proyecto, nunca sube nada y no se salta los hooks.
//   · Solo se guarda la lista que la persona ha visto: si cambió entre medias, se rechaza y se vuelve a enseñar.
//   · Lore y los demás solo se detectan aquí. Las versiones de Lore se guardan a través de UEFN (`versioning.js`):
//     Epic pide no usar `lore.exe` con el proyecto abierto en el editor.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde::Serialize;

use super::uefn::discovery as uefn;
use super::{ini, UnrealError};

/// Carpetas que Unreal regenera: no entran en el punto de guardado aunque falten en `.gitignore`.
const GENERATED: [&str; 3] = ["Intermediate", "Saved", "DerivedDataCache"];
/// GitHub rechaza los ficheros de más de 100 MB que no van por Git LFS.
const LARGE_FILE: u64 = 100 * 1024 * 1024;
const MESSAGE: &str = "Checkpoint before AI changes (DBV Unreal AI)";

/// Repositorio Git del proyecto.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitState {
    pub root: String,
    /// Vacía si no se está en ninguna rama.
    pub branch: String,
    /// Fecha del último commit (segundos Unix), o `None` si aún no hay ninguno.
    pub last_commit: Option<i64>,
    /// Ficheros del proyecto sin guardar en Git, relativos a la raíz del repositorio.
    pub changes: Vec<String>,
    pub bytes: u64,
    /// Los de más de 100 MB.
    pub large: Vec<String>,
    /// Por qué no se puede crear un punto de guardado: `noGit`, `busy`, `detached`, `noIdentity` o `error`.
    pub problem: Option<String>,
    pub detail: String,
    /// De `changes`, los que faltan por preparar: `git add` falla con un borrado que ya lo está.
    #[serde(skip)]
    unstaged: Vec<String>,
}

/// Control de versiones del proyecto. @spec REQ-147
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Versioning {
    pub git: Option<GitState>,
    /// Proveedor elegido en el editor o reconocido por sus ficheros: `Lore`, `Perforce`, `Plastic SCM`…
    pub provider: Option<String>,
    /// En UEFN, `false` si el editor aún no ha guardado los ajustes del proyecto: no se sabe si usa uno.
    pub known: bool,
    pub uefn: bool,
    /// La caché local de Lore está dañada y no puede guardar versiones (`lore.rs`). @spec REQ-148
    pub lore_damaged: bool,
}

/// Commit creado.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Checkpoint {
    pub commit: String,
    pub files: usize,
}

/// `None` si el valor del editor significa «sin proveedor» o si es Git, que se mira aparte.
fn real_provider(value: &str) -> Option<String> {
    let name = value.trim().trim_matches('"');
    let none = name.is_empty() || name.eq_ignore_ascii_case("none") || name.to_ascii_lowercase().starts_with("git");
    (!none).then(|| name.to_string())
}

/// Proveedor de un proyecto UEFN y si se sabe. Está en `VK_Projects/<projectId>.ini`. @spec REQ-147
pub fn uefn_provider(config: &Path, project_id: &str) -> (Option<String>, bool) {
    // El id sale de un fichero del proyecto: solo vale como nombre de fichero, nunca como ruta.
    let valid = !project_id.is_empty() && project_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    let text = valid.then(|| std::fs::read_to_string(config.join("VK_Projects").join(format!("{project_id}.ini"))).ok()).flatten();
    let value = text.as_deref().and_then(|t| ini::get(t, "/Script/ValkyrieEditor.ValkyriePerProjectUserConfig", "SourceControlProviderName"));
    (value.as_deref().and_then(real_provider), value.is_some())
}

/// Proveedor elegido en el editor de Unreal para este proyecto.
fn editor_provider(dir: &Path) -> Option<String> {
    ["WindowsEditor", "MacEditor", "LinuxEditor"].iter().find_map(|platform| {
        let text = std::fs::read_to_string(dir.join("Saved").join("Config").join(platform).join("SourceControlSettings.ini")).ok()?;
        real_provider(&ini::get(&text, "SourceControl.SourceControlSettings", "Provider")?)
    })
}

/// Un control de versiones reconocido por lo que deja en la carpeta del proyecto o en las de encima.
fn provider_from_files(dir: &Path) -> Option<String> {
    let marks = [(".lore", "Lore"), (".urc", "Unreal Revision Control"), (".p4config", "Perforce"), ("p4config.txt", "Perforce"), (".plastic", "Plastic SCM"), (".svn", "Subversion")];
    dir.ancestors().find_map(|folder| marks.iter().find(|(mark, _)| folder.join(mark).exists()).map(|(_, name)| (*name).to_string()))
}

/// Git sin ventana de consola, sin preguntar nada y con los mensajes en inglés.
fn run(git: &Path, dir: &Path, args: &[&str]) -> Result<String, String> {
    run_program(git, dir, args, "")
}

/// Igual que `run`, con `input` por la entrada estándar.
pub(super) fn run_program(program: &Path, dir: &Path, args: &[&str], input: &str) -> Result<String, String> {
    let mut command = Command::new(program);
    command.current_dir(dir).args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    command.env("GIT_TERMINAL_PROMPT", "0").env("GIT_OPTIONAL_LOCKS", "0").env("LC_ALL", "C");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().map_err(|error| error.to_string())?;
    // Si git acaba sin leerlo todo, lo que cuenta es su código de salida.
    let _ = child.stdin.take().map(|mut stdin| stdin.write_all(input.as_bytes()));
    let output = child.wait_with_output().map_err(|error| error.to_string())?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    let result = if output.status.success() { Ok(stdout) } else { Err(format!("{} {}", stderr.trim(), stdout.trim()).trim().to_string()) };
    result
}

/// `args` limitados a la carpeta del proyecto, sin lo que Unreal regenera.
fn scoped<'a>(args: &[&'a str], excludes: &'a [String]) -> Vec<&'a str> {
    let mut all = args.to_vec();
    all.extend(["--", "."]);
    all.extend(excludes.iter().map(String::as_str));
    all
}

fn excludes() -> Vec<String> {
    GENERATED.iter().map(|folder| format!(":(exclude){folder}")).collect()
}

/// Rutas de `git status --porcelain=v1 -z --no-renames`: estado en el índice y en disco, un espacio y la ruta.
/// Devuelve todas y, aparte, las que no están preparadas del todo.
fn parse_status(text: &str) -> (Vec<String>, Vec<String>) {
    let mut entries: Vec<&str> = text.split('\0').filter(|entry| entry.len() > 3 && entry.is_char_boundary(3)).collect();
    entries.sort_by_key(|entry| &entry[3..]);
    let paths = |only_unstaged: bool| entries.iter().filter(|e| !only_unstaged || e.as_bytes()[1] != b' ').map(|e| e[3..].to_string()).collect();
    (paths(false), paths(true))
}

/// ¿Hay una fusión, un rebase u otra operación a medias?
fn in_progress(git_dir: &Path) -> bool {
    ["MERGE_HEAD", "CHERRY_PICK_HEAD", "REVERT_HEAD", "rebase-merge", "rebase-apply"].iter().any(|mark| git_dir.join(mark).exists())
}

/// Estado del repositorio Git, o `None` si el proyecto no está en uno (o ese repositorio lo ignora). @spec REQ-147
pub fn git_state(git: Option<&Path>, dir: &Path) -> Option<GitState> {
    let root = dir.ancestors().find(|folder| folder.join(".git").exists())?;
    let mut state = GitState { root: root.to_string_lossy().into_owned(), ..GitState::default() };
    let Some(git) = git else {
        state.problem = Some("noGit".into());
        return Some(state);
    };
    if root != dir && run(git, dir, &["check-ignore", "-q", "."]).is_ok() {
        return None;
    }
    let excluded = excludes();
    let listed = run(git, dir, &scoped(&["status", "--porcelain=v1", "-z", "--no-renames", "--untracked-files=all"], &excluded));
    match listed {
        Err(error) => {
            state.problem = Some("error".into());
            state.detail = error;
        }
        Ok(text) => {
            (state.changes, state.unstaged) = parse_status(&text);
            for path in &state.changes {
                let size = std::fs::metadata(root.join(path)).map_or(0, |meta| meta.len());
                state.bytes += size;
                if size > LARGE_FILE {
                    state.large.push(path.clone());
                }
            }
            state.branch = run(git, dir, &["symbolic-ref", "--short", "-q", "HEAD"]).unwrap_or_default().trim().to_string();
            state.last_commit = run(git, dir, &["log", "-1", "--format=%ct"]).ok().and_then(|t| t.trim().parse().ok());
            let git_dir = run(git, dir, &["rev-parse", "--absolute-git-dir"]).map(|t| PathBuf::from(t.trim())).unwrap_or_default();
            let problem = if in_progress(&git_dir) {
                Some("busy")
            } else if state.branch.is_empty() {
                Some("detached")
            } else if run(git, dir, &["var", "GIT_COMMITTER_IDENT"]).is_err() {
                Some("noIdentity")
            } else {
                None
            };
            state.problem = problem.map(str::to_string);
        }
    }
    Some(state)
}

/// Control de versiones del proyecto (ruta de su `.uproject` o `.uefnproject`, o su carpeta). @spec REQ-147
pub fn status(project: &str, git: Option<&Path>, uefn_config: Option<&Path>) -> Versioning {
    let dir = crate::paths::project_folder(project);
    let is_uefn = project.to_ascii_lowercase().ends_with(".uefnproject");
    let (chosen, known) = if is_uefn {
        let id = uefn::read_uefnproject(Path::new(project)).map(|p| p.project_id).unwrap_or_default();
        uefn_config.map_or((None, false), |config| uefn_provider(config, &id))
    } else {
        (editor_provider(&dir), true)
    };
    // En UEFN manda lo elegido en el editor: al desconectar un proyecto, su carpeta `.lore` se queda ahí.
    let provider = if is_uefn && known { chosen } else { chosen.or_else(|| provider_from_files(&dir)) };
    Versioning { git: git_state(git, &dir), provider, known, uefn: is_uefn, lore_damaged: false }
}

/// Crea el punto de guardado con exactamente los ficheros que la persona ha visto (`expected`). @spec REQ-147
pub fn checkpoint(git: &Path, dir: &Path, expected: &[String]) -> Result<Checkpoint, UnrealError> {
    let state = git_state(Some(git), dir).ok_or_else(|| UnrealError::NotFound("the project is not in a Git repository".into()))?;
    if let Some(problem) = state.problem {
        return Err(UnrealError::Protocol(format!("{problem} {}", state.detail).trim().to_string()));
    }
    if state.changes != expected {
        return Err(UnrealError::Conflict("the files changed since the list was shown".into()));
    }
    if state.changes.is_empty() {
        return Err(UnrealError::NotFound("nothing to save".into()));
    }
    // Git recibe la lista exacta, como rutas literales: nada más entra en el commit, aunque ya estuviera preparado.
    let root = PathBuf::from(&state.root);
    let from_list = ["--pathspec-from-file=-", "--pathspec-file-nul"];
    if !state.unstaged.is_empty() {
        run_program(git, &root, &[["--literal-pathspecs", "add", "-A"].as_slice(), &from_list].concat(), &state.unstaged.join("\0")).map_err(UnrealError::Protocol)?;
    }
    run_program(git, &root, &[["--literal-pathspecs", "commit", "-q", "-m", MESSAGE].as_slice(), &from_list].concat(), &state.changes.join("\0")).map_err(UnrealError::Protocol)?;
    let commit = run(git, dir, &["rev-parse", "--short", "HEAD"]).map_err(UnrealError::Protocol)?.trim().to_string();
    Ok(Checkpoint { commit, files: state.changes.len() })
}

/// `.../Saved/Config/WindowsEditor` de UEFN.
pub fn uefn_config_dir() -> Option<PathBuf> {
    let dir = uefn::saved_dir().map(|saved| saved.join("Config").join("WindowsEditor"));
    dir
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "2411e6f9-4785-39b5-2ef7-e6b549c2aa9c";

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Repositorio con el proyecto en `Juego/` y un commit. `None` si la máquina no tiene git.
    fn repository() -> Option<(tempfile::TempDir, PathBuf, PathBuf)> {
        let git = crate::ai::detect::which("git")?;
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().to_path_buf();
        let project = root.join("Juego");
        write(&project.join("Juego.uproject"), "{}");
        write(&root.join("fuera.txt"), "uno");
        run(&git, &root, &["init", "-q", "-b", "main"]).unwrap();
        run(&git, &root, &["config", "user.name", "Prueba"]).unwrap();
        run(&git, &root, &["config", "user.email", "prueba@example.com"]).unwrap();
        run(&git, &root, &["config", "commit.gpgsign", "false"]).unwrap();
        run(&git, &root, &["add", "-A"]).unwrap();
        run(&git, &root, &["commit", "-q", "-m", "uno"]).unwrap();
        Some((temp, git, project))
    }

    #[test]
    fn lee_el_proveedor_de_uefn() {
        let config = tempfile::tempdir().unwrap();
        let file = config.path().join("VK_Projects").join(format!("{ID}.ini"));
        assert_eq!(uefn_provider(config.path(), ID), (None, false), "sin ajustes no se sabe");
        for (value, expected) in [("", None), ("None", None), ("Lore", Some("Lore")), ("Unreal Revision Control", Some("Unreal Revision Control"))] {
            write(&file, &format!("[/Script/ValkyrieEditor.ValkyriePerProjectUserConfig]\nSourceControlProviderName={value}\nSourceControlProviderParameters=()\n"));
            assert_eq!(uefn_provider(config.path(), ID), (expected.map(str::to_string), true), "{value}");
        }
        assert_eq!(uefn_provider(config.path(), "../fuera"), (None, false));
    }

    #[test]
    fn en_uefn_manda_el_editor_y_la_carpeta_de_lore_solo_si_no_se_sabe() {
        let config = tempfile::tempdir().unwrap();
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("Isla.uefnproject");
        write(&project, &format!(r#"{{"bindings":{{"projectId":"{ID}"}}}}"#));
        std::fs::create_dir(temp.path().join(".lore")).unwrap();
        let read = || status(&project.to_string_lossy(), None, Some(config.path()));
        assert_eq!((read().provider.as_deref(), read().known, read().uefn), (Some("Lore"), false, true));
        write(&config.path().join("VK_Projects").join(format!("{ID}.ini")), "[/Script/ValkyrieEditor.ValkyriePerProjectUserConfig]\nSourceControlProviderName=None\n");
        assert_eq!((read().provider, read().known), (None, true));
    }

    #[test]
    fn lee_el_proveedor_de_un_proyecto_de_unreal() {
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("Juego.uproject");
        write(&project, "{}");
        let read = || status(&project.to_string_lossy(), None, None);
        assert_eq!(read().provider, None);
        assert!(read().known && !read().uefn);
        write(&temp.path().join("Saved/Config/WindowsEditor/SourceControlSettings.ini"), "[SourceControl.SourceControlSettings]\nProvider=Perforce\n");
        assert_eq!(read().provider.as_deref(), Some("Perforce"));
        // Git se mira por su repositorio, no por lo que diga el editor.
        write(&temp.path().join("Saved/Config/WindowsEditor/SourceControlSettings.ini"), "[SourceControl.SourceControlSettings]\nProvider=Git LFS 2\n");
        assert_eq!(read().provider, None);
        write(&temp.path().join(".p4config"), "");
        assert_eq!(read().provider.as_deref(), Some("Perforce"));
    }

    #[test]
    fn el_punto_de_guardado_solo_incluye_el_proyecto() {
        let Some((temp, git, project)) = repository() else { return };
        assert!(git_state(Some(&git), &project).unwrap().changes.is_empty());
        write(&project.join("Content/ñu con espacio.uasset"), "datos");
        write(&project.join("Saved/registro.log"), "x");
        write(&project.join("Intermediate/obj.bin"), "x");
        write(&temp.path().join("fuera.txt"), "dos");
        run(&git, temp.path(), &["add", "fuera.txt"]).unwrap();

        let state = git_state(Some(&git), &project).unwrap();
        assert_eq!(state.changes, vec!["Juego/Content/ñu con espacio.uasset"]);
        assert_eq!((state.bytes, state.branch.as_str(), state.problem), (5, "main", None));
        assert!(state.last_commit.is_some());

        let done = checkpoint(&git, &project, &state.changes).unwrap();
        assert_eq!(done.files, 1);
        assert!(git_state(Some(&git), &project).unwrap().changes.is_empty());
        // Lo que la persona tenía preparado fuera del proyecto sigue preparado y sin guardar.
        assert_eq!(run(&git, temp.path(), &["diff", "--cached", "--name-only"]).unwrap().trim(), "fuera.txt");
    }

    #[test]
    fn funciona_con_las_carpetas_generadas_en_gitignore_y_con_borrados() {
        let Some((temp, git, project)) = repository() else { return };
        write(&temp.path().join("Juego/.gitignore"), "Saved/\nIntermediate/\nDerivedDataCache/\n");
        write(&project.join("Saved/registro.log"), "x");
        std::fs::remove_file(project.join("Juego.uproject")).unwrap();
        let changes = git_state(Some(&git), &project).unwrap().changes;
        assert_eq!(changes, vec!["Juego/.gitignore", "Juego/Juego.uproject"]);
        assert_eq!(checkpoint(&git, &project, &changes).unwrap().files, 2);
        // Un borrado que la persona ya había preparado.
        std::fs::remove_dir_all(project.join("Saved")).unwrap();
        write(&project.join("nuevo.txt"), "x");
        run(&git, temp.path(), &["rm", "-q", "Juego/.gitignore"]).unwrap();
        let changes = git_state(Some(&git), &project).unwrap().changes;
        assert_eq!(checkpoint(&git, &project, &changes).unwrap().files, 2);
    }

    #[test]
    fn no_guarda_nada_distinto_de_lo_ensenado() {
        let Some((_temp, git, project)) = repository() else { return };
        write(&project.join("a.txt"), "a");
        let seen = git_state(Some(&git), &project).unwrap().changes;
        write(&project.join("b.txt"), "b");
        assert!(matches!(checkpoint(&git, &project, &seen), Err(UnrealError::Conflict(_))));
        assert_eq!(git_state(Some(&git), &project).unwrap().changes.len(), 2, "no se ha guardado nada");
    }

    #[test]
    fn no_toca_una_fusion_a_medias_ni_un_commit_suelto() {
        let Some((temp, git, project)) = repository() else { return };
        write(&project.join("a.txt"), "a");
        let changes = git_state(Some(&git), &project).unwrap().changes;
        std::fs::write(temp.path().join(".git/MERGE_HEAD"), "x").unwrap();
        assert_eq!(git_state(Some(&git), &project).unwrap().problem.as_deref(), Some("busy"));
        assert!(checkpoint(&git, &project, &changes).is_err());
        std::fs::remove_file(temp.path().join(".git/MERGE_HEAD")).unwrap();
        run(&git, temp.path(), &["checkout", "-q", "--detach"]).unwrap();
        assert_eq!(git_state(Some(&git), &project).unwrap().problem.as_deref(), Some("detached"));
    }

    #[test]
    fn un_repositorio_que_ignora_el_proyecto_no_lo_protege() {
        let Some((temp, git, project)) = repository() else { return };
        let other = temp.path().join("Otro");
        write(&other.join("Otro.uproject"), "{}");
        write(&temp.path().join(".gitignore"), "Otro/\n");
        assert_eq!(git_state(Some(&git), &other), None);
        assert_eq!(git_state(None, &project).unwrap().problem.as_deref(), Some("noGit"));
    }

    /// Solo lee. `DBV_PROJECT=<ruta> cargo test --lib versiones_en_vivo -- --ignored --nocapture`
    #[test]
    #[ignore = "necesita un proyecto real"]
    fn versiones_en_vivo() {
        let project = std::env::var("DBV_PROJECT").unwrap();
        println!("{:#?}", status(&project, crate::ai::detect::which("git").as_deref(), uefn_config_dir().as_deref()));
    }
}
