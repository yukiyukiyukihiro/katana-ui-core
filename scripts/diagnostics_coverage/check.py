"""画面外の必須分岐と既到達箇所の後退を集計値とは独立に判定する。"""
import argparse
import difflib
import subprocess
from pathlib import Path

from records import records
from scope import GROUPS, MODEL, REQUIRED, SRC, relevant, signature


def anchors(source):
    lines = source.splitlines()
    def locate(marker, after=0):
        hits = [i for i, line in enumerate(lines, 1) if i > after and marker in line]
        if len(hits) != 1:
            raise ValueError(f"ambiguous or missing coverage anchor: {marker}")
        return hits[0]
    branch = locate("if bounds.intersects(viewport)")
    after = locate("offset += style.scope_row_height;", branch)
    skip = locate("continue;", locate("if !bounds.intersects(viewport)"))
    return (branch, after - 1, skip)


def validate(current, source, required=REQUIRED):
    for name in required:
        if name not in current or not current[name].lines or not current[name].reached_functions():
            raise ValueError(f"missing SF, DA or FNDA: {name}")
    for number in anchors(source):
        if current[GROUPS].lines.get(number, 0) <= 0:
            raise ValueError(f"unreached offscreen branch: {GROUPS}:{number}")


def compare(old, new, before, after):
    mapping = difflib.SequenceMatcher(None, before.splitlines(), after.splitlines(), autojunk=False)
    missing = []
    previous = old.reached_functions()
    reached = new.reached_functions()
    for kind, a, b, c, d in mapping.get_opcodes():
        for n in range(c + 1, d + 1):
            if kind == "equal":
                line = a + n - c
                if old.lines.get(line, 0) > 0 and new.lines.get(n, 0) <= 0:
                    missing.append(("DA", n))
                if line in previous and n not in reached:
                    missing.append(("FN", n))
            elif new.lines.get(n) == 0 or (n in new.definitions.values() and n not in reached):
                missing.append(("changed", n))
    return missing


def verify_transfer(previous, current, base):
    # 移動後のファイルが計測から落ちた場合を、移動元の削除と区別する。
    for name in set(current) - set(previous):
        if not relevant(name):
            continue
        record = current[name]
        missing = [n for n, hits in record.lines.items() if hits <= 0]
        missed_functions = set(record.definitions.values()) - record.reached_functions()
        if not record.lines or not record.definitions or missing or missed_functions:
            raise ValueError(f"new file not reached: {name} lines={missing} functions={missed_functions}")
    destination = MODEL + "projection.rs"
    if destination not in current:
        raise ValueError(f"missing projection SF: {destination}")
    for name, old in previous.items():
        if not relevant(name) or not old.lines:
            continue
        if name not in current:
            raise ValueError(f"missing candidate SF: {name}")
        before = subprocess.check_output(["git", "show", f"{base}:{SRC}/{name}"]).decode()
        failures = compare(old, current[name], before, (SRC / name).read_text())
        if failures:
            raise ValueError(f"{name} coverage regression: {failures}")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--base")
    parser.add_argument("--signature")
    parser.add_argument("--tests", type=int)
    args = parser.parse_args()
    if args.tests is not None and args.tests <= 0:
        raise ValueError("no tests executed")
    if args.signature is not None and args.signature != signature():
        raise ValueError("coverage signature mismatch")
    current = records(args.candidate)
    validate(current, (SRC / GROUPS).read_text())
    if args.baseline:
        if not (args.base and args.signature and args.tests):
            raise ValueError("local comparison requires base, signature and test count")
        previous = records(args.baseline)
        for name in REQUIRED:
            if name not in previous or not previous[name].lines:
                raise ValueError(f"missing baseline SF: {name}")
        verify_transfer(previous, current, args.base)
    for name in REQUIRED:
        lines = current[name].lines
        print(name, sum(v > 0 for v in lines.values()), "/", len(lines))


if __name__ == "__main__":
    main()
