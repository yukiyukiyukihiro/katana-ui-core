"""親の高さ、子の描画、状態遷移を同じ検査単位として扱う。"""
from pathlib import Path
import hashlib
import subprocess

SRC = Path("crates/katana-ui-core/src")
PARENT = "egui/text_command_surface/composition/"
CHILD = "egui/diagnostics_list/"
MODEL = "molecule/structured/diagnostics_list/"
GROUPS = CHILD + "adapter/groups.rs"
REQUIRED = (GROUPS, CHILD + "adapter/frame.rs", PARENT + "layout.rs")
TESTS = ("egui_diagnostics_list_adapter_contract", "egui_diagnostics_retention_contract")


def relevant(path):
    return path.startswith((PARENT, CHILD, MODEL)) and path.endswith(".rs")


def selected(paths):
    for path in paths:
        name = path.replace("\\", "/")
        if name.startswith("scripts/diagnostics_coverage/") or relevant(name.removeprefix(f"{SRC}/")):
            return TESTS
    return ()


def changed_paths(base):
    # 無効な base は検査失敗。改名前と改名後の双方を選択に使う。
    diff = subprocess.check_output(["git", "diff", "--no-renames", "--name-only", "-z", base, "--"])
    new = subprocess.check_output(["git", "ls-files", "--others", "--exclude-standard", "-z"])
    return (diff + new).decode().split("\0")


def signature():
    digest = hashlib.sha256()
    for path in sorted([Path("Cargo.lock"), Path("Cargo.toml"), Path("Justfile"),
                        *Path("scripts/diagnostics_coverage").glob("*.py"),
                        *Path("scripts/ui_boundaries").glob("*.py"),
                        *Path("crates/katana-ui-core").rglob("*.rs"),
                        Path("crates/katana-ui-core/Cargo.toml")]):
        digest.update(str(path).encode() + b"\0")
        digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()
