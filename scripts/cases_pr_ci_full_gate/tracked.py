from __future__ import annotations
import subprocess
from ci.workflow_source import workflow_source
from pathlib import Path


ROOT = Path(__file__).resolve().parents[2]


def tracked(path: str) -> str:
    if path.startswith(".github/workflows/"):
        return workflow_source(ROOT / path, _index)
    return _index(ROOT / path)


def _index(source: Path) -> str:
    path = source.relative_to(ROOT).as_posix()
    return subprocess.run(
        ["git", "show", f":{path}"],
        check=True,
        text=True,
        capture_output=True,
    ).stdout


def working_tree(path: str) -> str:
    if path.startswith(".github/workflows/"):
        return workflow_source(ROOT / path)
    return (ROOT / path).read_text(encoding="utf-8")


def pull_request_block(workflow: str) -> str:
    lines = workflow.splitlines(keepends=True)
    start = lines.index("  pull_request:\n")
    end = next(
        (
            index
            for index in range(start + 1, len(lines))
            if lines[index].strip() and not lines[index][0].isspace()
        ),
        len(lines),
    )
    return "".join(lines[start:end])
