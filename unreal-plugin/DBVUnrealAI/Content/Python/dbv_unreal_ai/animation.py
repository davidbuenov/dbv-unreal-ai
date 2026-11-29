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

import os
from pathlib import Path
from typing import Any

import unreal

#: Plugins de Epic que hacen falta para generar.
KIMODO_PLUGINS = ("Kimodo", "AnimGenOffline")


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
