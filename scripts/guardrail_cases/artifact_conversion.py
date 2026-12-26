from pathlib import Path
import tempfile
import unittest

from kuc_guardrails import KucGuardrails
from .fixtures import write_text


class ArtifactConversionTest(unittest.TestCase):
    def test_shared_conversion_cannot_take_over_compositing(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write_text(root / "crates/katana-ui-core/src/egui/artifact_compositor.rs",
                       "pub struct ArtifactCompositor; impl ArtifactCompositor { pub fn compose() {} }"
                       " mod artifact_compositor_types; mod artifact_compositor_paint;")
            visual = root / "crates/katana-ui-core-storybook/src/visual"
            for target in ("artifact_io.rs", "managed_files.rs"):
                file = visual / target
                write_text(file, "fn convert() {}")
                self.assertEqual([], KucGuardrails(root).artifact_compositor_boundary_failures())
                for code in ("fn source_over() {}", "egui::Context", "ArtifactCompositor::compose()"):
                    write_text(file, code)
                    errors = KucGuardrails(root).artifact_compositor_boundary_failures()
                    self.assertTrue(any(target in error for error in errors), errors)
                write_text(file, "fn convert() {}")
