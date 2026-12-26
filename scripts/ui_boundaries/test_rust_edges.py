"""禁止方向をファイル配置やシンボルの綴りで隠せないことを確認する。"""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from rust_ast import syntax_parser
from rust_reference_check import scan


class Directions(unittest.TestCase):
    def check(self, text, feature="all-features"):
        with TemporaryDirectory() as path:
            root = Path(path)
            (root / "src").mkdir()
            (root / "src/lib.rs").write_text(text)
            return scan(root, feature)[:2]

    def test_parse_cache_is_keyed_by_content_not_path_or_configuration(self):
        parse = syntax_parser()
        with TemporaryDirectory() as path:
            root = Path(path)
            (root / "src").mkdir()
            lib = root / "src/lib.rs"
            lib.write_text('#[cfg(feature = "egui")] mod model { type Item = egui::Id; }')
            self.assertEqual(scan(root, "none", parse_source=parse)[:2], ([], []))
            self.assertEqual(len(scan(root, "egui", parse_source=parse)[0]), 1)
            self.assertEqual(parse.cache_info().hits, 1)
            lib.write_text("mod model { type Item = u32; }")
            self.assertEqual(scan(root, "egui", parse_source=parse)[:2], ([], []))
            self.assertEqual(parse.cache_info().misses, 2)

    def test_nested_import_and_reexport(self):
        code = """
mod egui {
    pub mod text_command_surface { pub struct Parent; }
    pub mod bridge { pub use super::text_command_surface::{Parent as Recorder}; }
    mod diagnostics_list { use crate::egui::bridge::{Recorder as Alias}; }
}
"""
        forbidden, missing = self.check(code)
        self.assertEqual(missing, [])
        self.assertTrue(any("text_command_surface::Parent" in f.target for f in forbidden))

    def test_frame_cannot_see_a_root_and_model_cannot_see_egui(self):
        code = """
mod egui {
    mod text_command_surface { pub struct Root; }
    mod accesskit_frame { type Forbidden = super::text_command_surface::Root; }
}
mod molecule { struct Test { field: egui::Id } }
"""
        forbidden, _ = self.check(code)
        self.assertEqual(len(forbidden), 2, forbidden)

    def test_shared_recording_is_allowed(self):
        code = """
mod egui {
    mod accesskit_frame { pub fn record() {} }
    mod diagnostics_list { fn log() { super::accesskit_frame::record(); } }
}
"""
        self.assertEqual(self.check(code), ([], []))

    def test_cfg_nested_and_conditional_test(self):
        body = 'mod molecule { type Wrong = egui::Id; }'
        self.assertTrue(self.check('#[cfg(any(feature="egui", test))]' + body, "egui")[0])
        self.assertFalse(self.check('#[cfg(all(not(feature="egui"), test))]' + body)[0])
        self.assertTrue(self.check('#[cfg_attr(test, cfg(test))]' + body)[0])
        self.assertTrue(self.check('include!("missing.rs");')[1])

    def test_self_alias_does_not_grow_indefinitely(self):
        from rust_references import expand
        self.assertEqual(expand({("a",): ("a", "b")}, ("a",)), ("a", "b"))

    def test_raster_gui_and_method_call_are_forbidden(self):
        for code in ("mod svg_raster { type X = egui::Id; }",
                     "mod layout { use eframe::App; }",
                     "mod stage_output { fn write() { batch.dispatch_once(port); } }"):
            forbidden, _ = self.check(code)
            self.assertEqual(len(forbidden), 1, code)

    def test_data_and_shared_inputs_cannot_call_their_owners(self):
        from itertools import product
        owners = ("issuer", "stage_output", "execution", "execution_frame", "stage_interactions")
        for leaf, module in product(("types", "encoding", "stage_input", "evidence"), owners):
            forbidden, unresolved = self.check(f"""
mod consumer_artifact_plan {{
    mod {module} {{ pub struct Owner; }}
    mod {leaf} {{ use super::{module}::Owner; }}
}}
""")
            self.assertFalse(unresolved)
            self.assertEqual(len(forbidden), 1, (leaf, module))
        forbidden, _ = self.check("""
mod consumer_artifact_plan { mod stage_interactions {
    fn render_stage() {}
    mod frame_actions { fn apply() { super::render_stage(); } }
} }
""")
        self.assertEqual(len(forbidden), 1)
        forbidden, _ = self.check("""
mod consumer_artifact_plan { pub struct Plan; }
mod unicode_evidence { mod font_source { use crate::consumer_artifact_plan::Plan; } }
""")
        self.assertEqual(len(forbidden), 1)

    def test_plan_visibility_does_not_hide_an_actual_cycle(self):
        source = """
mod consumer_artifact_plan {
    pub struct Parent;
    use self::inner::run;
    mod inner { pub(in crate::consumer_artifact_plan) fn run() {} }
}
"""
        self.assertEqual(self.check(source), ([], []))
        cyclic = source.replace("fn run()", "fn run(_: &super::Parent)")
        forbidden, _ = self.check(cyclic)
        self.assertTrue(any("dependency cycle" in item.reason for item in forbidden))

    def test_binary_is_selected_by_required_features(self):
        with TemporaryDirectory() as path:
            root = Path(path)
            (root / "src").mkdir()
            (root / "Cargo.toml").write_text(
                '[[bin]]\npath="src/check.rs"\nrequired-features=["egui"]\n')
            (root / "src/lib.rs").write_text("")
            (root / "src/check.rs").write_text("mod molecule { type X = egui::Id; }")
            self.assertFalse(scan(root, "none")[0])
            self.assertTrue(scan(root, "egui")[0])

    def test_product_raster_reference_is_not_a_test(self):
        forbidden, _ = self.check("""
mod raster_host { pub struct Canvas; }
mod text_raster { use crate::raster_host::Canvas; }
""", "raster-host")
        self.assertEqual(len(forbidden), 1)


if __name__ == "__main__":
    unittest.main()
