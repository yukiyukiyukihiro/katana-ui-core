#!/usr/bin/env python3
"""#256/#257 の正負例を固定する自己検査。"""
from __future__ import annotations

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).parent


def load(name: str):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    assert spec.loader
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


CARGO = load("cargo_boundary_check")
RUST = load("rust_reference_check")


def metadata() -> dict:
    core = {
        "name": "katana-ui-core", "publish": None,
        "features": {name: sorted(edges) for name, edges in CARGO.EDGES.items()},
        "version": "0.9.0", "id": "katana-ui-core",
        "dependencies": [
            {"name": name, "kind": None, "optional": False, "source": "registry+https://example.invalid"}
            for name in CARGO.NORMAL_CORE_DEPS
        ] + [
            {"name": name, "kind": None, "optional": True, "target": "cfg(windows)" if name == "windows-sys" else None,
             "source": "registry+https://example.invalid"}
            for name in CARGO.OPTIONAL_CORE_DEPS
        ],
    }
    return {"workspace_members": sorted(CARGO.EXPECTED_MEMBERS), "packages": [core] + [
        {"name": name, "id": name, "publish": [], "features": {},
         "dependencies": [{"name": "katana-ui-core", "req": "^0.9.0", "path": "/core"}]}
        for name in sorted(CARGO.EXPECTED_MEMBERS - {"katana-ui-core"})
    ]}


class CargoBoundaryTest(unittest.TestCase):
    def test_positive_metadata(self) -> None:
        self.assertEqual(CARGO.metadata_errors(metadata()), [])

    def test_rejects_second_publishable_package_and_gui_dependency(self) -> None:
        bad = metadata()
        bad["packages"][1]["publish"] = None
        bad["packages"][0]["dependencies"].append(
            {"name": "eframe", "kind": None, "optional": False, "source": "registry+https://example.invalid"}
        )
        errors = CARGO.metadata_errors(bad)
        self.assertTrue(any("publishable" in error for error in errors))
        self.assertTrue(any("GUI runtime" in error for error in errors))

    def test_rejects_gui_runtime_in_raster_tree(self) -> None:
        tree = "0katana-ui-core v0.9.0\n1eframe v0.38.1\n"
        self.assertTrue(CARGO.tree_errors("raster-host", tree))


    def test_features_rename_private_and_target(self):
        for field, value in [
            ("rename", "eframe"),
            ("target", "cfg(unix)"),
            ("source", "git+https://example.invalid"),
        ]:
            bad = metadata()
            bad["packages"][0]["dependencies"][0][field] = value
            self.assertTrue(CARGO.metadata_errors(bad))
        bad = metadata()
        bad["packages"][0]["dependencies"].append(
            {"name": "kuc-consumer-app", "kind": "dev", "path": "/app", "source": None}
        )
        self.assertIn("dev", str(CARGO.metadata_errors(bad)))
        bad = metadata()
        bad["packages"][0]["features"]["egui"].append("dep:image")
        self.assertIn("feature=egui", str(CARGO.metadata_errors(bad)))
        self.assertTrue(CARGO.metadata_errors({}))

    def test_normal_edges_for_each_feature_on_both_targets(self):
        from cargo_features import enabled
        for feature in CARGO.TREE_FEATURES:
            for windows in (True, False):
                tree = "0katana-ui-core v0.9.0\n" + "".join(
                    f"1{name} v1.0.0\n" for name in sorted(enabled(feature, windows))
                )
                self.assertFalse(CARGO.tree_errors(feature, tree, windows))
                self.assertTrue(CARGO.tree_errors(feature, tree + "2winit v1.0.0", windows))
                self.assertTrue(CARGO.tree_errors(feature, "", windows))
                if feature == "egui":
                    self.assertTrue(CARGO.tree_errors(feature, tree + "1image v1.0.0", windows))


class RustBoundaryTest(unittest.TestCase):
    def test_positive_test_only_raster_reference(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "src").mkdir()
            (root / "src" / "lib.rs").write_text(
                "mod raster_host;\n#[cfg(test)]\n#[path=\"rasterizer_tests.rs\"]\nmod rtl;\n", encoding="utf-8"
            )
            (root / "src" / "raster_host.rs").write_text("pub struct Canvas;\n", encoding="utf-8")
            (root / "src" / "rasterizer_tests.rs").write_text(
                "use crate::raster_host::Canvas;\n", encoding="utf-8"
            )
            failures, unresolved, _ = RUST.scan(root, "raster-host")
            self.assertEqual(failures, [])
            self.assertEqual(unresolved, [])

    def test_rejects_alias_and_unresolved_reference(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "src" / "diagnostics_list").mkdir(parents=True)
            (root / "src" / "lib.rs").write_text("mod diagnostics_list;\nmod egui;\n", encoding="utf-8")
            (root / "src" / "diagnostics_list.rs").write_text(
                "#[path=\"diagnostics_list/accessibility.rs\"]\nmod accessibility;\n", encoding="utf-8"
            )
            (root / "src" / "egui.rs").write_text("pub mod text_command_surface;\n", encoding="utf-8")
            (root / "src" / "egui").mkdir()
            (root / "src" / "egui" / "text_command_surface.rs").write_text(
                "pub mod accesskit_evidence;\n", encoding="utf-8"
            )
            (root / "src" / "egui" / "text_command_surface").mkdir()
            (root / "src" / "egui" / "text_command_surface" / "accesskit_evidence.rs").write_text(
                "pub struct Allowed;\n", encoding="utf-8"
            )
            source = "use crate::egui::text_command_surface::accesskit_evidence as Evidence;\nEvidence::record();\nuse crate::missing::Thing;\n"
            path = root / "src" / "diagnostics_list" / "accessibility.rs"
            path.write_text(source, encoding="utf-8")
            failures, unresolved, _ = RUST.scan(root)
            self.assertTrue(any("text_command_surface" in f.target for f in failures))
            self.assertTrue(any("missing" in f.symbol for f in unresolved))

    def test_cfg_test_scope_and_comments_do_not_hide_product_edge(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            directory = root / "src" / "diagnostics_list"
            directory.mkdir(parents=True)
            (root / "src" / "lib.rs").write_text("mod diagnostics_list;\nmod egui;\n", encoding="utf-8")
            (root / "src" / "diagnostics_list.rs").write_text(
                "#[path=\"diagnostics_list/accessibility.rs\"]\nmod accessibility;\n", encoding="utf-8"
            )
            (root / "src" / "egui.rs").write_text("pub mod text_command_surface;\n", encoding="utf-8")
            (root / "src" / "egui" ).mkdir()
            (root / "src" / "egui" / "text_command_surface.rs").write_text(
                "pub mod accesskit_evidence;\n", encoding="utf-8"
            )
            (root / "src" / "egui" / "text_command_surface").mkdir()
            (root / "src" / "egui" / "text_command_surface" / "accesskit_evidence.rs").write_text(
                "pub struct Allowed;\n", encoding="utf-8"
            )
            source = (
                "use crate::egui::text_command_surface::accesskit_evidence::Bad;\n"
                "// crate::egui::text_command_surface::accesskit_evidence::Comment\n"
                'const TEXT: &str = "crate::egui::text_command_surface::accesskit_evidence::String";\n'
                "#[cfg_attr(feature=\"egui\", cfg(test))]\nmod tests {\n"
                "use crate::egui::text_command_surface::accesskit_evidence::Allowed;\n}\n"
            )
            (directory / "accessibility.rs").write_text(source, encoding="utf-8")
            failures, unresolved, _ = RUST.scan(root)
            self.assertEqual(len(failures), 1)
            self.assertEqual(failures[0].line, 1)
            self.assertEqual(failures[0].scope, "product")
            self.assertEqual(unresolved, [])

    def test_stage_output_cannot_reference_execution(self) -> None:
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "src").mkdir()
            (root / "src" / "lib.rs").write_text("mod stage_output;\nmod execution;\n", encoding="utf-8")
            (root / "src" / "execution.rs").write_text("pub fn run() {}\n", encoding="utf-8")
            (root / "src" / "stage_output.rs").write_text("use crate::execution::run;\n", encoding="utf-8")
            failures, unresolved, _ = RUST.scan(root)
            self.assertTrue(any(f.target == "execution::run" for f in failures))
            self.assertEqual(unresolved, [])


if __name__ == "__main__":
    raise SystemExit(unittest.main())
