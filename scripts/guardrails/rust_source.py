"""Rust の明示された子モジュールを、同じ責務の検査対象としてたどる。"""
from pathlib import Path
import re

CHILD = re.compile(
    r'^(?P<test>#\[cfg\(test\)\]\s*)?'
    r'(?:#\[path\s*=\s*"(?P<path>[^"]+\.rs)"\]\s*)?'
    r'(?:pub(?:\([^)]*\))?\s+)?mod\s+(?P<name>\w+)\s*;',
    re.MULTILINE,
)


def _children(file: Path, entry: Path, match: re.Match, crate_root: bool):
    if match["path"]:
        relative = Path(match["path"])
        # 別の部品に置かれた同名の実装を単独モジュールの証拠にしない。
        if not relative.is_absolute() and ".." not in relative.parts:
            if crate_root or relative.parts[0] == file.stem:
                yield file.parent / relative
        return
    if crate_root:
        base = file.parent if file == entry or file.name == "mod.rs" else file.with_suffix("")
        child = base / match["name"]
        yield child.with_suffix(".rs")
        yield child / "mod.rs"


def read_module(path: Path, *, include_tests: bool = True, crate_root: bool = False) -> str:
    visited = set()

    def visit(file: Path) -> str:
        if file in visited:
            return ""
        visited.add(file)
        source = file.read_text(encoding="utf-8")
        if file.suffix != ".rs":
            return source
        parts = [source]
        for include in re.finditer(r'^include!\("([a-zA-Z0-9_]+\.rs)"\);', source, re.MULTILINE):
            child = file.with_name(include[1])
            if child.is_file():
                parts.append(visit(child))
        for match in CHILD.finditer(source):
            if not include_tests and match["test"]:
                continue
            for child in _children(file, path, match, crate_root):
                if child.is_file():
                    parts.append(visit(child))
        return "\n".join(parts)

    return visit(path)
