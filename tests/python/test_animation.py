# =============================================================================
# DBV Unreal AI — Tests de las animaciones a partir de texto (Kimodo de Epic)
# Copyright (c) 2026 David Bueno Vallejo and David Bueno Carmona
# Licensed under the MIT License. See LICENSE for details.
# Built with dbv-specs-ops · https://github.com/davidbuenov/dbv-specs-ops
# =============================================================================
"""@spec REQ-132, REQ-133, REQ-134, REQ-135, REQ-136"""

from __future__ import annotations

import importlib
import json
import os
import sys
import tempfile
import types
import unittest
from pathlib import Path
from typing import Any
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "unreal-plugin" / "DBVUnrealAI" / "Content" / "Python"))

SECRET = "hf_SECRETO1234567890abcdef"


def fake_unreal(mounted: dict[str, bool], token: str = "") -> types.ModuleType:
    """Lo justo de `unreal` para la sonda: plugins montados, ajustes de Kimodo y versión del motor."""
    mod = types.ModuleType("unreal")

    class PluginBlueprintLibrary:
        @staticmethod
        def is_plugin_mounted(name: str) -> bool:
            return mounted.get(name, False)

    class KimodoSettings:
        pass

    class _Settings:
        @staticmethod
        def get_editor_property(name: str) -> Any:
            assert name == "hugging_face_token"
            return token

    class SystemLibrary:
        @staticmethod
        def get_engine_version() -> str:
            return "5.9.0-60738873+++UE5+Release-5.9"

    mod.PluginBlueprintLibrary = PluginBlueprintLibrary
    mod.KimodoSettings = KimodoSettings
    mod.SystemLibrary = SystemLibrary
    mod.get_default_object = lambda cls: _Settings()
    return mod


def load_animation(unreal_mod: types.ModuleType) -> types.ModuleType:
    sys.modules["unreal"] = unreal_mod
    sys.modules.pop("dbv_unreal_ai.animation", None)
    return importlib.import_module("dbv_unreal_ai.animation")


class KimodoProbeTests(unittest.TestCase):
    """@spec REQ-132"""

    def setUp(self) -> None:
        self.home = tempfile.TemporaryDirectory()
        self.env = mock.patch.dict(os.environ, {"HF_HOME": self.home.name, "HF_TOKEN": ""})
        self.env.start()

    def tearDown(self) -> None:
        self.env.stop()
        self.home.cleanup()

    def test_solo_devuelve_booleanos_sin_el_token(self) -> None:
        anim = load_animation(fake_unreal({"Kimodo": True, "AnimGenOffline": True}, token=SECRET))
        found = anim.kimodo_probe()
        self.assertEqual(found["mounted"], {"Kimodo": True, "AnimGenOffline": True})
        self.assertTrue(found["token_present"])
        self.assertEqual(found["token_sources"], ["settings"])
        self.assertNotIn(SECRET, json.dumps(found))

    def test_sin_kimodo_montado_no_lee_sus_ajustes_y_mira_la_cache(self) -> None:
        anim = load_animation(fake_unreal({"Kimodo": False, "AnimGenOffline": False}, token=SECRET))
        self.assertFalse(anim.kimodo_probe()["token_present"])
        Path(self.home.name, "token").write_text(SECRET, encoding="utf-8")
        found = anim.kimodo_probe()
        self.assertEqual((found["token_present"], found["token_sources"]), (True, ["cache"]))

    def test_token_en_la_variable_de_entorno(self) -> None:
        anim = load_animation(fake_unreal({"Kimodo": True, "AnimGenOffline": True}))
        with mock.patch.dict(os.environ, {"HF_TOKEN": SECRET}):
            found = anim.kimodo_probe()
        self.assertEqual(found["token_sources"], ["env"])
        self.assertNotIn(SECRET, json.dumps(found))


if __name__ == "__main__":
    unittest.main()
