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


class _Named:
    def __init__(self, path: str) -> None:
        self._path = path

    def get_path_name(self) -> str:
        return self._path

    def get_name(self) -> str:
        return self._path.rsplit("/", 1)[-1].split(".")[0]

    def get_class(self) -> "_Named":
        return _Named("KimodoPoseGenerator")


def fake_library_unreal(tmp: Path) -> types.ModuleType:
    """`unreal` con una secuencia que tiene una sección generada y un `AnimSequence` exportable."""
    mod = fake_unreal({"Kimodo": True, "AnimGenOffline": True})

    class AnimGenOfflineGeneratorSection(_Named):
        def get_editor_property(self, name: str) -> Any:
            return _Named(self._path + ".KimodoPoseGenerator_0")

        def get_start_frame(self) -> int:
            return 0

        def get_end_frame(self) -> int:
            return 150

    class Track(_Named):
        def get_sections(self) -> list[Any]:
            return [AnimGenOfflineGeneratorSection(self._path + ".AnimGenOfflineGeneratorSection_0"), _Named("other")]

    class Binding:
        def get_display_name(self) -> str:
            return "zz_Manny_Kimodo"

        def get_tracks(self) -> list[Any]:
            return [Track("/Game/DBV/Animations/Sequences/zz.zz:MovieScene_0.MovieSceneAnimationMixerTrack_0")]

    class Sequence(_Named):
        def get_bindings(self) -> list[Any]:
            return [Binding()]

    class AnimSequence(_Named):
        def get_editor_property(self, name: str) -> Any:
            return {"skeleton": _Named("/Game/Characters/Mannequins/Meshes/SK_Mannequin.SK_Mannequin"), "enable_root_motion": True}[name]

        def get_play_length(self) -> float:
            return 5.0

    class Data:
        def __init__(self, package: str, cls: str) -> None:
            self.package_name = package
            self.asset_class_path = types.SimpleNamespace(asset_name=cls)

    class Registry:
        @staticmethod
        def get_assets_by_path(root: str, recursive: bool = True) -> list[Data]:
            return [Data("/Game/DBV/Animations/Sequences/zz", "LevelSequence"), Data("/Game/DBV/Animations/zz_Walk", "AnimSequence")]

    class AnimationLibrary:
        @staticmethod
        def get_num_frames(anim: Any) -> int:
            return 150

        @staticmethod
        def get_animation_track_names(anim: Any) -> list[str]:
            return ["root", "pelvis", "hand_r"]

    class AssetExportTask:
        pass

    class Exporter:
        @staticmethod
        def run_asset_export_task(task: Any) -> bool:
            Path(task.filename).write_bytes(b"FBX fake")
            mod.exported.append(task)
            return True

    assets = {"/Game/DBV/Animations/Sequences/zz": Sequence("/Game/DBV/Animations/Sequences/zz.zz"), "/Game/DBV/Animations/zz_Walk": AnimSequence("/Game/DBV/Animations/zz_Walk.zz_Walk")}
    mod.exported = []
    mod.AnimGenOfflineGeneratorSection = AnimGenOfflineGeneratorSection
    mod.AnimSequence = AnimSequence
    mod.AssetRegistryHelpers = types.SimpleNamespace(get_asset_registry=lambda: Registry())
    mod.AnimationLibrary = AnimationLibrary
    mod.AssetExportTask = AssetExportTask
    mod.AnimSequenceExporterFBX = lambda: "fbx-exporter"
    mod.Exporter = Exporter
    mod.load_asset = lambda path: assets.get(path)
    return mod


class LibraryExportTests(unittest.TestCase):
    """@spec REQ-133"""

    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.unreal = fake_library_unreal(Path(self.tmp.name))
        self.anim = load_animation(self.unreal)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_lista_las_secciones_generadas_y_las_animaciones(self) -> None:
        found = self.anim.list_generated_animations("/Game/DBV")
        self.assertEqual(len(found["sections"]), 1)
        section = found["sections"][0]
        self.assertEqual((section["actor"], section["start_frame"], section["end_frame"]), ("zz_Manny_Kimodo", 0, 150))
        self.assertTrue(section["pose_generator"].endswith(".KimodoPoseGenerator_0"))
        self.assertEqual(found["animations"], ["/Game/DBV/Animations/zz_Walk"])

    def test_exporta_fbx_y_metadatos_con_lo_que_sabe_quien_genero(self) -> None:
        out = Path(self.tmp.name) / "lib"
        done = self.anim.export_animation("/Game/DBV/Animations/zz_Walk", str(out), {"prompt": "A person walks forward and waves.", "seed": 9})
        self.assertTrue(done["success"])
        self.assertTrue((out / "zz_Walk.fbx").is_file())
        saved = json.loads((out / self.anim.METADATA_FILE).read_text(encoding="utf-8"))
        self.assertEqual((saved["frames"], saved["fps"], saved["duration_s"], saved["root_motion"]), (150, 30, 5.0, True))
        self.assertEqual((saved["skeleton_name"], saved["bones"], saved["model"]), ("SK_Mannequin", ["root", "pelvis", "hand_r"], "Kimodo-SOMA-RP-v1.1"))
        self.assertEqual((saved["prompt"], saved["seed"], saved["fbx"]), ("A person walks forward and waves.", 9, "zz_Walk.fbx"))
        self.assertEqual(self.unreal.exported[0].exporter, "fbx-exporter")

    def test_rechaza_lo_que_no_es_una_animacion(self) -> None:
        done = self.anim.export_animation("/Game/DBV/Animations/Sequences/zz", self.tmp.name)
        self.assertFalse(done["success"])
        self.assertIn("not an AnimSequence", done["error"])


if __name__ == "__main__":
    unittest.main()
