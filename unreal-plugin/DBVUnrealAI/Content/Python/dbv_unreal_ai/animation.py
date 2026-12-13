# =============================================================================
# DBV Unreal AI — Animaciones de esqueleto a partir de texto (Kimodo de Epic en UE 5.9)
# Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
# Licensed under the MIT License. See LICENSE for details.
# Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
# =============================================================================
"""Generar, recoger, exportar, importar y retargetear animaciones (v0.8.0, §3.27).

La generación la hacen los plugins experimentales de Epic ``Kimodo`` y ``AnimGenOffline`` (solo UE 5.9). Aquí solo se
usan funciones públicas (P-38): nada de código privado de Epic ni clics simulados. @spec REQ-132..REQ-136
"""

from __future__ import annotations

import json
import os
from pathlib import Path
from typing import Any

import unreal

#: Plugins de Epic que hacen falta para generar.
KIMODO_PLUGINS = ("Kimodo", "AnimGenOffline")
#: Carpeta de las animaciones de la app (REQ-19) y de sus secuencias de trabajo.
ANIMATIONS_FOLDER = "/Game/DBV/Animations"
#: Nombre del fichero de metadatos que acompaña al FBX en la biblioteca (como ``outfit_metadata.json``, REQ-100).
METADATA_FILE = "animation_metadata.json"
#: Modelo que genera dentro del plugin de Epic (P-38: «Loading Kimodo-SOMA-RP-v1.1»).
KIMODO_MODEL = "Kimodo-SOMA-RP-v1.1"


def _sections_of(sequence: Any) -> list[dict[str, Any]]:
    """Secciones «Generated Animation» de una Level Sequence, con el actor de su vinculación."""
    section_class = getattr(unreal, "AnimGenOfflineGeneratorSection", None)
    found: list[dict[str, Any]] = []
    for binding in sequence.get_bindings() if section_class is not None else []:
        for track in binding.get_tracks():
            for section in track.get_sections():
                if isinstance(section, section_class):
                    generator = section.get_editor_property("pose_generator")
                    found.append({
                        "sequence": sequence.get_path_name(),
                        "actor": str(binding.get_display_name()),
                        "track": track.get_path_name(),
                        "section": section.get_path_name(),
                        "pose_generator": generator.get_path_name() if generator else None,
                        "generator_class": generator.get_class().get_name() if generator else None,
                        "start_frame": section.get_start_frame(),
                        "end_frame": section.get_end_frame(),
                    })
    return found


def list_generated_animations(root: str = "/Game") -> dict[str, Any]:
    """Secciones generadas de las Level Sequences de ``root`` y ``AnimSequence`` de la app. @spec REQ-133

    El texto, la semilla y las variaciones viven en el ``KimodoPoseGenerator``, que Python no ve (P-38 a): la app los
    lee con ``EditorToolset.ObjectToolset.GetProperties`` sobre ``pose_generator``.
    """
    registry = unreal.AssetRegistryHelpers.get_asset_registry()
    sequences = [str(d.package_name) for d in registry.get_assets_by_path(root, recursive=True) if str(d.asset_class_path.asset_name) == "LevelSequence"]
    sections: list[dict[str, Any]] = []
    for path in sequences:
        sequence = unreal.load_asset(path)
        sections.extend(_sections_of(sequence) if sequence is not None else [])
    animations = [str(d.package_name) for d in registry.get_assets_by_path(ANIMATIONS_FOLDER, recursive=True) if str(d.asset_class_path.asset_name) == "AnimSequence"]
    result = {"success": True, "sections": sections, "animations": animations}
    return result


#: Operaciones asíncronas de Epic en curso, por id de trabajo. Las funciones ``*_async`` solo avanzan cuando el editor
#: hace tick, es decir, ENTRE dos llamadas de ``run_python`` (que es síncrono): se guardan aquí, con una referencia
#: fuerte para que no se recojan, y ``step`` pregunta por ellas (Architect Review del plan §22, resolución 1).
_PENDING: dict[str, dict[str, Any]] = {}


def _find_actor(label: str) -> Any:
    """Actor del nivel con esa etiqueta, o ``None``."""
    actors = unreal.get_editor_subsystem(unreal.EditorActorSubsystem).get_all_level_actors()
    return next((a for a in actors if a.get_actor_label() == label), None)


def _unique_asset_name(folder: str, base: str) -> str:
    """``base``, o ``base_2``, ``_3``… si ya existe en ``folder``."""
    candidate, n = base, 2
    while unreal.EditorAssetLibrary.does_asset_exist(f"{folder}/{candidate}"):
        candidate, n = f"{base}_{n}", n + 1
    return candidate


def _generator_section(track: Any) -> Any:
    """La sección «Generated Animation» de una pista de Animation Mixer, o ``None``."""
    section_class = getattr(unreal, "AnimGenOfflineGeneratorSection", None)
    sections = track.get_sections() if section_class is not None else []
    return next((s for s in sections if isinstance(s, section_class)), None)


def create_generation(actor_label: str, name: str, frames: int = 150) -> dict[str, Any]:
    """Crea la secuencia de trabajo y lanza la creación de la sección de Kimodo; no espera. @spec REQ-134

    Camino de P-38 (b): la pista ``MovieSceneAnimationMixerTrack`` va en la vinculación del ACTOR; en la del componente
    suelto, Epic no encuentra el actor («Cannot find actor»). La secuencia es propia de la app: no toca las del usuario.
    """
    actor = _find_actor(actor_label)
    if actor is None or actor.get_component_by_class(unreal.SkeletalMeshComponent) is None:
        return {"success": False, "error": f"no skeletal mesh actor labelled {actor_label}"}
    if getattr(unreal, "AnimGenOfflineMixerExtensions", None) is None:
        return {"success": False, "error": "the AnimGenOffline and Kimodo plugins are not loaded in this editor"}
    folder = f"{ANIMATIONS_FOLDER}/Sequences"
    if not unreal.EditorAssetLibrary.does_directory_exist(folder):
        unreal.EditorAssetLibrary.make_directory(folder)
    sequence = unreal.AssetToolsHelpers.get_asset_tools().create_asset(_unique_asset_name(folder, f"LS_{name}"), folder, unreal.LevelSequence, unreal.LevelSequenceFactoryNew())
    sequence.set_playback_start(0)
    sequence.set_playback_end(int(frames))
    track = sequence.add_possessable(actor).add_track(unreal.MovieSceneAnimationMixerTrack)
    pending = unreal.AnimGenOfflineMixerExtensions.add_generated_animation_section_async(track, 0, 0, None)
    job = f"{sequence.get_name()}-{len(_PENDING) + 1}"
    _PENDING[job] = {"kind": "section", "async": pending, "sequence": sequence.get_path_name(), "track": track.get_path_name()}
    result = {"success": True, "job": job, "sequence": sequence.get_path_name(), "track": track.get_path_name(), "actor": actor_label}
    return result


def bake_start(track_path: str, actor_label: str, name: str) -> dict[str, Any]:
    """Lanza el horneado de la pista en un ``AnimSequence`` nuevo del esqueleto del actor; no espera. @spec REQ-134

    ``bake_to_anim_sequence_async`` deja la animación EN EL SITIO: el avance va en el transform del actor (P-38 c).
    Para root motion, al acabar se llama a ``write_root_motion``.
    """
    track = unreal.load_object(None, track_path)
    actor = _find_actor(actor_label)
    component = actor.get_component_by_class(unreal.SkeletalMeshComponent) if actor is not None else None
    if track is None or component is None:
        return {"success": False, "error": f"track {track_path} or actor {actor_label} not found"}
    factory = unreal.AnimSequenceFactory()
    factory.set_editor_property("target_skeleton", component.get_skeletal_mesh_asset().get_editor_property("skeleton"))
    animation = unreal.AssetToolsHelpers.get_asset_tools().create_asset(_unique_asset_name(ANIMATIONS_FOLDER, name), ANIMATIONS_FOLDER, unreal.AnimSequence, factory)
    pending = unreal.MovieSceneAnimMixerBakeExtensions.bake_to_anim_sequence_async(track, animation, None)
    job = f"{animation.get_name()}-bake"
    _PENDING[job] = {"kind": "bake", "async": pending, "animation": animation.get_path_name()}
    result = {"success": True, "job": job, "animation": animation.get_path_name()}
    return result


def _flag(pending: Any, name: str) -> bool:
    """Lee una marca de un resultado asíncrono de Epic, sea propiedad o método.

    Visto en vivo (5.9, P-38 / S171): en ``MovieSceneAnimMixerSectionAsyncResult``, ``is_complete`` es una propiedad
    booleana e ``is_canceled`` un método.
    """
    value = getattr(pending, name, False)
    return bool(value() if callable(value) else value)


def step(job: str) -> dict[str, Any]:
    """Estado de una operación de ``create_generation`` o ``bake_start``. Al acabar, se olvida. @spec REQ-134

    Al terminar la sección, abre la secuencia en Sequencer: la generación automática de Epic solo actúa sobre
    secciones de una secuencia abierta (P-38 b).
    """
    entry = _PENDING.get(job)
    if entry is None:
        return {"success": False, "error": f"unknown job {job}"}
    pending = entry["async"]
    canceled = _flag(pending, "is_canceled")
    failure = str(getattr(pending, "error", "") or "")
    done = _flag(pending, "is_complete") or canceled
    result: dict[str, Any] = {"success": not canceled and not failure, "job": job, "kind": entry["kind"], "done": done}
    if done and not canceled and entry["kind"] == "section":
        section = _generator_section(unreal.load_object(None, entry["track"]))
        generator = section.get_editor_property("pose_generator") if section is not None else None
        unreal.LevelSequenceEditorBlueprintLibrary.open_level_sequence(unreal.load_asset(entry["sequence"]))
        result.update({"sequence": entry["sequence"], "track": entry["track"], "section": section.get_path_name() if section else None, "pose_generator": generator.get_path_name() if generator else None})
    if done and not canceled and entry["kind"] == "bake":
        unreal.EditorAssetLibrary.save_asset(entry["animation"])
        result["animation"] = entry["animation"]
    if canceled or failure:
        result["error"] = failure or "the editor canceled the operation"
    if done:
        _PENDING.pop(job, None)
    return result


def _go_to_frame(frame: int) -> None:
    """Lleva Sequencer a ``frame`` (en la cadencia de la secuencia) y evalúa la escena."""
    position = unreal.MovieSceneSequencePlaybackParams()
    position.frame = unreal.FrameTime(unreal.FrameNumber(frame))
    unreal.LevelSequenceEditorBlueprintLibrary.set_global_position(position)


def write_root_motion(sequence_path: str, actor_label: str, animation_path: str) -> dict[str, Any]:
    """Escribe en el hueso ``root`` el avance del actor en Sequencer y activa el root motion. @spec REQ-134

    El transform del actor de cada frame, relativo al primero, pasa a ``root`` con ``set_bone_track_keys`` (API
    pública; P-38: 688 cm en 150 frames). Se mueve el tiempo de Sequencer para leerlo, así que antes se guarda la
    secuencia abierta y su tiempo, y al acabar se restauran (Architect Review, resolución 3).
    """
    editor = unreal.LevelSequenceEditorBlueprintLibrary
    sequence = unreal.load_asset(sequence_path)
    actor = _find_actor(actor_label)
    animation = unreal.load_asset(animation_path)
    if sequence is None or actor is None or not isinstance(animation, unreal.AnimSequence):
        return {"success": False, "error": "sequence, actor or animation not found"}
    previous = editor.get_current_level_sequence()
    previous_position = editor.get_global_position()
    if previous is None or previous.get_path_name() != sequence.get_path_name():
        editor.open_level_sequence(sequence)
    frames = int(unreal.AnimationLibrary.get_num_frames(animation))
    positions, rotations, scales = [], [], []
    try:
        _go_to_frame(0)
        inverse_start = actor.get_actor_transform().inverse()
        for frame in range(frames + 1):
            _go_to_frame(frame)
            relative = actor.get_actor_transform() * inverse_start
            positions.append(relative.translation)
            rotations.append(relative.rotation)
            scales.append(unreal.Vector(1.0, 1.0, 1.0))
        animation.get_editor_property("controller").set_bone_track_keys("root", positions, rotations, scales, True)
        animation.set_editor_property("enable_root_motion", True)
        unreal.EditorAssetLibrary.save_loaded_asset(animation)
    finally:
        # Sequencer vuelve a como lo tenía el usuario también si algo falla a mitad.
        if previous is not None and previous.get_path_name() != sequence.get_path_name():
            editor.open_level_sequence(previous)
        editor.set_global_position(previous_position)
    end = positions[-1]
    result = {"success": True, "animation": animation_path, "keys": len(positions), "end_cm": [round(end.x, 1), round(end.y, 1), round(end.z, 1)]}
    return result


def _skeleton_bones(skeleton: Any) -> set[str]:
    """Nombres de los huesos de un ``Skeleton`` (pose de referencia)."""
    pose = unreal.AnimPoseExtensions.get_reference_pose(skeleton)
    return {str(name) for name in unreal.AnimPoseExtensions.get_bone_names(pose)}


#: Huesos que un esqueleto compatible tiene que tener sí o sí.
CORE_BONES = ("root", "pelvis")
#: Proporción de huesos de la animación que puede faltar a un esqueleto compatible. El Manny de la 5.9 tiene 20
#: huesos correctivos más que el de la 5.8 (``calf_correctiveroot_l``…): importar descarta esas pistas y la animación
#: se ve igual (P-38 e, S175).
MAX_MISSING_RATIO = 0.15


def _fit_of(skeleton: Any, path: str, wanted: set[str]) -> dict[str, Any]:
    """Cuánto encaja ``skeleton`` con los huesos de una animación: si es compatible y cuáles le faltan."""
    have = _skeleton_bones(skeleton) if skeleton is not None else set()
    missing = sorted(wanted - have)
    compatible = bool(wanted) and all(b in have for b in CORE_BONES) and len(missing) <= MAX_MISSING_RATIO * len(wanted)
    return {"skeleton": path, "compatible": compatible, "missing": len(missing), "missing_sample": missing[:5]}


def skeleton_candidates(bones: list[str], root: str = "/Game") -> list[dict[str, Any]]:
    """Esqueletos del proyecto ordenados por los huesos de la animación que les faltan, con si son compatibles. @spec REQ-135"""
    registry = unreal.AssetRegistryHelpers.get_asset_registry()
    wanted = set(bones)
    found: list[dict[str, Any]] = []
    for data in registry.get_assets_by_path(root, recursive=True):
        if str(data.asset_class_path.asset_name) == "Skeleton":
            found.append(_fit_of(unreal.load_asset(str(data.package_name)), str(data.package_name), wanted))
    return sorted(found, key=lambda c: (not c["compatible"], c["missing"], c["skeleton"]))


def _skeleton_for_import(bones: list[str], skeleton: str, actor: str) -> dict[str, Any]:
    """Esqueleto sobre el que importar: el indicado, el del actor indicado o el que mejor encaje. @spec REQ-135

    Devuelve ``{"fit": ...}`` con el elegido, o un ``error`` (con ``choose`` y ``closest`` si hay que elegir).
    """
    mesh = _mesh_of(actor) if actor and not skeleton else None
    own = mesh.get_editor_property("skeleton") if mesh is not None else None
    if skeleton:
        result: dict[str, Any] = {"fit": {"skeleton": skeleton, "missing": 0, "missing_sample": []}}
    elif actor and own is None:
        result = {"error": f"no skeletal mesh actor called {actor} in the open level"}
    elif actor:
        fit = _fit_of(own, own.get_path_name(), set(bones))
        misfit = bool(bones) and not fit["compatible"]
        result = {"error": f"the skeleton of {actor} ({fit['skeleton']}) does not fit this animation: import it without `actor` and retarget it to {actor} (unreal_retarget_animation)", "closest": [fit]} if misfit else {"fit": fit}
    else:
        candidates = skeleton_candidates(bones)
        compatible = [c for c in candidates if c["compatible"]]
        best = [c for c in compatible if c["missing"] == compatible[0]["missing"]]
        reason = "several skeletons fit this animation equally: choose one" if best else "no skeleton of the project fits this animation: retarget it to your character (unreal_retarget_animation)"
        result = {"fit": best[0]} if len(best) == 1 else {"error": reason, "choose": [c["skeleton"] for c in best], "closest": candidates[:3]}
    return result


def import_animation(source_file: str, skeleton: str = "", folder_path: str = ANIMATIONS_FOLDER, asset_name: str = "", actor: str = "") -> dict[str, Any]:
    """Importa un FBX que solo trae animación sobre un esqueleto que YA existe en el proyecto. @spec REQ-135

    Con ``actor`` (la etiqueta de un personaje del nivel) y sin ``skeleton``, se usa el esqueleto de ese personaje.
    Sin ninguno de los dos, se elige con la lista de huesos de ``animation_metadata.json`` (junto al FBX): si un solo
    esqueleto los tiene todos, ese; si hay varios, se devuelven para que el usuario elija; si ninguno, se dice qué
    falta (retarget, REQ-136). El FBX no guarda ``enable_root_motion`` (P-38 e): se repone desde los metadatos.
    """
    source = Path(source_file)
    metadata_file = source.parent / METADATA_FILE
    metadata = json.loads(metadata_file.read_text(encoding="utf-8")) if metadata_file.is_file() else {}
    if not source.is_file():
        return {"success": False, "error": f"file not found: {source_file}"}
    if not folder_path.startswith("/Game/"):
        return {"success": False, "error": "folder_path must be under /Game/"}
    picked = _skeleton_for_import(list(metadata.get("bones") or []), skeleton, actor)
    if "error" in picked:
        return {"success": False, **picked}
    chosen = picked["fit"]
    target = unreal.load_asset(chosen["skeleton"])
    if not isinstance(target, unreal.Skeleton):
        return {"success": False, "error": f"not a Skeleton: {chosen['skeleton']}"}
    if not unreal.EditorAssetLibrary.does_directory_exist(folder_path):
        unreal.EditorAssetLibrary.make_directory(folder_path)
    options = unreal.FbxImportUI()
    options.set_editor_property("import_mesh", False)
    options.set_editor_property("import_as_skeletal", True)
    options.set_editor_property("import_animations", True)
    options.set_editor_property("skeleton", target)
    options.set_editor_property("mesh_type_to_import", unreal.FBXImportType.FBXIT_ANIMATION)
    name = _unique_asset_name(folder_path, asset_name.strip() or source.stem)
    task = unreal.AssetImportTask()
    task.filename = str(source)
    task.destination_path = folder_path
    task.destination_name = name
    task.automated = True
    task.save = True
    task.options = options
    unreal.AssetToolsHelpers.get_asset_tools().import_asset_tasks([task])
    animations = [p for p in (str(x) for x in task.get_editor_property("imported_object_paths")) if isinstance(unreal.load_asset(p), unreal.AnimSequence)]
    result: dict[str, Any] = {"success": bool(animations), "skeleton": target.get_path_name(), "animations": animations}
    if chosen["missing"]:
        result["note"] = f"{chosen['missing']} bones of the animation are not in this skeleton and were dropped (e.g. {', '.join(chosen['missing_sample'])})"
    if animations:
        animation = unreal.load_asset(animations[0])
        root_motion = bool(metadata.get("root_motion", False))
        animation.set_editor_property("enable_root_motion", root_motion)
        unreal.EditorAssetLibrary.save_loaded_asset(animation)
        result.update({"animation": animations[0], "frames": int(unreal.AnimationLibrary.get_num_frames(animation)), "root_motion": root_motion, "expected_frames": metadata.get("frames")})
    else:
        result["error"] = "the FBX import produced no animation"
    return result


#: IK Rig y retargeters que crea la app, reutilizados por pareja de mallas (REQ-136).
RETARGET_FOLDER = f"{ANIMATIONS_FOLDER}/Retarget"


def _mesh_of(target: str) -> Any:
    """Skeletal Mesh de ``target``: una ruta de asset o la etiqueta de un actor (en un MetaHuman, su componente ``Body``)."""
    asset = unreal.load_asset(target) if target.startswith("/") else None
    actor = None if asset is not None else _find_actor(target)
    components = actor.get_components_by_class(unreal.SkeletalMeshComponent) if actor is not None else []
    body = next((c for c in components if c.get_name() == "Body"), components[0] if components else None)
    mesh = asset if isinstance(asset, unreal.SkeletalMesh) else (body.get_skeletal_mesh_asset() if body is not None else None)
    return mesh


def _mesh_for_skeleton(skeleton: Any) -> Any:
    """El primer Skeletal Mesh del proyecto que use ``skeleton`` (la malla de vista previa no está en Python en 5.8)."""
    mesh = None
    registry = unreal.AssetRegistryHelpers.get_asset_registry()
    for data in registry.get_assets_by_path("/Game", recursive=True) if skeleton is not None else []:
        if str(data.asset_class_path.asset_name) == "SkeletalMesh":
            candidate = unreal.load_asset(str(data.package_name))
            if candidate is not None and candidate.get_editor_property("skeleton") == skeleton:
                mesh = candidate
                break
    return mesh


def _ik_rig_for(mesh: Any) -> Any:
    """IK Rig automático de una malla (definición de retarget + FBIK), creado una vez en ``RETARGET_FOLDER``. @spec REQ-136"""
    name = f"IK_{mesh.get_name()}"
    path = f"{RETARGET_FOLDER}/{name}"
    rig = unreal.load_asset(path) if unreal.EditorAssetLibrary.does_asset_exist(path) else None
    if rig is None:
        rig = unreal.IKRigDefinitionFactory.create_new_ik_rig_asset(RETARGET_FOLDER, name)
        controller = unreal.IKRigController.get_controller(rig)
        controller.set_skeletal_mesh(mesh)
        controller.apply_auto_generated_retarget_definition()
        controller.apply_auto_fbik()
        unreal.EditorAssetLibrary.save_loaded_asset(rig)
    return rig


def _retargeter_for(source_mesh: Any, target_mesh: Any) -> Any:
    """Retargeter automático de una pareja de mallas, creado una vez (P-39: ops por defecto, cadenas por nombre parecido)."""
    name = f"RTG_{source_mesh.get_name()}_to_{target_mesh.get_name()}"
    path = f"{RETARGET_FOLDER}/{name}"
    retargeter = unreal.load_asset(path) if unreal.EditorAssetLibrary.does_asset_exist(path) else None
    if retargeter is None:
        source_rig, target_rig = _ik_rig_for(source_mesh), _ik_rig_for(target_mesh)
        retargeter = unreal.AssetToolsHelpers.get_asset_tools().create_asset(name, RETARGET_FOLDER, unreal.IKRetargeter, unreal.IKRetargetFactory())
        controller = unreal.IKRetargeterController.get_controller(retargeter)
        source, target = unreal.RetargetSourceOrTarget.SOURCE, unreal.RetargetSourceOrTarget.TARGET
        controller.set_ik_rig(source, source_rig)
        controller.set_ik_rig(target, target_rig)
        controller.add_default_ops()
        controller.assign_ik_rig_to_all_ops(source, source_rig)
        controller.assign_ik_rig_to_all_ops(target, target_rig)
        controller.auto_map_chains(unreal.AutoMapChainType.FUZZY, True)
        controller.auto_align_all_bones(target)
        unreal.EditorAssetLibrary.save_loaded_asset(retargeter)
    return retargeter


def _run_retarget(animation: Any, source: Any, destination: Any, retargeter: Any) -> list[Any]:
    """Duplica ``animation`` junto a la original con el retargeter. Vacío si el motor no puede (entonces lanza)."""
    inputs = unreal.IKRetargetBatchOperationInputs()
    values = {
        "assets_to_retarget": [unreal.EditorAssetLibrary.find_asset_data(animation.get_path_name())],
        "source_mesh": source,
        "target_mesh": destination,
        "ik_retarget_asset": retargeter,
        "suffix": f"_{destination.get_name()}",
        "target_path": animation.get_path_name().rsplit("/", 1)[0],
        "include_referenced_assets": False,
        "overwrite_existing_files": True,
    }
    for name, value in values.items():
        inputs.set_editor_property(name, value)
    try:
        found = list(unreal.IKRetargetBatchOperation.run_batch_retarget(inputs) or [])
    except Exception as error:  # noqa: BLE001 — el motor lanza en vez de devolver una lista vacía
        unreal.log_warning(f"DBV: IK Retargeter: {error}")
        found = []
    return found


def retarget(animation_path: str, target: str, source_mesh: str = "") -> dict[str, Any]:
    """Lleva una animación a otro personaje con el IK Retargeter del motor (P-39), solo con API pública. @spec REQ-136

    ``target`` es la etiqueta de un actor (un MetaHuman usa su ``Body``) o un Skeletal Mesh. La malla de origen sale
    del esqueleto de la animación si no se indica. El resultado va junto al original con el sufijo ``_<malla>``.
    """
    animation = unreal.load_asset(animation_path)
    if not isinstance(animation, unreal.AnimSequence):
        return {"success": False, "error": f"not an AnimSequence: {animation_path}"}
    source = unreal.load_asset(source_mesh) if source_mesh else _mesh_for_skeleton(animation.get_editor_property("skeleton"))
    destination = _mesh_of(target)
    if source is None or destination is None:
        return {"success": False, "error": f"no skeletal mesh for the {'source skeleton' if source is None else 'target ' + target}"}
    if not unreal.EditorAssetLibrary.does_directory_exist(RETARGET_FOLDER):
        unreal.EditorAssetLibrary.make_directory(RETARGET_FOLDER)
    retargeter = _retargeter_for(source, destination)
    found = _run_retarget(animation, source, destination, retargeter)
    created = [str(d.package_name) for d in found if isinstance(unreal.load_asset(str(d.package_name)), unreal.AnimSequence)]
    result: dict[str, Any] = {"success": bool(created), "animations": created, "retargeter": retargeter.get_path_name(), "source_mesh": source.get_path_name(), "target_mesh": destination.get_path_name()}
    if created:
        retargeted = unreal.load_asset(created[0])
        retargeted.set_editor_property("enable_root_motion", bool(animation.get_editor_property("enable_root_motion")))
        unreal.EditorAssetLibrary.save_loaded_asset(retargeted)
        result.update({"animation": created[0], "frames": int(unreal.AnimationLibrary.get_num_frames(retargeted)), "skeleton": retargeted.get_editor_property("skeleton").get_path_name()})
    else:
        result["error"] = "the IK Retargeter produced no animation: the engine could not map this character automatically"
    return result


def describe_animation(animation: Any) -> dict[str, Any]:
    """Lo que hace falta para volver a importar una animación en otro proyecto o motor. @spec REQ-133, REQ-135"""
    library = unreal.AnimationLibrary
    skeleton = animation.get_editor_property("skeleton")
    frames = int(library.get_num_frames(animation))
    length = float(animation.get_play_length())
    result = {
        "asset": animation.get_path_name(),
        "skeleton": skeleton.get_path_name() if skeleton else None,
        "skeleton_name": skeleton.get_name() if skeleton else None,
        "bones": [str(name) for name in library.get_animation_track_names(animation)],
        "frames": frames,
        "duration_s": round(length, 4),
        "fps": round(frames / length) if length > 0 else None,
        "root_motion": bool(animation.get_editor_property("enable_root_motion")),
        "engine_version": unreal.SystemLibrary.get_engine_version(),
    }
    return result


def export_animation(asset_path: str, out_dir: str, extra: dict[str, Any] | None = None) -> dict[str, Any]:
    """Escribe ``<out_dir>/<nombre>.fbx`` y ``animation_metadata.json`` para la biblioteca. @spec REQ-133

    El FBX es lo único que una 5.8.4 puede abrir de una 5.9 (P-38 e). ``extra`` lleva lo que sabe quien generó: el
    texto tal como se envió, la semilla, la variación, las restricciones, el personaje… El FBX no guarda
    ``enable_root_motion``: va en los metadatos y la importación lo repone (REQ-135).
    """
    animation = unreal.load_asset(asset_path)
    if not isinstance(animation, unreal.AnimSequence):
        return {"success": False, "error": f"not an AnimSequence: {asset_path}"}
    folder = Path(out_dir)
    folder.mkdir(parents=True, exist_ok=True)
    fbx = folder / f"{animation.get_name()}.fbx"
    task = unreal.AssetExportTask()
    task.object = animation
    task.filename = str(fbx)
    task.automated = True
    task.prompt = False
    task.replace_identical = True
    task.exporter = unreal.AnimSequenceExporterFBX()
    exported = bool(unreal.Exporter.run_asset_export_task(task)) and fbx.is_file()
    metadata = {**describe_animation(animation), "model": KIMODO_MODEL, "fbx": fbx.name, **(extra or {})}
    if exported:
        (folder / METADATA_FILE).write_text(json.dumps(metadata, ensure_ascii=False, indent=2), encoding="utf-8")
    result = {"success": exported, "fbx": str(fbx), "metadata": metadata}
    if not exported:
        result["error"] = f"the FBX export of {asset_path} produced no file"
    return result


def _token_in_settings() -> bool:
    """Si los ajustes del plugin Kimodo tienen un token. El valor no sale de aquí: solo si está vacío."""
    settings_class = getattr(unreal, "KimodoSettings", None)
    present = False
    if settings_class is not None:
        token = unreal.get_default_object(settings_class).get_editor_property("hugging_face_token")
        present = bool(str(token or "").strip())
        del token
    return present


def _token_in_cache() -> bool:
    """Si hay un ``huggingface-cli login`` guardado (``$HF_HOME/token`` o ``~/.cache/huggingface/token``)."""
    home = os.environ.get("HF_HOME") or str(Path.home() / ".cache" / "huggingface")
    token_file = Path(home) / "token"
    return token_file.is_file() and token_file.stat().st_size > 0


def kimodo_probe() -> dict[str, Any]:
    """Estado de Kimodo visto desde el editor, sin exponer el token: solo booleanos. @spec REQ-132

    Con el editor abierto, el token que el usuario pega en *Editor Preferences* aún no está en el ``.ini`` (Epic lo
    escribe al cerrar), así que esta sonda es la que decide si hay token.
    """
    mounted = {name: bool(unreal.PluginBlueprintLibrary.is_plugin_mounted(name)) for name in KIMODO_PLUGINS}
    sources = {
        "settings": mounted["Kimodo"] and _token_in_settings(),
        "env": bool(os.environ.get("HF_TOKEN", "").strip()),
        "cache": _token_in_cache(),
    }
    result = {
        "mounted": mounted,
        "token_present": any(sources.values()),
        "token_sources": [name for name, present in sources.items() if present],
        "engine_version": unreal.SystemLibrary.get_engine_version(),
    }
    return result
