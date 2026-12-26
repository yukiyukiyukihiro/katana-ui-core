#!/usr/bin/env python3
"""公開KALとKUCの式macroガードを通常のast-lint経路で回帰確認する。"""
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def check_fixture(source, path="crates/fixture.rs"):
    with tempfile.TemporaryDirectory(prefix="kal-length-regression-") as directory:
        root = Path(directory)
        for directory_name in json.loads((ROOT / "kal.json").read_text())["source_roots"]:
            (root / directory_name).mkdir()
        (root / path).parent.mkdir(parents=True, exist_ok=True)
        (root / "kal.json").write_text((ROOT / "kal.json").read_text())
        (root / path).write_text(source)
        return subprocess.run([os.getenv("KAL_BIN", "kal"), "check"], cwd=root, text=True, capture_output=True)


def check_file_boundaries():
    for path, inline in [
        ("crates/lib.rs", False), ("crates/fixture/src/lib.rs", True),
        ("crates/fixture/tests/public.rs", False), ("tests/support/mod.rs", False),
        ("storybook/src/demo.rs", False), ("examples/app/src/main.rs", False),
    ]:
        for count in (200, 201):
            body = "".join(f"const FIELD_{i}: u8 = 0;\n" for i in range(count - 3 * inline))
            source = "#[cfg(test)]\nmod tests {\n" + body + "}\n" if inline else body
            assert len(source.splitlines()) == count
            result = check_fixture(source, path)
            output = result.stdout + result.stderr
            assert (result.returncode == 0) == (count == 200), (path, output)
            assert ("file-length" in output) == (count == 201), (path, output)


def check_diagnostics():
    for rule, source in [
        ("silent-fallback", 'fn parse(v: &str) -> Option<u8> { v.parse().ok() }'),
        ("nesting-depth", "fn nested(x: bool) { if x { if x { if x { if x {} } } } }"),
    ]:
        result = check_fixture(source)
        output = result.stdout + result.stderr
        assert result.returncode != 0 and rule in output, (rule, output)


def main():
    short = check_fixture("fn small() { let _value = (); }\n")
    assert short.returncode == 0, short.stdout + short.stderr
    check_file_boundaries()
    check_diagnostics()
    prelude = "#[cfg(test)]\nmod tests;\n\n"
    for count in (70, 210, 330):
        body = "\n".join(f"    let _step_{index} = ();" for index in range(count))
        result = check_fixture(prelude + "fn runtime_after_external_tests() {\n" + body + "\n}\n")
        output = result.stdout + result.stderr
        assert result.returncode != 0 and "function-length" in output and "runtime_after_external_tests" in output, output
        if count > 200: assert "file-length" in output, output
    spec = importlib.util.spec_from_file_location("runtime_macro_guard", ROOT / "scripts/assert-runtime-macro-length.py")
    guard = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(guard)
    arms = "\n".join(f"        _step_{index} => ()," for index in range(70))
    hidden = "macro_rules! dispatch { ($value:expr) => {{ match $value {\n" + arms + "\n} }}; }"
    assert guard.violations(hidden, 50), "large runtime macro must fail"
    assert not guard.violations('macro_rules! label { () => { "match {" }; }', 50)
    assert not guard.violations('macro_rules! small { ($x:expr) => {{ match $x { _ => () } }}; }', 50)
    print("KAL external-test-module length and runtime-macro regressions passed")


if __name__ == "__main__":
    main()
