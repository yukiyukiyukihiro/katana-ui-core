#!/usr/bin/env python3
"""Rust module file/path resolution helpers."""
from pathlib import Path
import re

PATH = re.compile(r'path\s*=\s*"([^"]+)"')


def module_file(parent: Path, name: str, attrs: str, module: tuple[str, ...] = (), inline: bool = False, base: Path | None = None) -> Path | None:
    path_match = PATH.search(attrs)
    if path_match:
        path_base = (base if inline else parent.parent) or (parent.parent / module[-1] if inline and module else parent.parent)
        candidate = path_base / path_match.group(1)
        return candidate if candidate.is_file() else None
    directory = base or (parent.parent / module[-1] if inline and module else parent.parent / parent.stem)
    if parent.stem in {"lib", "main", "mod"} and base is None: directory = parent.parent
    candidates = (directory / f"{name}.rs", directory / name / "mod.rs", parent.parent / f"{name}.rs", parent.parent / name / "mod.rs")
    return next((candidate for candidate in candidates if candidate.is_file()), None)
