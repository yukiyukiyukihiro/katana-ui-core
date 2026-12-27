"""同じ呼出しのテスト件数とソース署名を LCOV に結びつける。"""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import time

from scope import signature, TESTS

TARGETS = (*TESTS, "egui_consumer_artifact_plan_public_contract",
           "egui_host_root_facade_contract", "egui_text_command_root_contract")
FILTERS = ("diagnostics", "consumer_artifact", "accesskit", "root_event", "scope",
           "projection", "stage", "frame", "artifact")


def tests(log):
    names = Counter()
    for line in log.read_text().splitlines():
        match = re.fullmatch(r"test (\S+)(?: - should panic)? \.\.\. ok", line)
        if match:
            name = match[1].replace("egui::text_command_surface::accesskit_projection::",
                                    "egui::accesskit_frame::projection::")
            name = name.replace("egui::text_command_surface::consumer_artifact_plan::types::",
                                "egui::text_command_surface::consumer_artifact_plan::")
            names[name.replace("egui::text_command_surface::accesskit_evidence::",
                               "egui::accesskit_frame::")] += 1
    totals = re.findall(r"^test result: ok\. (\d+) passed", log.read_text(), re.MULTILINE)
    if len(totals) != len(TARGETS) + 1 or "0" in totals or sum(map(int, totals)) != sum(names.values()):
        raise ValueError(f"missing tests in {log}: {totals}")
    return names


def measure(path, baseline, base):
    path.parent.mkdir(exist_ok=True, parents=True)
    cov = path.with_suffix(".lcov")
    log = path.with_suffix(".log")
    if cov.exists() or log.exists():
        raise ValueError("select a new report name")
    command = ["cargo", "llvm-cov", "-p", "katana-ui-core", "--locked", "--all-features", "--lib"]
    for target in TARGETS:
        command.extend(["--test", target])
    command.extend(["--lcov", "--output-path", str(cov), "--", *FILTERS])
    before = signature()
    started = time.monotonic()
    with log.open("x") as output:
        result = subprocess.run(command, stdout=output, stderr=subprocess.STDOUT)
    info = dict(command=command, code=result.returncode, elapsed=time.monotonic()-started,
                source=before, final=signature(), lock=hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest())
    path.with_suffix(".json").write_text(json.dumps(info, indent=2))
    result.check_returncode()
    if before != info["final"]:
        raise ValueError("source changed while collecting coverage")
    names = tests(log)
    check = [sys.executable, str(Path(__file__).with_name("check.py")), str(cov),
             "--signature", before, "--tests", str(sum(names.values()))]
    if baseline:
        if not base:
            raise ValueError("--base required with --baseline")
        missing = tests(baseline.with_suffix(".log")) - names
        if missing:
            raise ValueError(f"tests lost: {missing}")
        check.extend(["--baseline", str(baseline), "--base", base])
    print("passed tests", sum(names.values()), flush=True)
    subprocess.run(check, check=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("report", type=Path)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--base")
    args = parser.parse_args()
    measure(args.report, args.baseline, args.base)
