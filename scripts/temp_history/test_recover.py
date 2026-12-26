import os
from pathlib import Path
import tempfile
import unittest

from recover import classify, erase


@unittest.skipUnless(os.name == "posix", "旧形式の回収は POSIX 専用")
class Recovery(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.parent = Path(temp.name)
        self.path = self.parent / "kuc-variable-motion-file-png-writer-234-1"
        self.path.mkdir()
        self.outside = self.parent / "other"
        self.outside.write_bytes(b"keep")

    def row(self):
        return classify(self.parent, set(), set())[self.path.name]

    def test_preview_idle_recovery_and_second_scan(self):
        (self.path / "frame-000.png").write_bytes(b"\x89PNG\r\n\x1a\n")
        row = self.row()
        self.assertEqual(row["reason"], "candidate")
        self.assertTrue((self.path / "frame-000.png").exists())
        erase(self.path, row["entries"])
        self.assertEqual(classify(self.parent, set(), set()), {})

    def test_links_do_not_change_targets(self):
        (self.path / "output").symlink_to(self.outside)
        (self.path / "source").symlink_to(self.parent / "missing")
        erase(self.path, self.row()["entries"])
        self.assertEqual(self.outside.read_bytes(), b"keep")
        self.path.symlink_to(self.parent)
        self.assertEqual(self.row()["reason"], "not a real directory")

    def test_active_foreign_and_hardlinked_files_are_retained(self):
        for used, pids in [({self.path.name}, set()), (set(), {234})]:
            self.assertEqual(classify(self.parent, used, pids)[self.path.name]["reason"], "active")
        (self.path / "frame-000.png").hardlink_to(self.outside)
        self.assertEqual(self.row()["reason"], "hard link")
        (self.path / "proof.txt").write_text("keep")
        self.assertEqual(self.row()["reason"], "unrecognized content")
        extra = self.parent / "kuc-variable-motion-not-a-test-234-1"
        extra.mkdir()
        self.assertEqual(classify(self.parent, set(), set())[extra.name]["reason"], "unknown origin")

    def test_unknown_format_is_preserved(self):
        frame = self.path / "frame-000.png"
        frame.write_bytes(b"user evidence")
        self.assertEqual(self.row()["reason"], "unconfirmed file format")
        self.assertEqual(frame.read_bytes(), b"user evidence")

    def test_replacement_after_preview(self):
        row = self.row()
        self.path.rename(self.parent / "old")
        self.path.mkdir()
        with self.assertRaisesRegex(ValueError, "identity changed"):
            erase(self.path, row["entries"])
        self.assertTrue(self.path.exists())


if __name__ == "__main__":
    unittest.main()
