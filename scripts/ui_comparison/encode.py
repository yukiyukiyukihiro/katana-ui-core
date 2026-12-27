"""macOS で同じ実フレームを使い、変換、入出力、子プロセス起動の実測を残す。"""
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import re
from statistics import median
import subprocess
import sys
import tempfile
from snapshot import binaries, snapshot
import time

CASES = {"text-surface": 17, "command-chrome": 34}


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def fingerprint(folder):
    return {p.name: digest(p) for p in sorted(folder.iterdir()) if p.is_file()}


def info(program, story, cargo):
    return {
        "os": platform.platform(), "lock": digest(Path("Cargo.lock")),
        "cargo": cargo,
        "cpu": subprocess.check_output(["sysctl", "-n", "hw.ncpu", "hw.memsize"], text=True),
        "head": subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
        "story": digest(story), "example": digest(program),
        "source": {str(p): digest(p) for p in Path("crates/katana-ui-core-storybook").rglob("*.rs")},
        "jobs": os.environ.get("CARGO_BUILD_JOBS", "default"),
    }


def run(log, args):
    start = time.monotonic()
    result = subprocess.run(["/usr/bin/time", "-l", *args], text=True, capture_output=True)
    elapsed = time.monotonic() - start
    log.write_text(str(result.args) + "\n" + result.stdout + result.stderr)
    rss = re.search(r"(\d+)\s+maximum resident set size", result.stderr)
    return dict(seconds=elapsed, code=result.returncode, peak=int(rss[1])), result.stdout


def verify(folder, case):
    manifest = json.loads((folder / f"{case}-manifest.json").read_text())
    frames = manifest["frames"]
    paths = sorted(p.name for p in folder.glob("*.png"))
    if len(paths) != CASES[case] or [f["png"] for f in frames] != paths:
        raise ValueError("frame order/count")
    for i, frame in enumerate(frames):
        if frame["index"] != i or type(frame["index"]) is not int:
            raise ValueError("invalid manifest index")
    return fingerprint(folder)


def compare(root, case, baseline, program, story):
    folder = root / case
    log = root / f"{case}.log"
    record, _ = run(log, [story, f"--{case}-artifact", folder])
    if record["code"]:
        raise ValueError(log)
    expected = verify(folder, case)
    if baseline and expected != verify(baseline, case):
        raise ValueError(f"{case} differs from previous artifacts")
    (root / f"{case}.json").write_text(json.dumps([record, expected], indent=2))
    gif = f"{case}-motion.gif"
    rows = []
    with tempfile.TemporaryDirectory() as out:
        for i in range(3):
            for mode in ("AB" if i % 2 == 0 else "BA"):
                name = f"{case}-{mode}-{i}"
                output = Path(out) / name
                command = [program] + (["--delegate"] if mode == "B" else [])
                command += ["--input", folder, "--output", output, "--gif", gif, "--compare"]
                row, stdout = run(root / f"{name}.log", command)
                if row["code"] or f"PASS frames={CASES[case]}" not in stdout:
                    raise ValueError(name)
                if expected != verify(output, case) or expected != fingerprint(folder):
                    raise ValueError(f"{name} differs")
                row.update(encode=float(re.search(r"encode_seconds=(\S+)", stdout)[1]),
                           size=sum(p.stat().st_size for p in output.iterdir()), mode=mode, trial=i)
                if min(row[k] for k in ("encode", "size", "peak", "seconds")) <= 0:
                    raise ValueError(row)
                rows.append(row)
        for mode in "AB":
            flags = [program] + (["--delegate"] if mode == "B" else [])
            blocked = Path(out) / f"blocked-{mode}"
            blocked.write_text("preserve")
            empty = Path(out) / f"empty-{mode}"
            empty.mkdir()
            for i, (src, dest) in enumerate([(folder, blocked), (empty, empty / "output")]):
                err, _ = run(root / f"{case}-{mode}-error-{i}.log",
                             [*flags, "--input", src, "--output", dest, "--gif", gif])
                if not err["code"] or blocked.read_text() != "preserve" or list(empty.iterdir()):
                    raise ValueError("unexpected failure side effects")
    (root / f"{case}-measure.json").write_text(json.dumps(rows, indent=2))
    for mode in "AB":
        for key in ("seconds", "encode", "peak", "size"):
            data = [round(row[key], 4) for row in rows if row["mode"] == mode]
            print(case, mode, key, data, median(data), min(data), max(data), flush=True)


if __name__ == "__main__":
    root = Path(sys.argv[1])
    root.mkdir()
    with tempfile.TemporaryDirectory(prefix="story-comparison-") as directory:
        stage = Path(directory)
        measurement = snapshot(stage)
        (root / "preparation.json").write_text(json.dumps(measurement, indent=2))
        program, story = binaries(stage)
        meta = info(program, story, measurement["cargo"])
        (root / "inputs.json").write_text(json.dumps(meta, indent=2))
        for case, name in zip(CASES, ("text-a", "chrome-a"), strict=True):
            baseline = Path(sys.argv[2]) / name if len(sys.argv) > 2 else None
            compare(root, case, baseline, program, story)
        if info(program, story, measurement["cargo"]) != meta:
            raise ValueError("changed inputs")
