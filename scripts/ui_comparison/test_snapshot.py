"""計測中に元のビルド出力を更新しても、試行の入力が変わらないことを保証する。"""
from pathlib import Path
import tempfile
import unittest

from snapshot import binaries, copy_verified, digest


class SnapshotTest(unittest.TestCase):
    def test_copied_executables_do_not_share_the_source_file(self):
        with tempfile.TemporaryDirectory() as directory:
            source, destination = Path(directory) / "source", Path(directory) / "destination"
            destination.mkdir()
            for program in binaries(source):
                program.parent.mkdir(parents=True, exist_ok=True)
                program.write_bytes(program.name.encode())
                program.chmod(0o700)
            expected = copy_verified(source, destination)
            for program, copy in zip(binaries(source), binaries(destination), strict=True):
                program.write_bytes(b"changed")
                self.assertNotEqual(digest(program), digest(copy))
                self.assertEqual(digest(copy), expected[program.name])
                self.assertEqual(copy.stat().st_mode, program.stat().st_mode)
            with self.assertRaises(FileExistsError):
                copy_verified(source, destination)

    def test_missing_executable_stops_before_measurement(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with self.assertRaises(FileNotFoundError):
                copy_verified(root / "missing", root)


if __name__ == "__main__":
    unittest.main()
