"""修正前のテストだけを専用の一時領域で再現し、回収前に相対パスを記録する。"""
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from verify_test_lifetime import CASES, STORY, binary, run

BASE = "04461aff828ded00728f8d7a5fede66c3b38b23c"


def reproduce(workspace, evidence):
    source = subprocess.check_output(["git", "archive", BASE, "crates", "examples", "Cargo.lock", "Cargo.toml"])
    with tarfile.open(fileobj=io.BytesIO(source)) as archive:
        archive.extractall(workspace, filter="data")
    if Path("Cargo.lock").read_bytes() != (workspace / "Cargo.lock").read_bytes():
        raise ValueError("baseline and candidate locks differ")
    os.chdir(workspace)
    os.environ["CARGO_TARGET_DIR"] = str(workspace / "target")
    observations = {"base": BASE, "lock": hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest()}
    for package, names in CASES.items():
        program = binary(package)
        outputs = {}
        for name in names:
            with tempfile.TemporaryDirectory(prefix="baseline-output-") as temporary:
                parent = Path(temporary)
                run(program, [name], parent)
                outputs[name] = sorted(str(p.relative_to(parent)) for p in parent.rglob("*"))
        observations[package] = outputs
        (evidence / "residual.json").write_text(json.dumps(observations, indent=2))
    if not any(paths for package in CASES for paths in observations[package].values()):
        raise ValueError("old leak was not reproduced")
    subprocess.run(["cargo", "build", "--locked", "-p", STORY, "--bin", STORY], check=True)
    for case in ("text-surface", "command-chrome"):
        output = evidence / case
        subprocess.run([workspace / "target/debug" / STORY, f"--{case}-artifact", output], check=True)
        before = {f.name: hashlib.sha256(f.read_bytes()).hexdigest() for f in output.iterdir()}
        after = {f.name: hashlib.sha256(f.read_bytes()).hexdigest() for f in
                 (evidence.parent / "encode" / case).iterdir()}
        if not before or before != after:
            raise ValueError(f"artifact bytes changed: {case}")
        print(case, len(before), "matching artifacts", flush=True)


if __name__ == "__main__":
    output = Path(sys.argv[1]).resolve()
    output.mkdir()
    original = Path.cwd()
    with tempfile.TemporaryDirectory(prefix="kuc-pre-migration-") as temp:
        try:
            reproduce(Path(temp), output)
        finally:
            os.chdir(original)
