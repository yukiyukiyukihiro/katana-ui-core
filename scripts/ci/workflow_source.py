"""ワークフローで実際に呼ぶローカル Action の手順を、呼び出し順で検査する。"""
from pathlib import Path
import re
from textwrap import indent

LOCAL = re.compile(r"^ *(?:- )?uses: \./(?P<recovery>recovery-tools/)?\.github/actions/(?P<name>[a-z0-9-]+)$")
JOB = re.compile(r"^  [\w-]+:$")


def _read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def composite_steps(root: Path, name: str, read) -> str:
    path = root / ".github/actions" / name / "action.yml"
    if not path.resolve().is_relative_to(root.resolve()):
        raise ValueError(f"unexpected action path: {path}")
    source = read(path)
    metadata, sep, steps = source.partition("runs:\n  using: composite\n  steps:\n")
    if not metadata or not sep or not steps.startswith("    - "):
        raise ValueError(f"invalid composite action: {path}")
    if re.search(r"^ +(?:- )?uses: \./", steps, re.M):
        raise ValueError(f"nested local action needs explicit validation: {path}")
    return indent(steps, "  ")


def workflow_source(path: Path, read=_read) -> str:
    root = path.parents[2]
    result = []
    checkout = []
    pending = None
    for line in read(path).splitlines():
        if pending and line.strip() and not line.startswith("        "):
            result.append(pending)
            pending = None
        if JOB.fullmatch(line):
            checkout.clear()
        if re.match(r"^ +(?:- )?uses: actions/checkout@", line):
            checkout.append(line)
        if checkout and line == "          path: recovery-tools":
            checkout.append("recovery-tools")
        result.append(line)
        if not re.match(r"^ +(?:- )?uses: \./", line):
            continue
        call = LOCAL.fullmatch(line)
        if call is None or not checkout or (call["recovery"] and "recovery-tools" not in checkout):
            raise ValueError(f"unresolved action or missing checkout: {line}")
        pending = composite_steps(root, call["name"], read).rstrip()
    if pending:
        result.append(pending)
    return "\n".join(result) + "\n"
