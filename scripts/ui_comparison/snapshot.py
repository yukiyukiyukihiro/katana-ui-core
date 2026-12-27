"""Cargo のロックを保持する範囲を入力の複製と同一性の確認に限定する。"""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import time


def binaries(root):
    return root / "examples/story_comparison_encoder", root / "katana-ui-core-storybook"


def copy_verified(origin, dest):
    copied = {}
    for path, target in zip(binaries(origin), binaries(dest), strict=True):
        target.parent.mkdir(exist_ok=True)
        before = digest(path)
        with path.open("rb") as src, target.open("xb") as out:
            shutil.copyfileobj(src, out)
        shutil.copymode(path, target)
        if before != digest(target) or digest(path) != before:
            raise ValueError(f"binary changed: {path}")
        copied[path.name] = before
    return copied


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def snapshot(root):
    start = time.monotonic()
    result = subprocess.check_output([
        sys.executable, "scripts/maintenance/cargo_guard.py", "shared", "--",
        sys.executable, __file__, str(root),
    ], text=True)
    return dict(json.loads(result), preparation_seconds=time.monotonic()-start)


if __name__ == "__main__":
    start = time.monotonic()
    cargo = subprocess.check_output(["cargo", "--version"], text=True).strip()
    hashes = copy_verified(Path("target/debug"), Path(sys.argv[1]))
    print(json.dumps(dict(cargo=cargo, binaries=hashes, copy_seconds=time.monotonic()-start)))
