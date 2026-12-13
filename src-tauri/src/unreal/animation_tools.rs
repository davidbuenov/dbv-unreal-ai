// =============================================================================
// DBV Unreal AI — Herramientas de animaciones a partir de texto (ventana y --mcp)
// Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
// Licensed under the MIT License. See LICENSE for details.
// Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
// =============================================================================
//
// @spec REQ-133, REQ-134, REQ-135, REQ-136
//
// Las mismas cinco herramientas para la conversación de la ventana (comando `animation_tool_run`) y para los agentes
// (`--mcp`): un solo código sobre `KimodoEditor`, como `recipes::run_tool` y `fab::tools`. Llaman al toolset Python
// (`dbv_unreal_ai.animation`) con código FIJO y, para el texto del generador de Kimodo, a la herramienta de Epic.

use serde_json::{json, Value};

use super::kimodo::{self, GenerateRequest, KimodoEditor, KimodoProbe};
use crate::generation::jobs::{Hook, JobBoard};
use crate::library::{now_secs, send_plan, Library, SendPlan};

/// Nombres de las herramientas (para enrutarlas en el `--mcp` y en la ventana).
pub const TOOL_NAMES: [&str; 5] = ["unreal_generate_animation", "unreal_list_generated_animations", "unreal_export_animation", "unreal_import_animation", "unreal_retarget_animation"];
/// Las que solo leen (REQ-12).
pub const READ_ONLY: [&str; 1] = ["unreal_list_generated_animations"];

/// Respuesta a cualquier intento de generar donde no hay Kimodo, con el camino que sí funciona. La misma en la
/// ventana (`animationTools.js`, `NO_KIMODO_HERE`) y en el `--mcp`. @spec REQ-134, REQ-135, REQ-137
pub const NO_KIMODO_HERE: &str = "Not run: this editor cannot generate animations from text. Kimodo (Epic) only exists in UE 5.9, with the Kimodo and AnimGenOffline plugins enabled («Prepare with Kimodo» in the app) and the editor restarted; UE 5.8 and earlier do not have it. Do not try it with other toolsets or with Python. Tell the user the recommended way: 1) open a UE 5.9 project prepared with Kimodo and generate the animation there (ask the AI, or use Sequencer); 2) the app saves it in its Library as FBX with its metadata; 3) back in this project, import it with unreal_import_animation (the Library id from library_list) or with «Send to Unreal» in the Library tab «Animations»; if no skeleton fits, use unreal_retarget_animation.";

/// ¿Va una llamada dirigida a Kimodo o a AnimGenOffline (nombre de toolset, herramienta o código Python)? @spec REQ-134
pub fn mentions_kimodo(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("kimodo") || lower.contains("animgenoffline")
}

/// ¿Tiene el editor los dos plugins de Kimodo cargados? Lo dice la sonda; sin respuesta, no. @spec REQ-132
pub fn kimodo_mounted(editor: &mut impl KimodoEditor) -> bool {
    let probe: KimodoProbe = serde_json::from_value(editor.python(kimodo::PROBE_CODE).unwrap_or(Value::Null)).unwrap_or_default();
    kimodo::PLUGINS.iter().all(|p| probe.mounted.get(*p).copied().unwrap_or(false))
}

fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({ "name": name, "description": description, "inputSchema": { "type": "object", "properties": properties, "required": required } })
}

/// Definiciones, las mismas en la ventana y en el `--mcp`. @spec REQ-133..REQ-137
pub fn specs() -> Vec<Value> {
    vec![
        tool(
            "unreal_generate_animation",
            "Generate a skeleton animation from English text with the Kimodo plugin of Epic (UE 5.9 only, with the Kimodo and AnimGenOffline plugins). Runs in the background as a generation job (poll generation_jobs): the first use downloads about 17.5 GB and takes around 15 minutes; later ones take seconds. The result is baked to an AnimSequence in /Game/DBV/Animations and saved to the Library as FBX. Write the text in English, third person (\"a person ...\"), one action per request, and put the length in duration_s, not in the text. Afterwards play it on the actor and RECORD the viewport to review it: single screenshots after moving the Sequencer time repeat the same pose (REQ-134).",
            json!({
                "actor": { "type": "string", "description": "Label of a skeletal mesh actor in the open level (Manny, a MetaHuman...)." },
                "prompt": { "type": "string", "description": "English text sent to the model exactly as written, e.g. \"A person walks forward and waves with the right hand.\"" },
                "user_text": { "type": "string", "description": "The user's original request in their language, if different (kept in the Library metadata)." },
                "name": { "type": "string", "description": "Asset and Library name (letters, digits, underscores)." },
                "duration_s": { "type": "number", "description": "Length in seconds, 1-20 (default 5)." },
                "seed": { "type": "integer", "description": "Seed; change it to get another take of the same text." },
                "root_motion": { "type": "boolean", "description": "true (default): the travel goes into the root bone; false: in place." }
            }),
            &["actor", "prompt"],
        ),
        tool(
            "unreal_list_generated_animations",
            "List the skeleton animations generated from text with Kimodo in the open UE 5.9 project: every \"Generated Animation\" section of its Level Sequences (actor, frame range, the text sent to the model, seed, variations) and the AnimSequences in /Game/DBV/Animations (REQ-133).",
            json!({ "root": { "type": "string", "description": "Content folder to search for Level Sequences (default: /Game)." } }),
            &[],
        ),
        tool(
            "unreal_export_animation",
            "Export an AnimSequence of the open project to the DBV Unreal AI Library as FBX plus animation_metadata.json (skeleton, bones, fps, frames, root motion), so it can be imported into any UE 5.8.4 or 5.9 project (REQ-133).",
            json!({
                "asset_path": { "type": "string", "description": "AnimSequence asset path, e.g. /Game/DBV/Animations/Walk_Wave." },
                "name": { "type": "string", "description": "Optional name for the Library entry." },
                "prompt": { "type": "string", "description": "The exact English text that was sent to the model, if known." },
                "user_text": { "type": "string", "description": "The user's original request, in their language, if different." },
                "seed": { "type": "integer", "description": "Seed used, if known." }
            }),
            &["asset_path"],
        ),
        tool(
            "unreal_import_animation",
            "Import a Kimodo animation from the DBV Unreal AI Library (FBX + metadata) into the open UE 5.8.4 or 5.9 project, on an existing skeleton, and optionally play it on an actor. With `actor`, that character's own skeleton is used. Without `skeleton` or `actor`, the one that fits the animation's bones is chosen; if several fit, they are returned to ask the user; if none fits, retarget it (REQ-135).",
            json!({
                "id": { "type": "string", "description": "Library id of the animation (library_list)." },
                "skeleton": { "type": "string", "description": "Optional Skeleton asset path, e.g. /Game/Characters/Mannequins/Meshes/SK_Mannequin." },
                "actor": { "type": "string", "description": "Optional label of a skeletal mesh actor in the open level: the animation is imported on its skeleton and played on it." }
            }),
            &["id"],
        ),
        tool(
            "unreal_retarget_animation",
            "Retarget an AnimSequence of the open project to another character with the engine's IK Retargeter (automatic IK Rigs and retargeter per mesh pair, reused, in /Game/DBV/Animations/Retarget). Use it when unreal_import_animation finds no compatible skeleton, e.g. from Manny to a MetaHuman (REQ-136).",
            json!({
                "animation": { "type": "string", "description": "AnimSequence asset path to retarget." },
                "target": { "type": "string", "description": "Label of the target actor (a MetaHuman uses its Body) or a Skeletal Mesh asset path." },
                "source_mesh": { "type": "string", "description": "Optional Skeletal Mesh that uses the animation's skeleton (found automatically if omitted)." }
            }),
            &["animation", "target"],
        ),
    ]
}

/// Lo que necesitan las herramientas además del editor: la biblioteca y, para generar, el tablero de trabajos.
pub struct AnimationEnv {
    /// URL del MCP del editor (el trabajo de generación abre su propia sesión).
    pub url: String,
    pub library: Library,
    pub board: JobBoard,
    pub hook: Hook,
    /// `app` o `agent`.
    pub source: String,
}

/// Código fijo que llama a `dbv_unreal_ai.<module>.<function>(**payload)` con la carga en hexadecimal.
pub(crate) fn code(module: &str, function: &str, payload: &Value) -> String {
    format!("import json\nimport dbv_unreal_ai.{module} as _a\n_p = json.loads(bytes.fromhex(\"{}\").decode('utf-8'))\nresult = _a.{function}(**_p)\n", hex(payload))
}

/// Carga JSON en hexadecimal: el código Python es fijo y los datos no se pueden colar como código.
fn hex(payload: &Value) -> String {
    payload.to_string().bytes().map(|b| format!("{b:02x}")).collect()
}

fn text(args: &Value, key: &str) -> String {
    args.get(key).and_then(Value::as_str).map(str::trim).unwrap_or("").to_string()
}

fn failed(done: &Value, fallback: &str) -> String {
    done.get("error").and_then(Value::as_str).unwrap_or(fallback).to_string()
}

/// Texto, semilla y variaciones de un `KimodoPoseGenerator` (Python no lo ve: P-38 a). Sin ObjectToolset, nada.
fn generator_settings(editor: &mut impl KimodoEditor, pose_generator: &str) -> Value {
    let value = editor
        .tool("EditorToolset.ObjectToolset", "GetProperties", json!({ "instance": { "refPath": pose_generator }, "properties": ["animDescriptionOverride", "randomSeed", "numVariations"] }))
        .unwrap_or(Value::Null);
    match value {
        Value::String(raw) => serde_json::from_str(&raw).unwrap_or(Value::Null),
        other => other,
    }
}

/// Secciones generadas y animaciones de la app, con el texto de cada sección. @spec REQ-133
fn list(editor: &mut impl KimodoEditor, args: &Value) -> Result<String, String> {
    let root = Some(text(args, "root")).filter(|r| r.starts_with("/Game")).unwrap_or_else(|| "/Game".into());
    let mut found = editor.python(&code("animation", "list_generated_animations", &json!({ "root": root })))?;
    if found.get("success") != Some(&json!(true)) {
        return Err(format!("Could not list the generated animations: {}", failed(&found, "unknown error")));
    }
    let generators: Vec<String> = found["sections"].as_array().map(|all| all.iter().filter_map(|s| s.get("pose_generator").and_then(Value::as_str).map(str::to_string)).collect()).unwrap_or_default();
    for (index, generator) in generators.iter().enumerate() {
        let settings = generator_settings(editor, generator);
        found["sections"][index]["prompt"] = settings.get("animDescriptionOverride").cloned().unwrap_or(Value::Null);
        found["sections"][index]["seed"] = settings.get("randomSeed").cloned().unwrap_or(Value::Null);
        found["sections"][index]["variations"] = settings.get("numVariations").cloned().unwrap_or(Value::Null);
    }
    Ok(found.to_string())
}

/// Un `AnimSequence` a FBX + metadatos, guardado en la biblioteca. @spec REQ-133
fn export(editor: &mut impl KimodoEditor, library: &Library, args: &Value) -> Result<String, String> {
    let asset_path = text(args, "asset_path");
    if !asset_path.starts_with("/Game/") {
        return Err("`asset_path` must be an AnimSequence under /Game/ (see unreal_list_generated_animations).".into());
    }
    let name = Some(text(args, "name")).filter(|n| !n.is_empty());
    let mut extra = serde_json::Map::new();
    for key in ["prompt", "user_text", "seed"] {
        if let Some(value) = args.get(key).filter(|v| !v.is_null()) {
            extra.insert(key.into(), value.clone());
        }
    }
    if let Some(n) = &name {
        extra.insert("name".into(), json!(n));
    }
    // Nombre único: la ventana y un agente pueden exportar en el mismo segundo.
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let staging = std::env::temp_dir().join(format!("dbv_animation_export_{}_{nanos}", std::process::id()));
    let saved = editor
        .python(&code("animation", "export_animation", &json!({ "asset_path": asset_path, "out_dir": staging.to_string_lossy(), "extra": Value::Object(extra) })))
        .and_then(|done| match done.get("success") == Some(&json!(true)) {
            true => library.import_animation(&staging, name.as_deref()).map_err(|e| format!("Failed to save the animation in the Library: {e}")),
            false => Err(format!("Could not export {asset_path}: {}", failed(&done, "export failed in the editor"))),
        });
    // La carpeta temporal se borra siempre, también si falla.
    let _ = std::fs::remove_dir_all(&staging);
    let entry = saved?;
    Ok(format!(
        "Exported {asset_path} to the Library as '{}' (id: {}): FBX with {} frames at {} fps, skeleton {}, root motion {}.",
        entry.name,
        entry.id,
        entry.parameters["frames"],
        entry.parameters["fps"],
        entry.parameters["skeleton_name"].as_str().unwrap_or("?"),
        entry.parameters["root_motion"]
    ))
}

/// Una animación de la biblioteca sobre un esqueleto del proyecto y, si se pide, reproducida en un actor. Sin
/// esqueleto, lo elige la lista de huesos; si duda, devuelve los candidatos. También la usa «Enviar a Unreal». @spec REQ-135
pub fn import(editor: &mut impl KimodoEditor, library: &Library, id: &str, skeleton: &str, actor: &str) -> Result<String, String> {
    let entry = library.get(id).ok_or_else(|| format!("no library asset with id {id} (see library_list)"))?;
    let SendPlan::Animation { fbx } = send_plan(&entry) else {
        return Err(format!("{id} is not a Kimodo animation (FBX + animation_metadata.json): use library_send_to_unreal"));
    };
    let path = library.file_path(&entry.id, &fbx).map_err(|e| e.to_string())?;
    let name: String = entry.name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    let done = editor.python(&code("animation", "import_animation", &json!({ "source_file": path.to_string_lossy(), "skeleton": skeleton, "actor": actor, "asset_name": name.trim_matches('_') })))?;
    if done.get("success") != Some(&json!(true)) {
        let choose = done.get("choose").map(Value::to_string).unwrap_or_default();
        let closest = done.get("closest").map(Value::to_string).unwrap_or_default();
        return Err(format!("{} {choose} {closest}", failed(&done, "the import failed")).trim().to_string());
    }
    let animation = done["animation"].as_str().unwrap_or_default().to_string();
    let played = if actor.is_empty() {
        String::new()
    } else {
        let payload = hex(&json!({ "actor_label": actor, "animation_path": animation }));
        let play = editor.python(&format!("import json\nimport dbv_unreal_ai.editor as _e\n_p = json.loads(bytes.fromhex(\"{payload}\").decode('utf-8'))\nresult = json.loads(_e.play_animation(_p['actor_label'], _p['animation_path'], True))\n"));
        match play {
            Ok(r) if r.get("success") == Some(&json!(true)) => format!(" Playing on {actor}."),
            Ok(r) => format!(" Could not play it on {actor}: {}", failed(&r, "unknown error")),
            Err(e) => format!(" Could not play it on {actor}: {e}"),
        }
    };
    let note = done.get("note").and_then(Value::as_str).map(|n| format!(" Note: {n}.")).unwrap_or_default();
    Ok(format!("Imported {animation} on {} ({} frames, root motion {}).{note}{played}", done["skeleton"].as_str().unwrap_or("?"), done["frames"], done["root_motion"]))
}

/// Una animación del proyecto a otro personaje con el IK Retargeter. @spec REQ-136
fn retarget(editor: &mut impl KimodoEditor, args: &Value) -> Result<String, String> {
    let (animation, target) = (text(args, "animation"), text(args, "target"));
    if !animation.starts_with("/Game/") || target.is_empty() {
        return Err("`animation` (an AnimSequence under /Game/) and `target` (an actor label or a Skeletal Mesh) are required.".into());
    }
    let done = editor.python(&code("animation", "retarget", &json!({ "animation_path": animation, "target": target, "source_mesh": text(args, "source_mesh") })))?;
    if done.get("success") != Some(&json!(true)) {
        return Err(format!("Could not retarget {animation} to {target}: {}", failed(&done, "the retarget failed in the editor")));
    }
    Ok(format!(
        "Retargeted to {} on {} ({} frames) with {}. Play it on the character and record the viewport to check it.",
        done["animation"].as_str().unwrap_or("?"),
        done["skeleton"].as_str().unwrap_or("?"),
        done["frames"],
        done["retargeter"].as_str().unwrap_or("?")
    ))
}

/// Comprueba en el editor los plugins y el token (sin su valor) y lanza la generación en segundo plano. @spec REQ-134, REQ-132
fn generate(editor: &mut impl KimodoEditor, env: &AnimationEnv, args: &Value) -> Result<String, String> {
    let (actor, prompt) = (text(args, "actor"), text(args, "prompt"));
    if actor.is_empty() || prompt.is_empty() {
        return Err("`actor` (a skeletal mesh actor of the level) and `prompt` (English text) are required.".into());
    }
    let probe: KimodoProbe = serde_json::from_value(editor.python(kimodo::PROBE_CODE).unwrap_or(Value::Null)).unwrap_or_default();
    if !kimodo::PLUGINS.iter().all(|p| probe.mounted.get(*p).copied().unwrap_or(false)) {
        return Err(NO_KIMODO_HERE.into());
    }
    if !probe.token_present {
        return Err("Kimodo has no Hugging Face token: follow «How to set up Kimodo» in the app (request access to meta-llama/Meta-Llama-3-8B-Instruct, create a Read token, paste it in Editor Preferences → Plugins → Kimodo). Never ask the user to paste the token in the chat.".into());
    }
    let name: String = Some(text(args, "name")).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Kimodo_{}", now_secs())).chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
    let request = GenerateRequest {
        actor: actor.clone(),
        prompt,
        user_text: Some(text(args, "user_text")).filter(|t| !t.is_empty()),
        name,
        duration_s: args.get("duration_s").and_then(Value::as_f64).unwrap_or(5.0).clamp(1.0, 20.0),
        seed: args.get("seed").and_then(Value::as_i64).unwrap_or_else(|| i64::try_from(now_secs() % 10_000).unwrap_or(7)),
        root_motion: args.get("root_motion").and_then(Value::as_bool).unwrap_or(true),
    };
    let id = kimodo::start_job(&env.url, request, env.board.clone(), env.library.clone(), &env.source, env.hook.clone())?;
    Ok(format!(
        "Started Kimodo job {id} for {actor}. Poll generation_jobs until it is done (the first use downloads about 17.5 GB, around 15 minutes; later ones take seconds). Then play the AnimSequence on the actor and record the viewport to check it before telling the user it is good."
    ))
}

/// Ejecuta una de las [`TOOL_NAMES`]. @spec REQ-133..REQ-136
pub fn run_tool(name: &str, args: &Value, editor: &mut impl KimodoEditor, env: &AnimationEnv) -> Result<String, String> {
    match name {
        "unreal_generate_animation" => generate(editor, env, args),
        "unreal_list_generated_animations" => list(editor, args),
        "unreal_export_animation" => export(editor, &env.library, args),
        "unreal_import_animation" => import(editor, &env.library, &text(args, "id"), &text(args, "skeleton"), &text(args, "actor")),
        "unreal_retarget_animation" => retarget(editor, args),
        other => Err(format!("unknown animation tool: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El fixture que usa la eval de animación (`scripts/eval/animationEvalTasks.mjs`) es copia exacta de las
    /// definiciones. @spec REQ-137
    #[test]
    fn las_definiciones_coinciden_con_el_fixture_de_la_eval() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/animation/tool_specs.json");
        let current = serde_json::to_string_pretty(&specs()).unwrap() + "\n";
        if std::env::var("UPDATE_FIXTURES").is_ok() {
            std::fs::create_dir_all(std::path::Path::new(path).parent().unwrap()).unwrap();
            std::fs::write(path, &current).unwrap();
        }
        let saved = std::fs::read_to_string(path).unwrap_or_default().replace("\r\n", "\n");
        assert_eq!(saved, current, "regenera tests/fixtures/animation/tool_specs.json con UPDATE_FIXTURES=1");
    }

    /// Las definiciones son las cinco, con los obligatorios de cada una. @spec REQ-137
    #[test]
    fn publica_las_cinco_herramientas() {
        let names: Vec<String> = specs().iter().filter_map(|s| s["name"].as_str().map(str::to_string)).collect();
        assert_eq!(names, TOOL_NAMES);
        let generate = specs().into_iter().find(|s| s["name"] == "unreal_generate_animation").unwrap();
        assert_eq!(generate["inputSchema"]["required"], json!(["actor", "prompt"]));
        assert!(generate["description"].as_str().unwrap().contains("RECORD the viewport"));
    }
}
