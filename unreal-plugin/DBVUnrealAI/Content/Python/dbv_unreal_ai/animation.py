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
