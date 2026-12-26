"""旧形式のテスト出力を棚卸しする。適用時にも再検査し、未確認のものは残す。"""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import stat
import subprocess
import tempfile

from inventory import inspect, identity


def usage(parent):
    # 名前の復元できない記録や警告があれば、利用中でないと判定できない。
    result = subprocess.run(["lsof", "-nP", "-F0pn", "-u", str(os.getuid())],
                            capture_output=True, check=True)
    if result.stderr:
        raise RuntimeError(result.stderr.decode(errors="replace"))
    used = set()
    pids = set()
    for field in result.stdout.split(b"\0"):
        field = field.lstrip(b"\n")
        if field.startswith(b"p"):
            pids.add(int(field[1:]))
        if field.startswith(b"n/"):
            path = Path(os.fsdecode(field[1:]))
            for base in (parent, Path(str(parent).removeprefix("/private"))):
                if path.is_relative_to(base) and path != base:
                    used.add(path.relative_to(base).parts[0])
    if os.getpid() not in pids:
        raise RuntimeError("process inspection incomplete")
    return used, pids


def classify(parent, used, pids):
    rows = {}
    for path in sorted(parent.glob("kuc-*")):
        try:
            family, pid, entries = inspect(path)
            reason = "active" if path.name in used or pid in pids else "candidate"
            if any(stat.S_ISREG(info[2]) and info[3] != 1 for info in entries.values()):
                reason = "hard link"
            rows[path.name] = dict(family=family, reason=reason, entries=entries)
        except (OSError, ValueError) as error:
            rows[path.name] = dict(reason=str(error))
    return rows


def erase(path, expected):
    if inspect(path)[2] != expected:
        raise ValueError("identity changed")
    # ディレクトリをファイル記述子で固定し、内部リンクをたどらない。
    def empty(fd, relative):
        for name in os.listdir(fd):
            key = str(relative / name)
            current = os.stat(name, dir_fd=fd, follow_symlinks=False)
            if key not in expected or (current.st_dev, current.st_ino, current.st_mode) != expected[key][:3]:
                raise ValueError("entry changed")
            if stat.S_ISDIR(current.st_mode):
                child = os.open(name, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW, dir_fd=fd)
                try:
                    if os.fstat(child).st_ino != current.st_ino:
                        raise ValueError("directory changed")
                    empty(child, relative / name)
                finally:
                    os.close(child)
                os.rmdir(name, dir_fd=fd)
            else:
                os.unlink(name, dir_fd=fd)

    descriptor = os.open(path, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        if os.fstat(descriptor).st_ino != expected[""][1]:
            raise ValueError("root changed")
        empty(descriptor, Path())
        if identity(path)[:2] != expected[""][:2]:
            raise ValueError("root replaced")
        path.rmdir()
    finally:
        os.close(descriptor)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--report", required=True, type=Path)
    parser.add_argument("--apply-inventory", type=Path)
    args = parser.parse_args()
    parent = Path(tempfile.gettempdir()).resolve(strict=True)
    if parent.stat().st_uid != os.getuid() or parent.stat().st_mode & 0o022:
        raise ValueError("a private per-user temp directory is required")
    reviewed = {}
    if args.apply_inventory:
        previous = json.loads(args.apply_inventory.read_text())
        if previous["parent"] != str(parent):
            raise ValueError("temp directory changed")
        reviewed = previous["rows"]
    rows = classify(parent, *usage(parent))
    failures = []
    if reviewed:
        used, pids = usage(parent)
        for name, row in rows.items():
            if row["reason"] != "candidate":
                continue
            if reviewed.get(name) != json.loads(json.dumps(row)):
                row["reason"] = "not reviewed or changed"
                continue
            path = parent / name
            try:
                if name in used or inspect(path)[1] in pids:
                    row["reason"] = "active"
                    continue
                erase(path, row["entries"])
                row["reason"] = "removed"
            except (OSError, ValueError) as error:
                row["reason"] = str(error)
                failures.append(name)
    totals = Counter(row["reason"] for row in rows.values())
    sizes = {}
    for row in rows.values():
        for info in row.get("entries", {}).values():
            sizes[info[:2]] = info[-1]
    result = dict(parent=str(parent), rows=rows, counts=totals, identified_bytes=sum(sizes.values()),
                  failures=failures)
    with args.report.open("x") as report:
        json.dump(result, report, ensure_ascii=False)
    print(totals, result["identified_bytes"], "failures", len(failures))
    if failures:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
