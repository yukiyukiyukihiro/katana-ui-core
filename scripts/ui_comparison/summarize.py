"""同一入力と実行件数を照合してから、再構築の中央値と範囲を出す。"""
from collections import defaultdict
import json
from pathlib import Path
import statistics
import sys

from rebuild import CASES


def summarize(report):
    meta = json.loads((report / "inputs.json").read_text())
    expected = [(i, mode, label) for i in range(3) for mode in ("AB" if i % 2 == 0 else "BA")
                for label in ["first", *CASES]]
    data = [json.loads(line) for line in (report / "runs.jsonl").read_text().splitlines()]
    if len(expected) != len(data):
        raise ValueError("incomplete trials")
    changes = {}
    grouped = defaultdict(list)
    for (i, mode, label), row in zip(expected, data, strict=True):
        if row["run"] != f"{i}-{mode}-{label}" or row["source"] != meta["source"]:
            raise ValueError("order or input mismatch")
        if changes.setdefault(label, row["change"]) != row["change"]:
            raise ValueError("unequal changes")
        if row["code"] or min(row[k] for k in ["seconds", "bytes", "peak", "considered"]) <= 0:
            raise ValueError(f"invalid trial {row}")
        if not row["rebuilt"] and label != "unchanged":
            raise ValueError(f"change did not trigger a rebuild: {row}")
        grouped[mode, label].append(row)
    print("| 経路 | 条件 | 秒 | 中央値 | 範囲 | 最大RSS (MiB) | 再構築対象 |")
    print("|---|---|---|---|---|---|---|")
    for (mode, label), rows in grouped.items():
        seconds = [round(r["seconds"], 3) for r in rows]
        targets = sorted(set(n for r in rows for n in r["rebuilt"]))
        peak = max(r["peak"] for r in rows) / 1024**2
        print(f"| {mode} | {label} | {seconds} | {statistics.median(seconds)} | "
              f"{min(seconds)}–{max(seconds)} | {peak:.1f} | {', '.join(targets) or 'なし'} |")


if __name__ == "__main__":
    summarize(Path(sys.argv[1]))
