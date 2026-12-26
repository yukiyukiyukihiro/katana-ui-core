"""親と子のいずれかが変われば同じ公開回帰を実行する。"""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys

from scope import TESTS, changed_paths, selected


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--base")
    args = parser.parse_args()
    # 比較元の無い浅い clone と clean な候補も両契約を検査する。
    base = args.base or os.getenv("KUC_DIAGNOSTICS_BASE")
    targets = selected(changed_paths(base)) if base else TESTS
    if not targets:
        print("no diagnostics changes")
        return
    command = [sys.executable, "scripts/maintenance/cargo_guard.py", "run", "--",
               "cargo", "test", "--locked", "-p", "katana-ui-core", "--features", "egui"]
    for target in targets:
        if not Path(f"crates/katana-ui-core/tests/{target}.rs").is_file():
            raise ValueError(f"missing contract: {target}")
        command.extend(["--test", target])
    result = subprocess.run(command, stdout=subprocess.PIPE, text=True)
    print(result.stdout)
    result.check_returncode()
    counts = re.findall(r"^test result: ok\. (\d+) passed", result.stdout, re.MULTILINE)
    if len(counts) != len(targets) or "0" in counts:
        raise ValueError(f"missing test results: {targets} {counts}")


if __name__ == "__main__":
    main()
