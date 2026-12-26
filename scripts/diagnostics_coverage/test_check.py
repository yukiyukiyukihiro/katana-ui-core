import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from check import anchors, compare, validate, verify_transfer
from records import Record, records
from scope import GROUPS, PARENT, REQUIRED, SRC, TESTS, selected


class DiagnosticsCoverage(unittest.TestCase):
    def test_rename_from_parent_selects_child_and_root(self):
        self.assertEqual(selected([f"{SRC}/{PARENT}layout.rs", "archive/unused.rs"]), TESTS)
        self.assertEqual(selected(["docs/layout.md"]), ())

    def test_same_totals_different_physical_branches(self):
        source = (SRC / GROUPS).read_text()
        required = anchors(source)
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "sample.lcov"
            count = len(source.splitlines())
            other = tuple(i for i in range(1, count + 1) if i not in required)[:2]
            for misses in [other, required[-2:]]:
                lines = [f"DA:{i},{int(i not in misses)}" for i in range(1, count + 1)]
                data = [f"SF:{SRC}/{GROUPS}", "FN:13,group", "FNDA:2,group", *lines,
                        f"LF:{count}", f"LH:{count - 2}", "end_of_record"]
                path.write_text("\n".join(data))
                result = records(path)
                if misses == other:
                    validate(result, source, (GROUPS,))
                else:
                    with self.assertRaisesRegex(ValueError, "unreached offscreen"):
                        validate(result, source, (GROUPS,))
                with self.assertRaisesRegex(ValueError, "missing SF"):
                    validate(result, source, REQUIRED)

    def test_moved_lines_and_changed_functions(self):
        old = Record({1: 3, 2: 1}, {"a": 1}, {"a": 1})
        new = Record({2: 1, 3: 0}, {"b": 2}, {"b": 0})
        self.assertEqual(compare(old, new, "one\ntwo", "added\none\ntwo"), [("FN", 2), ("DA", 3)])
        self.assertEqual(compare(old, new, "one\ntwo", "added\nnew\nbody"),
                         [("changed", 2), ("changed", 3)])

    def test_relocated_projection_cannot_disappear_or_lose_a_branch(self):
        from scope import MODEL
        name = MODEL + "projection.rs"
        current = {name: Record({1: 5, 3: 1}, {"scope": 1}, {"scope": 5})}
        verify_transfer({}, current, "unused")
        with self.assertRaisesRegex(ValueError, "missing projection SF"):
            verify_transfer({}, {}, "unused")
        current[name].lines[3] = 0
        with self.assertRaisesRegex(ValueError, "new file not reached"):
            verify_transfer({}, current, "unused")

    def test_absent_receipt_is_rejected(self):
        for args, reason in [(("--tests", "0"), "no tests executed"),
                             (("--signature", "stale"), "coverage signature mismatch")]:
            result = subprocess.run([sys.executable, str(Path(__file__).with_name("check.py")),
                                     "unused.lcov", *args], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(reason, result.stderr)


if __name__ == "__main__":
    unittest.main()
