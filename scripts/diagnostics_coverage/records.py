"""LCOV の物理行と関数開始行を統合し、重複した SF も保持する。"""
from dataclasses import dataclass, field
from pathlib import Path

from scope import SRC


@dataclass
class Record:
    lines: dict[int, int] = field(default_factory=dict)
    definitions: dict[str, int] = field(default_factory=dict)
    calls: dict[str, int] = field(default_factory=dict)

    def reached_functions(self):
        return {line for name, line in self.definitions.items() if self.calls.get(name, 0) > 0}


def records(path: Path):
    result = {}
    current = None
    for raw in path.read_text().splitlines():
        kind, _, data = raw.partition(":")
        if kind == "SF":
            data = data.replace("\\", "/")
            prefix = f"{SRC}/"
            current = result.setdefault(data.split(prefix, 1)[1], Record()) if prefix in data else None
        elif kind == "end_of_record":
            current = None
        elif current is not None:
            if kind == "DA":
                number, count, *_ = data.split(",")
                line = int(number)
                current.lines[line] = current.lines.get(line, 0) + int(count)
            if kind == "FN":
                number, name = data.split(",", 1)
                current.definitions[name] = int(number)
            if kind == "FNDA":
                count, name = data.split(",", 1)
                current.calls[name] = current.calls.get(name, 0) + int(count)
    return result
