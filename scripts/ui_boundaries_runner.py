"""Rust の解析依存を既存の Python と分離し、製品の配布には含めない。"""
import hashlib
import os
from pathlib import Path
import subprocess
import sys
import venv

HERE = Path(__file__).resolve().parent / "ui_boundaries"
REQUIREMENTS = HERE / "requirements.txt"


def run():
    digest = hashlib.sha256(REQUIREMENTS.read_bytes()).hexdigest()[:16]
    cache = Path("tmp/verification") / f"boundary-python-{sys.implementation.cache_tag}-{digest}"
    python = cache / ("Scripts/python.exe" if os.name == "nt" else "bin/python")
    if not python.exists():
        venv.EnvBuilder(with_pip=True).create(cache)
    probe = """from importlib.metadata import version
from pathlib import Path
import sys
for line in Path(sys.argv[1]).read_text().splitlines():
    if not line.strip() or line.startswith('#'):
        continue
    name, expected = line.split('==')
    if version(name) != expected:
        raise SystemExit(1)
"""
    verify = [python, "-c", probe, REQUIREMENTS]
    if subprocess.run(verify, stderr=subprocess.PIPE).returncode:
        subprocess.run([python, "-m", "pip", "install", "--only-binary=:all:",
                        "--disable-pip-version-check", "-r", REQUIREMENTS], check=True)
        subprocess.run(verify, check=True)
    for test in ("test_ui_boundaries.py", "test_rust_edges.py"):
        subprocess.run([python, HERE / test], check=True)
    configurations = ["default","none","text-raster","svg-raster","raster-host","egui","storybook-artifacts","native-ime-evidence","egui,native-ime-evidence","all-features"]
    flags = [item for feature in configurations for item in ("--feature", feature)]
    subprocess.run([python, HERE / "rust_reference_check.py",
                    "--root", "crates/katana-ui-core", "--strict", "--report", cache.parent / "rust-edges.log", *flags], check=True)


if __name__ == "__main__":
    run()
