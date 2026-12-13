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


_SAVED_MODULES: dict[str, Any] = {}


def setUpModule() -> None:
    """Guarda el `unreal` simulado de otros ficheros: `unittest discover` importa todos antes de ejecutar ninguno."""
    for name in ("unreal", "dbv_unreal_ai.animation"):
        _SAVED_MODULES[name] = sys.modules.get(name)


def tearDownModule() -> None:
    """Devuelve `sys.modules` como estaba, para que los tests de `test_editor.py` no vean este `unreal`."""
    for name, module in _SAVED_MODULES.items():
        if module is None:
            sys.modules.pop(name, None)
        else:
            sys.modules[name] = module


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


class _Vec:
    def __init__(self, x: float, y: float, z: float) -> None:
        self.x, self.y, self.z = x, y, z


class _Transform:
    """Solo traslación: basta para comprobar que la raíz es relativa al frame 0."""

    def __init__(self, y: float) -> None:
        self.translation = _Vec(0.0, y, 0.0)
        self.rotation = "quat"

    def inverse(self) -> "_Transform":
        return _Transform(-self.translation.y)

    def __mul__(self, other: "_Transform") -> "_Transform":
        return _Transform(self.translation.y + other.translation.y)


def fake_generation_unreal() -> types.ModuleType:
    """`unreal` con un actor que avanza 10 cm por frame en Sequencer y resultados asíncronos que acaban a la segunda."""
    mod = fake_library_unreal(Path("."))
    state = {"time": 0, "open": "user_sequence", "keys": None, "root_motion": False, "saved": []}

    class Async:
        def __init__(self) -> None:
            self.polls = 0
            self.error = ""

        @property
        def is_complete(self) -> bool:
            self.polls += 1
            return self.polls > 1

        def is_canceled(self) -> bool:
            return False

    class Component:
        def get_skeletal_mesh_asset(self) -> Any:
            return types.SimpleNamespace(get_editor_property=lambda n: "SK_Mannequin")

    class Actor:
        def get_actor_label(self) -> str:
            return "zz_Manny"

        def get_component_by_class(self, cls: Any) -> Any:
            return Component()

        def get_actor_transform(self) -> _Transform:
            return _Transform(100.0 + 10.0 * state["time"])

    track = types.SimpleNamespace(get_path_name=lambda: "/Game/DBV/Animations/Sequences/LS_zz.LS_zz:MovieScene_0.Track_0", get_sections=lambda: [mod.AnimGenOfflineGeneratorSection("/Game/S.S:Section_0")])
    sequence = types.SimpleNamespace(
        get_path_name=lambda: "/Game/DBV/Animations/Sequences/LS_zz.LS_zz", get_name=lambda: "LS_zz",
        set_playback_start=lambda f: None, set_playback_end=lambda f: None,
        add_possessable=lambda actor: types.SimpleNamespace(add_track=lambda cls: track))
    user_sequence = types.SimpleNamespace(get_path_name=lambda: "user_sequence")

    class Controller:
        def set_bone_track_keys(self, bone: str, positions: list, rotations: list, scales: list, transact: bool) -> None:
            state["keys"] = (bone, [p.y for p in positions], len(rotations), len(scales))

    class Anim(mod.AnimSequence):
        def get_editor_property(self, name: str) -> Any:
            return Controller() if name == "controller" else super().get_editor_property(name)

        def set_editor_property(self, name: str, value: Any) -> None:
            state["root_motion"] = value

    animation = Anim("/Game/DBV/Animations/zz_Walk.zz_Walk")

    class Editor:
        @staticmethod
        def get_current_level_sequence() -> Any:
            return {"user_sequence": user_sequence, "ours": sequence}[state["open"]]

        @staticmethod
        def get_global_position() -> Any:
            return types.SimpleNamespace(frame=state["time"])

        @staticmethod
        def set_global_position(position: Any) -> None:
            state["time"] = position.frame

        @staticmethod
        def open_level_sequence(seq: Any) -> None:
            state["open"] = "ours" if seq is sequence else "user_sequence"

    mod.state = state
    mod.Actor = Actor
    mod.SkeletalMeshComponent = object
    mod.MovieSceneAnimationMixerTrack = object
    mod.LevelSequence = object
    mod.LevelSequenceFactoryNew = lambda: None
    mod.AnimSequenceFactory = lambda: types.SimpleNamespace(set_editor_property=lambda n, v: None)
    mod.AnimGenOfflineMixerExtensions = types.SimpleNamespace(add_generated_animation_section_async=lambda *a: Async())
    mod.MovieSceneAnimMixerBakeExtensions = types.SimpleNamespace(bake_to_anim_sequence_async=lambda *a: Async())
    mod.LevelSequenceEditorBlueprintLibrary = Editor
    mod.Vector = _Vec
    mod.MovieSceneSequencePlaybackParams = types.SimpleNamespace
    mod.FrameTime = mod.FrameNumber = lambda value: value
    mod.EditorActorSubsystem = object
    mod.get_editor_subsystem = lambda cls: types.SimpleNamespace(get_all_level_actors=lambda: [Actor()])
    mod.EditorAssetLibrary = types.SimpleNamespace(does_directory_exist=lambda p: True, make_directory=lambda p: None,
                                                   does_asset_exist=lambda p: False, save_asset=lambda p: state["saved"].append(p),
                                                   save_loaded_asset=lambda a: state["saved"].append(a.get_path_name()))
    mod.AssetToolsHelpers = types.SimpleNamespace(get_asset_tools=lambda: types.SimpleNamespace(create_asset=lambda name, folder, cls, factory: sequence if name.startswith("LS_") else animation))
    mod.load_object = lambda outer, path: track
    mod.load_asset = lambda path: {"/Game/DBV/Animations/Sequences/LS_zz.LS_zz": sequence, "/Game/DBV/Animations/Sequences/LS_zz": sequence}.get(path, animation)
    mod.AnimationLibrary.get_num_frames = staticmethod(lambda anim: 4)
    return mod


class GenerationStepTests(unittest.TestCase):
    """@spec REQ-134"""

    def setUp(self) -> None:
        self.unreal = fake_generation_unreal()
        self.anim = load_animation(self.unreal)

    def test_la_seccion_acaba_entre_llamadas_y_abre_la_secuencia(self) -> None:
        created = self.anim.create_generation("zz_Manny", "zz", 150)
        self.assertTrue(created["success"])
        first = self.anim.step(created["job"])
        self.assertFalse(first["done"])
        self.assertEqual(self.unreal.state["open"], "user_sequence")
        second = self.anim.step(created["job"])
        self.assertTrue(second["done"] and second["success"])
        self.assertTrue(second["pose_generator"].endswith(".KimodoPoseGenerator_0"))
        self.assertEqual(self.unreal.state["open"], "ours")
        self.assertFalse(self.anim.step(created["job"])["success"])

    def test_sin_actor_o_sin_plugins_no_crea_nada(self) -> None:
        self.assertIn("no skeletal mesh actor", self.anim.create_generation("nadie", "zz")["error"])
        del self.unreal.AnimGenOfflineMixerExtensions
        self.assertIn("plugins are not loaded", self.anim.create_generation("zz_Manny", "zz")["error"])

    def test_el_horneado_guarda_la_animacion_al_acabar(self) -> None:
        started = self.anim.bake_start("/track", "zz_Manny", "zz_Walk")
        self.anim.step(started["job"])
        done = self.anim.step(started["job"])
        self.assertEqual((done["done"], done["animation"]), (True, "/Game/DBV/Animations/zz_Walk.zz_Walk"))
        self.assertIn("/Game/DBV/Animations/zz_Walk.zz_Walk", self.unreal.state["saved"])

    def test_root_motion_relativo_al_frame_0_y_restaura_sequencer_del_usuario(self) -> None:
        self.unreal.state["time"] = 37
        written = self.anim.write_root_motion("/Game/DBV/Animations/Sequences/LS_zz", "zz_Manny", "/Game/DBV/Animations/zz_Walk")
        bone, ys, rotations, scales = self.unreal.state["keys"]
        self.assertEqual((bone, ys, rotations, scales), ("root", [0.0, 10.0, 20.0, 30.0, 40.0], 5, 5))
        self.assertEqual((written["keys"], written["end_cm"]), (5, [0.0, 40.0, 0.0]))
        self.assertTrue(self.unreal.state["root_motion"])
        self.assertEqual((self.unreal.state["open"], self.unreal.state["time"]), ("user_sequence", 37))

    def test_si_falla_a_mitad_sequencer_vuelve_a_como_lo_tenia_el_usuario(self) -> None:
        self.unreal.state["time"] = 37
        original = self.unreal.LevelSequenceEditorBlueprintLibrary.set_global_position

        def failing(position: Any) -> None:
            original(position)
            if position.frame == 2:
                raise RuntimeError("editor ocupado")

        self.unreal.LevelSequenceEditorBlueprintLibrary.set_global_position = staticmethod(failing)
        with self.assertRaises(RuntimeError):
            self.anim.write_root_motion("/Game/DBV/Animations/Sequences/LS_zz", "zz_Manny", "/Game/DBV/Animations/zz_Walk")
        self.unreal.LevelSequenceEditorBlueprintLibrary.set_global_position = staticmethod(original)
        self.assertEqual((self.unreal.state["open"], self.unreal.state["time"]), ("user_sequence", 37))
        self.assertFalse(self.unreal.state["root_motion"], "no se activa el root motion de una animación a medias")


MANNY_58 = ["root", "pelvis", "spine_01", "hand_r", "foot_l", "foot_r", "head", "neck_01"]
CORRECTIVE = ["calf_correctiveroot_l"]


def fake_import_unreal(skeletons: dict[str, list[str]]) -> types.ModuleType:
    """`unreal` con esqueletos (nombre → huesos) y una importación FBX que crea un `AnimSequence` de 150 frames."""
    mod = fake_unreal({"Kimodo": False, "AnimGenOffline": False})

    class Skeleton:
        def __init__(self, path: str) -> None:
            self.path = path

        def get_path_name(self) -> str:
            return self.path + "." + self.path.rsplit("/", 1)[-1]

    class AnimSequence:
        def __init__(self) -> None:
            self.props: dict[str, Any] = {}

        def set_editor_property(self, name: str, value: Any) -> None:
            self.props[name] = value

    imported = AnimSequence()

    class Data:
        def __init__(self, package: str) -> None:
            self.package_name = package
            self.asset_class_path = types.SimpleNamespace(asset_name="Skeleton")

    class Options:
        def __init__(self) -> None:
            self.props: dict[str, Any] = {}

        def set_editor_property(self, name: str, value: Any) -> None:
            self.props[name] = value

    class Task:
        def get_editor_property(self, name: str) -> list[str]:
            return ["/Game/DBV/Animations/Walk.Walk"]

    objects: dict[str, Any] = {path: Skeleton(path) for path in skeletons}
    objects["/Game/DBV/Animations/Walk.Walk"] = imported
    mod.Skeleton = Skeleton
    mod.AnimSequence = AnimSequence
    mod.imported = imported
    mod.tasks = []
    mod.FbxImportUI = Options
    mod.FBXImportType = types.SimpleNamespace(FBXIT_ANIMATION="anim")
    mod.AssetImportTask = Task
    mod.AssetToolsHelpers = types.SimpleNamespace(get_asset_tools=lambda: types.SimpleNamespace(import_asset_tasks=lambda tasks: mod.tasks.extend(tasks)))
    mod.AssetRegistryHelpers = types.SimpleNamespace(get_asset_registry=lambda: types.SimpleNamespace(get_assets_by_path=lambda root, recursive=True: [Data(p) for p in skeletons]))
    mod.AnimPoseExtensions = types.SimpleNamespace(get_reference_pose=lambda skeleton: skeleton, get_bone_names=lambda pose: skeletons[pose.path])
    mod.load_asset = lambda path: objects.get(path)
    mod.EditorAssetLibrary = types.SimpleNamespace(does_directory_exist=lambda p: True, make_directory=lambda p: None, does_asset_exist=lambda p: False, save_loaded_asset=lambda a: True)
    mod.AnimationLibrary = types.SimpleNamespace(get_num_frames=lambda a: 150)
    return mod


class ImportAnimationTests(unittest.TestCase):
    """@spec REQ-135"""

    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.fbx = Path(self.tmp.name) / "Walk.fbx"
        self.fbx.write_bytes(b"FBX")
        (Path(self.tmp.name) / "animation_metadata.json").write_text(json.dumps({"bones": MANNY_58 + CORRECTIVE, "frames": 150, "root_motion": True}), encoding="utf-8")

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def test_elige_el_esqueleto_que_menos_huesos_echa_en_falta_y_repone_el_root_motion(self) -> None:
        mod = fake_import_unreal({"/Game/Characters/Mannequins/Meshes/SK_Mannequin": MANNY_58, "/Game/Other/SK_Dog": ["root", "spine"]})
        anim = load_animation(mod)
        done = anim.import_animation(str(self.fbx))
        self.assertTrue(done["success"], done)
        self.assertTrue(done["skeleton"].startswith("/Game/Characters/Mannequins/Meshes/SK_Mannequin"))
        self.assertIn("1 bones of the animation are not in this skeleton", done["note"])
        self.assertEqual((done["frames"], done["root_motion"]), (150, True))
        self.assertIs(mod.imported.props["enable_root_motion"], True)
        options = mod.tasks[0].options.props
        self.assertEqual((options["import_mesh"], options["mesh_type_to_import"]), (False, "anim"))

    def test_con_dos_esqueletos_iguales_pregunta(self) -> None:
        anim = load_animation(fake_import_unreal({"/Game/A/SK_A": MANNY_58, "/Game/B/SK_B": MANNY_58}))
        done = anim.import_animation(str(self.fbx))
        self.assertFalse(done["success"])
        self.assertEqual(sorted(done["choose"]), ["/Game/A/SK_A", "/Game/B/SK_B"])

    def test_sin_esqueleto_compatible_propone_retargetear(self) -> None:
        anim = load_animation(fake_import_unreal({"/Game/MetaHumans/metahuman_base_skel": ["root", "pelvis", "spine_01_mh"]}))
        done = anim.import_animation(str(self.fbx))
        self.assertFalse(done["success"])
        self.assertIn("retarget", done["error"])
        self.assertEqual(done["closest"][0]["compatible"], False)

    def test_con_esqueleto_indicado_no_busca(self) -> None:
        mod = fake_import_unreal({"/Game/A/SK_A": ["root"]})
        anim = load_animation(mod)
        done = anim.import_animation(str(self.fbx), skeleton="/Game/A/SK_A")
        self.assertTrue(done["success"], done)


class ImportOnActorTests(unittest.TestCase):
    """El esqueleto sale del personaje indicado, sin preguntar. @spec REQ-135"""

    setUp = ImportAnimationTests.setUp
    tearDown = ImportAnimationTests.tearDown

    def _with_actor(self, skeletons: dict[str, list[str]], own: str) -> Any:
        mod = fake_import_unreal(skeletons)
        mesh = types.SimpleNamespace(get_editor_property=lambda name: mod.load_asset(own))
        component = types.SimpleNamespace(get_name=lambda: "Body", get_skeletal_mesh_asset=lambda: mesh)
        actor = types.SimpleNamespace(get_actor_label=lambda: "Quinn", get_components_by_class=lambda cls: [component])
        mod.SkeletalMesh = mod.SkeletalMeshComponent = mod.EditorActorSubsystem = type("Unused", (), {})
        mod.get_editor_subsystem = lambda cls: types.SimpleNamespace(get_all_level_actors=lambda: [actor])
        load = mod.load_asset
        mod.load_asset = lambda path: load(path) or load(path.rsplit(".", 1)[0])
        return load_animation(mod)

    def test_con_dos_iguales_usa_el_del_actor(self) -> None:
        anim = self._with_actor({"/Game/A/SK_A": MANNY_58, "/Game/B/SK_B": MANNY_58}, "/Game/B/SK_B")
        done = anim.import_animation(str(self.fbx), actor="Quinn")
        self.assertTrue(done["success"], done)
        self.assertEqual(done["skeleton"], "/Game/B/SK_B.SK_B")
        self.assertIn("1 bones", done["note"])

    def test_si_el_esqueleto_del_actor_no_encaja_propone_retargetear(self) -> None:
        anim = self._with_actor({"/Game/A/SK_A": MANNY_58, "/Game/D/SK_Dog": ["root", "tail"]}, "/Game/D/SK_Dog")
        done = anim.import_animation(str(self.fbx), actor="Quinn")
        self.assertFalse(done["success"])
        self.assertIn("retarget it to Quinn", done["error"])

    def test_un_actor_que_no_existe_se_dice(self) -> None:
        anim = self._with_actor({"/Game/A/SK_A": MANNY_58}, "/Game/A/SK_A")
        self.assertIn("no skeletal mesh actor called Nadie", anim.import_animation(str(self.fbx), actor="Nadie")["error"])


class RetargetTests(unittest.TestCase):
    """@spec REQ-136"""

    def _unreal(self, existing: set[str]) -> types.ModuleType:
        mod = fake_unreal({})
        created: list[str] = []

        class SkeletalMesh:
            def __init__(self, name: str) -> None:
                self.name = name

            def get_name(self) -> str:
                return self.name

            def get_path_name(self) -> str:
                return f"/Game/M/{self.name}.{self.name}"

        class AnimSequence:
            def __init__(self) -> None:
                self.props = {"skeleton": "SK_Manny", "enable_root_motion": True}

            def get_editor_property(self, name: str) -> Any:
                return self.props[name] if name != "skeleton" else types.SimpleNamespace(get_path_name=lambda: "/Game/MH/metahuman_base_skel")

            def set_editor_property(self, name: str, value: Any) -> None:
                self.props[name] = value

            def get_path_name(self) -> str:
                return "/Game/DBV/Animations/Walk.Walk"

        class Inputs:
            def __init__(self) -> None:
                self.props: dict[str, Any] = {}

            def set_editor_property(self, name: str, value: Any) -> None:
                self.props[name] = value

        body = SkeletalMesh("f_med_nrw_body")
        components = [types.SimpleNamespace(get_name=lambda: "Face", get_skeletal_mesh_asset=lambda: SkeletalMesh("face")),
                      types.SimpleNamespace(get_name=lambda: "Body", get_skeletal_mesh_asset=lambda: body)]
        actor = types.SimpleNamespace(get_actor_label=lambda: "BP_Victoria", get_components_by_class=lambda cls: components)
        anim, result_anim = AnimSequence(), AnimSequence()
        assets = {"/Game/DBV/Animations/Walk": anim, "/Game/M/SKM_Manny": SkeletalMesh("SKM_Manny"), "/Game/DBV/Animations/Walk_f_med_nrw_body": result_anim}
        controller = types.SimpleNamespace(**{n: (lambda *a, **k: None) for n in ("set_skeletal_mesh", "apply_auto_generated_retarget_definition", "apply_auto_fbik", "set_ik_rig", "add_default_ops", "assign_ik_rig_to_all_ops", "auto_map_chains", "auto_align_all_bones")})
        mod.SkeletalMesh = SkeletalMesh
        mod.AnimSequence = AnimSequence
        mod.SkeletalMeshComponent = object
        mod.EditorActorSubsystem = object
        mod.get_editor_subsystem = lambda cls: types.SimpleNamespace(get_all_level_actors=lambda: [actor])
        mod.load_asset = lambda path: assets.get(path) or (types.SimpleNamespace(get_path_name=lambda: path) if path in existing else None)
        mod.EditorAssetLibrary = types.SimpleNamespace(does_asset_exist=lambda p: p in existing, does_directory_exist=lambda p: True, make_directory=lambda p: None,
                                                       save_loaded_asset=lambda a: True, find_asset_data=lambda p: p)
        mod.IKRigDefinitionFactory = types.SimpleNamespace(create_new_ik_rig_asset=lambda folder, name: created.append(name) or name)
        mod.IKRigController = types.SimpleNamespace(get_controller=lambda rig: controller)
        mod.IKRetargeterController = types.SimpleNamespace(get_controller=lambda rtg: controller)
        mod.IKRetargeter = object
        mod.IKRetargetFactory = lambda: None
        mod.RetargetSourceOrTarget = types.SimpleNamespace(SOURCE="s", TARGET="t")
        mod.AutoMapChainType = types.SimpleNamespace(FUZZY="fuzzy")
        mod.AssetToolsHelpers = types.SimpleNamespace(get_asset_tools=lambda: types.SimpleNamespace(create_asset=lambda name, *a: created.append(name) or types.SimpleNamespace(get_path_name=lambda: f"/Game/DBV/Animations/Retarget/{name}")))
        mod.IKRetargetBatchOperationInputs = Inputs
        mod.batches = []
        mod.IKRetargetBatchOperation = types.SimpleNamespace(run_batch_retarget=lambda inputs: mod.batches.append(inputs.props) or [types.SimpleNamespace(package_name="/Game/DBV/Animations/Walk_f_med_nrw_body")])
        mod.AnimationLibrary = types.SimpleNamespace(get_num_frames=lambda a: 150)
        mod.created = created
        mod.result_anim = result_anim
        return mod

    def test_crea_rigs_y_retargeter_una_vez_y_usa_el_body_del_metahuman(self) -> None:
        mod = self._unreal(existing=set())
        anim = load_animation(mod)
        done = anim.retarget("/Game/DBV/Animations/Walk", "BP_Victoria", source_mesh="/Game/M/SKM_Manny")
        self.assertTrue(done["success"], done)
        self.assertEqual(done["target_mesh"], "/Game/M/f_med_nrw_body.f_med_nrw_body")
        self.assertEqual(mod.created, ["IK_SKM_Manny", "IK_f_med_nrw_body", "RTG_SKM_Manny_to_f_med_nrw_body"])
        self.assertEqual((done["frames"], mod.result_anim.props["enable_root_motion"]), (150, True))
        batch = mod.batches[0]
        self.assertEqual((batch["suffix"], batch["target_path"], batch["include_referenced_assets"]), ("_f_med_nrw_body", "/Game/DBV/Animations", False))

    def test_reutiliza_el_retargeter_que_ya_existe(self) -> None:
        mod = self._unreal(existing={"/Game/DBV/Animations/Retarget/RTG_SKM_Manny_to_f_med_nrw_body"})
        anim = load_animation(mod)
        self.assertTrue(anim.retarget("/Game/DBV/Animations/Walk", "BP_Victoria", source_mesh="/Game/M/SKM_Manny")["success"])
        self.assertEqual(mod.created, [])

    def test_sin_personaje_destino_lo_dice(self) -> None:
        anim = load_animation(self._unreal(existing=set()))
        done = anim.retarget("/Game/DBV/Animations/Walk", "Nadie", source_mesh="/Game/M/SKM_Manny")
        self.assertFalse(done["success"])
        self.assertIn("target Nadie", done["error"])

    def test_si_el_motor_no_retargetea_lo_dice_sin_resultado_a_medias(self) -> None:
        mod = self._unreal(existing=set())
        warnings: list[str] = []

        def refuse(inputs: Any) -> list[Any]:
            raise RuntimeError("no retarget op can run")

        mod.IKRetargetBatchOperation = types.SimpleNamespace(run_batch_retarget=refuse)
        mod.log_warning = warnings.append
        done = load_animation(mod).retarget("/Game/DBV/Animations/Walk", "BP_Victoria", source_mesh="/Game/M/SKM_Manny")
        self.assertFalse(done["success"])
        self.assertEqual(done["animations"], [])
        self.assertNotIn("animation", done)
        self.assertIn("could not map this character automatically", done["error"])
        self.assertTrue(mod.result_anim.props["enable_root_motion"], "no se toca ningún asset")
        self.assertIn("no retarget op can run", warnings[0])


if __name__ == "__main__":
    unittest.main()
