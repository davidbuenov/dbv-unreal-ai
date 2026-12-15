// =============================================================================
// DBV Unreal AI — Lore: reconocer una caché dañada y repararla sin tocar los ficheros
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-148
//
// UEFN hace copias automáticas en una rama personal (`main-<32 hex>`) cada vez que se guarda. Si a la última le falta
// un dato en la caché local (`.lore`), falla toda versión nueva, porque se apoya en ella, y UEFN no avisa (visto en
// vivo con UEFN 44.00 el 2026-12-14). También le puede faltar a los cambios preparados (2026-12-15). Reparar es volver a la rama principal sin tocar los ficheros. Reglas:
//   · Solo con UEFN cerrado: Epic pide no usar `lore.exe` con el proyecto abierto.
//   · Siempre sin conexión: no sube, no descarga y no necesita la sesión de Epic.
//   · Antes se copia `.lore`. Si algo falla, se deja como estaba.
//   · Se comprueba con un guardado simulado (`commit --dry-run`) y que ningún fichero del proyecto ha cambiado.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::Serialize;

use super::mcp_client::DEFAULT_TIMEOUT;
use super::uefn::discovery as uefn;
use super::versioning::run_program;
use super::{io_error, UnrealError};

const OFFLINE: [&str; 3] = ["--offline", "--non-interactive", "--no-pager"];
/// Copias de `.lore` que se guardan por proyecto.
const MAX_BACKUPS: usize = 3;

/// Resultado de la reparación.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Repair {
    /// `false` si el guardado simulado ya funcionaba: no se ha cambiado nada.
    pub repaired: bool,
    /// Ficheros con cambios sin guardar como versión.
    pub pending: usize,
    /// Copia de la carpeta `.lore` anterior (vacía si no hizo falta).
    pub backup: String,
}

/// ¿Es el error de una caché de Lore dañada? Le falta un dato que ella misma tenía que tener. @spec REQ-148
pub fn is_damage(text: &str) -> bool {
    let missing = text.split("Address not found: ").skip(1).any(|rest| rest.len() >= 64 && rest.as_bytes()[..64].iter().all(u8::is_ascii_hexdigit));
    missing || text.contains("Failed to deserialize") || text.contains("Failed deserializing")
}

/// ¿El registro de UEFN dice que Lore no puede guardar este proyecto? Cuenta lo último que pasó: un error de caché, o
/// una versión creada después. `project_id` es el del `.uefnproject`. @spec REQ-148
pub fn damaged_in_log(log: &str, project_id: &str) -> bool {
    let id = project_id.replace('-', "").to_ascii_lowercase();
    if id.is_empty() {
        return false;
    }
    let (mut current, mut damaged) = (false, false);
    for line in log.lines().filter(|line| line.contains("SourceControl: ")) {
        if line.contains("Connected to '") {
            current = line.to_ascii_lowercase().contains(&id);
        } else if current && line.contains(": Revision ") && line.contains(" created for ") {
            damaged = false;
        } else if current && line.contains("SourceControl: Error:") && is_damage(line) {
            damaged = true;
        }
    }
    damaged
}

/// Marca de la última reparación: el registro de una sesión anterior a ella ya no cuenta.
fn marker(backups: &Path, project_id: &str) -> PathBuf {
    backups.join(format!("{project_id}.repaired"))
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

/// ¿Tiene este proyecto UEFN la caché de Lore dañada, según el registro de la última sesión? @spec REQ-148
pub fn damaged(uefnproject: &Path, log: &Path, backups: &Path) -> bool {
    let has_lore = uefnproject.parent().is_some_and(|dir| dir.join(".lore").is_dir());
    let Some(id) = uefn::read_uefnproject(uefnproject).ok().map(|p| p.project_id).filter(|_| has_lore) else { return false };
    let repaired_later = modified(&marker(backups, &id)).zip(modified(log)).is_some_and(|(repair, log)| repair >= log);
    // El registro puede llevar bytes que no son UTF-8 (mensajes del sistema traducidos).
    !repaired_later && std::fs::read(log).is_ok_and(|bytes| damaged_in_log(&String::from_utf8_lossy(&bytes), &id))
}

/// `lore.exe`, que viene con UEFN.
pub fn program() -> Option<PathBuf> {
    let root = PathBuf::from(uefn::find_uefn()?.root);
    let file = root.join("FortniteGame").join("Binaries").join("Win64").join("lore.exe");
    file.is_file().then_some(file)
}

/// Rama principal de la que sale una personal: `main-0342800a433acc67b9247eb0141dcf56` → `main`.
pub fn base_branch(branch: &str) -> Option<&str> {
    let (base, suffix) = branch.rsplit_once('-')?;
    (!base.is_empty() && suffix.len() == 32 && suffix.bytes().all(|b| b.is_ascii_hexdigit())).then_some(base)
}

/// Rama actual en la salida de `lore status`: «On branch main-… revision 19 -> …».
fn current_branch(status: &str) -> Option<&str> {
    status.lines().find_map(|line| line.strip_prefix("On branch ")).and_then(|rest| rest.split_once(" revision ")).map(|(name, _)| name)
}

/// Ficheros del proyecto con su tamaño y su fecha, sin la caché de Lore ni lo que genera el editor.
fn fingerprint(dir: &Path) -> HashMap<PathBuf, (u64, Option<SystemTime>)> {
    let skipped = |entry: &walkdir::DirEntry| entry.depth() == 1 && [".lore", "Saved", "Intermediate"].iter().any(|name| entry.file_name() == *name);
    walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_entry(|entry| !skipped(entry))
        .flatten()
        .filter(|entry| entry.file_type().is_file())
        .filter_map(|entry| entry.metadata().ok().map(|meta| (entry.path().to_path_buf(), (meta.len(), meta.modified().ok()))))
        .collect()
}

fn copy_dir(from: &Path, to: &Path) -> Result<(), UnrealError> {
    for entry in walkdir::WalkDir::new(from) {
        let entry = entry.map_err(|error| UnrealError::Io(error.to_string()))?;
        let target = to.join(entry.path().strip_prefix(from).unwrap_or(Path::new("")));
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&target).map_err(|error| io_error(&target, &error))?;
        } else {
            std::fs::copy(entry.path(), &target).map_err(|error| io_error(entry.path(), &error))?;
        }
    }
    Ok(())
}

/// Borra las copias más antiguas de un proyecto. Los nombres acaban en la fecha, así que el orden es el alfabético.
fn prune(backups: &Path, project_id: &str) {
    let prefix = format!("{project_id}-lore-");
    let mut own: Vec<PathBuf> = std::fs::read_dir(backups)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir() && path.file_name().is_some_and(|name| name.to_string_lossy().starts_with(&prefix)))
        .collect();
    own.sort();
    for old in own.iter().rev().skip(MAX_BACKUPS) {
        let _ = std::fs::remove_dir_all(old);
    }
}

/// `lore.exe` sobre un proyecto, siempre sin conexión.
struct Lore<'a> {
    program: &'a Path,
    dir: &'a Path,
    repository: String,
}

impl Lore<'_> {
    fn run(&self, command: &[&str], rest: &[&str]) -> Result<String, String> {
        let args = [command, &OFFLINE, &["--repository", &self.repository], rest].concat();
        run_program(self.program, self.dir, &args, "")
    }

    /// Guardado simulado: prepara los cambios, comprueba que se podrían guardar y los deja sin preparar.
    /// Devuelve cuántos hay.
    fn rehearse(&self) -> Result<usize, String> {
        self.run(&["stage"], &["--scan", &self.repository])?;
        let pending = self.run(&["status"], &[])?.lines().filter(|line| is_change(line)).count();
        let result = if pending > 0 { self.run(&["commit"], &["--dry-run", "check"]).map(|_| pending) } else { Ok(0) };
        self.run(&["unstage"], &[&self.repository])?;
        result
    }
}

/// Línea de un fichero cambiado en `lore status`: una letra de estado, un espacio y la ruta.
fn is_change(line: &str) -> bool {
    let bytes = line.as_bytes();
    bytes.len() > 2 && bytes[0].is_ascii_uppercase() && bytes[1] == b' '
}

/// Vuelve a la rama principal y comprueba que se puede guardar. No toca ningún fichero del proyecto.
fn back_to_base(lore: &Lore) -> Result<usize, String> {
    // Si lo dañado son los cambios preparados, `status` falla, pero antes ya ha escrito la rama.
    let status = lore.run(&["status"], &[]).unwrap_or_else(|error| error);
    let base = match current_branch(&status) {
        Some(branch) => base_branch(branch).ok_or("notPersonal")?.to_string(),
        None => return Err(status),
    };
    // `--bare`: solo cambia en qué revisión se apoya, sin modificar ficheros. `--force`: descarta los cambios
    // preparados sin leerlos; `unstage` y el cambio normal los leen, y no acaban si les falta un dato.
    lore.run(&["branch", "switch"], &["--bare", "--local", "--force", &base])?;
    lore.rehearse()
}

/// Repara la caché de Lore del proyecto. `stamp` son los segundos Unix de ahora. UEFN tiene que estar cerrado: lo
/// comprueba quien llama. @spec REQ-148
pub fn repair(program: &Path, uefnproject: &Path, backups: &Path, stamp: u64) -> Result<Repair, UnrealError> {
    let dir = uefnproject.parent().unwrap_or(Path::new(""));
    let cache = dir.join(".lore");
    let id = uefn::read_uefnproject(uefnproject)?.project_id;
    if !cache.is_dir() || id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(UnrealError::NotFound("noLore".into()));
    }
    let before = fingerprint(dir);
    let backup = backups.join(format!("{id}-lore-{stamp}"));
    copy_dir(&cache, &backup)?;
    let lore = Lore { program, dir, repository: dir.to_string_lossy().replace('\\', "/") };

    let (repaired, outcome) = match lore.rehearse() {
        Ok(pending) => (false, Ok(pending)),
        // Otro fallo (sin permisos, `lore.exe` distinto…) no se arregla cambiando de rama.
        Err(error) if !is_damage(&error) => (false, Err(error)),
        Err(_) => (true, back_to_base(&lore)),
    };
    let outcome = outcome.and_then(|pending| if fingerprint(dir) == before { Ok(pending) } else { Err("filesChanged".to_string()) });
    let result = match outcome {
        Ok(pending) => {
            let mark = marker(backups, &id);
            std::fs::write(&mark, stamp.to_string()).map_err(|error| io_error(&mark, &error))?;
            if !repaired {
                let _ = std::fs::remove_dir_all(&backup);
            }
            Ok(Repair { repaired, pending, backup: if repaired { backup.to_string_lossy().into_owned() } else { String::new() } })
        }
        Err(error) => {
            // Como estaba: la caché de antes, entera.
            let restored = std::fs::remove_dir_all(&cache).is_ok() && copy_dir(&backup, &cache).is_ok();
            Err(UnrealError::Protocol(if restored { error } else { format!("restoreFailed:{}", backup.display()) }))
        }
    };
    prune(backups, &id);
    result
}

/// Herramientas de control de versiones de UEFN que una IA no puede usar: desconectar el proyecto o traer ficheros de
/// otra versión pisa trabajo sin guardar, y la persona tiene que decidirlo. @spec REQ-148
pub const RESERVED_TOOLS: [&str; 4] = ["SetProjectRevisionControlProvider", "SyncToRevision", "RecoverProjectFromRevisionControl", "OpenProjectFromRevisionControl"];

/// Respuesta para la IA si pide una de ellas.
pub const RESERVED_MESSAGE: &str = "this revision control action is reserved to the user: it can disconnect the project or overwrite unsaved work. Do not try it another way. If Lore fails, tell the user to open the Project view of DBV Unreal AI and use the Version control card (it can turn Lore on and repair it).";

/// ¿Es una de las reservadas? `tool` puede traer el toolset delante.
pub fn is_reserved(tool: &str) -> bool {
    let name = tool.trim().rsplit('.').next().unwrap_or("");
    RESERVED_TOOLS.iter().any(|reserved| reserved.eq_ignore_ascii_case(name))
}

/// Margen de una llamada al editor: guardar una versión la sube entera y puede tardar minutos. Con el margen normal, la
/// IA lo tomaría por un fallo y la repetiría. @spec REQ-147
pub fn call_timeout(tool: &str) -> Duration {
    let name = tool.trim().rsplit('.').next().unwrap_or("");
    if name.eq_ignore_ascii_case("CheckIn") { Duration::from_secs(900) } else { DEFAULT_TIMEOUT }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "2411e6f9-4785-39b5-2ef7-e6b549c2aa9c";
    const HASH: &str = "748358386cd5a2fa6d7c722fd7c181c489ad1062163ed350590e1557beea989a";

    fn log(lines: &[&str]) -> String {
        lines.iter().map(|line| format!("[2026.12.14-09.52.20:149][152]{line}\n")).collect()
    }

    #[test]
    fn reconoce_el_dano_en_el_registro_y_lo_olvida_si_luego_guarda() {
        let connected = "SourceControl: Connected to 'Isla' (2411e6f9478539b52ef7e6b549c2aa9c) on 'main'.";
        let error = format!("SourceControl: Error: Address not found: {HASH}-00000000000000000000000000000000");
        let saved = "SourceControl: Revision 5 created for 'Isla' on 'e726' - 1 file submitted.";
        assert!(!damaged_in_log(&log(&[connected, saved]), ID));
        assert!(damaged_in_log(&log(&[connected, saved, &error]), ID));
        assert!(damaged_in_log(&log(&[connected, &error, "SourceControl: Revision control is disabled"]), ID));
        assert!(!damaged_in_log(&log(&[connected, &error, saved]), ID));
        // El error de otro proyecto abierto en la misma sesión no cuenta.
        assert!(!damaged_in_log(&log(&["SourceControl: Connected to 'Otra' (ffff) on 'main'.", &error]), ID));
        assert!(!damaged_in_log(&log(&[connected, "SourceControl: Error: Not connected"]), ID));
        assert!(!damaged_in_log(&log(&[connected, &error]), ""));
    }

    #[test]
    fn distingue_la_rama_personal_de_la_principal() {
        let status = "Repository 2411\nOn branch main-0342800a433acc67b9247eb0141dcf56 revision 19 -> 5b4e\n";
        assert_eq!(current_branch(status).and_then(base_branch), Some("main"));
        assert_eq!(base_branch("rama-nueva-0342800a433acc67b9247eb0141dcf56"), Some("rama-nueva"));
        assert_eq!(base_branch("main"), None);
        assert_eq!(base_branch("rama-nueva"), None);
    }

    #[test]
    fn lee_la_rama_aunque_el_estado_falle_por_los_cambios_preparados() {
        // Como lo devuelve `run_program`: primero el error y después lo que ya había escrito.
        let failed = format!(
            "[Error] Address not found: {HASH}-00000000000000000000000000000000\n  at status.rs:885 - computing diff against staged state Repository 2411\nOn branch main-538394394dbf1b89cd82bca21d56fa8e revision 102 -> 8327"
        );
        assert!(is_damage(&failed));
        assert_eq!(current_branch(&failed).and_then(base_branch), Some("main"));
    }

    #[test]
    fn las_acciones_que_pisan_trabajo_son_solo_de_la_persona() {
        assert!(is_reserved("SetProjectRevisionControlProvider"));
        assert!(is_reserved("ValkyrieEditor.ValkyrieRevisionControl.SyncToRevision"));
        assert!(!is_reserved("GetRevisionControlStatus") && !is_reserved("CheckIn") && !is_reserved(""));
    }

    #[test]
    fn guardar_una_version_tiene_mas_margen_que_el_resto() {
        assert_eq!(call_timeout("ValkyrieEditor.ValkyrieRevisionControl.CheckIn").as_secs(), 900);
        assert_eq!(call_timeout("CheckIn").as_secs(), 900);
        assert_eq!(call_timeout("GetRevisionControlStatus"), DEFAULT_TIMEOUT);
    }

    #[test]
    fn tras_reparar_no_cuenta_el_registro_anterior() {
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("Isla.uefnproject");
        std::fs::write(&project, format!(r#"{{"bindings":{{"projectId":"{ID}"}}}}"#)).unwrap();
        let file = temp.path().join("editor.log");
        let text = log(&["SourceControl: Connected to 'Isla' (2411e6f9478539b52ef7e6b549c2aa9c) on 'main'.", &format!("SourceControl: Error: Address not found: {HASH}-0")]);
        std::fs::write(&file, text).unwrap();
        assert!(!damaged(&project, &file, temp.path()), "sin carpeta .lore no hay nada que reparar");
        std::fs::create_dir(temp.path().join(".lore")).unwrap();
        assert!(damaged(&project, &file, temp.path()));
        std::fs::write(marker(temp.path(), ID), "1").unwrap();
        assert!(!damaged(&project, &file, temp.path()));
    }

    #[test]
    fn guarda_solo_las_ultimas_copias_de_cada_proyecto() {
        let temp = tempfile::tempdir().unwrap();
        for stamp in 1..=5 {
            std::fs::create_dir(temp.path().join(format!("{ID}-lore-{stamp}"))).unwrap();
        }
        std::fs::create_dir(temp.path().join("otro-lore-1")).unwrap();
        prune(temp.path(), ID);
        let left = |name: &str| temp.path().join(name).is_dir();
        assert!(!left(&format!("{ID}-lore-2")) && left(&format!("{ID}-lore-3")) && left(&format!("{ID}-lore-5")) && left("otro-lore-1"));
    }

    #[test]
    fn si_falla_deja_la_cache_como_estaba_y_conserva_la_copia() {
        let temp = tempfile::tempdir().unwrap();
        let project = temp.path().join("isla").join("Isla.uefnproject");
        let data = temp.path().join("isla").join(".lore").join("packs").join("a.bin");
        std::fs::create_dir_all(data.parent().unwrap()).unwrap();
        std::fs::write(&data, "datos").unwrap();
        std::fs::write(&project, format!(r#"{{"bindings":{{"projectId":"{ID}"}}}}"#)).unwrap();
        let backups = temp.path().join("copias");
        assert!(repair(Path::new("no-existe-lore"), &project, &backups, 7).is_err());
        assert_eq!(std::fs::read_to_string(&data).unwrap(), "datos");
        assert!(backups.join(format!("{ID}-lore-7")).join("packs").join("a.bin").is_file());
        assert!(!marker(&backups, ID).exists(), "un fallo no cuenta como reparado");
    }

    /// Sobre una COPIA de un proyecto dañado: `DBV_LORE_COPY=<carpeta/Isla.uefnproject> cargo test --lib lore_en_vivo -- --ignored --nocapture`
    #[test]
    #[ignore = "necesita una copia de un proyecto con Lore"]
    fn lore_en_vivo() {
        let project = PathBuf::from(std::env::var("DBV_LORE_COPY").unwrap());
        let backups = tempfile::tempdir().unwrap();
        println!("según el registro de UEFN, dañado: {}", uefn::editor_log().is_some_and(|log| damaged(&project, &log, backups.path())));
        println!("{:?}", repair(&program().unwrap(), &project, backups.path(), 1));
        println!("{:?}", repair(&program().unwrap(), &project, backups.path(), 2));
    }
}
