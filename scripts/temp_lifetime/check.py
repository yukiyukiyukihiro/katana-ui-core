"""Run a test command in an isolated temp root and reject leftover entries."""

from __future__ import annotations

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--root", type=Path, help="keep the isolated root for inspection")
    parser.add_argument("command", nargs=argparse.REMAINDER)
    return parser.parse_args()


def run_isolated(command: list[str], root: Path) -> tuple[int, list[str]]:
    environment = os.environ.copy()
    for variable in ("TMPDIR", "TEMP", "TMP"):
        environment[variable] = str(root)
    result = subprocess.run(command, env=environment, check=False)
    leftovers = sorted(path.relative_to(root).as_posix() for path in root.rglob("*"))
    return result.returncode, leftovers


def self_test() -> None:
    with tempfile.TemporaryDirectory(prefix="kuc-lifetime-self-test-") as temporary:
        root = Path(temporary)
        python = [sys.executable, "-c"]
        assert run_isolated(python + ["pass"], root) == (0, [])
        assert run_isolated(python + ["raise SystemExit(7)"], root) == (7, [])
        interrupted = (
            "from pathlib import Path; import os, signal; "
            "Path(os.environ['TMPDIR'], 'interrupted').write_text('left'); "
            "os.kill(os.getpid(), signal.SIGTERM)"
        )
        code, leftovers = run_isolated(python + [interrupted], root)
        assert code != 0 and leftovers == ["interrupted"]
        (root / "interrupted").unlink()
        commands = [python + ["import tempfile; tempfile.TemporaryDirectory()"]] * 2
        environment = os.environ.copy()
        environment.update({name: str(root) for name in ("TMPDIR", "TEMP", "TMP")})
        processes = [subprocess.Popen(command, env=environment) for command in commands]
        assert all(process.wait() == 0 for process in processes)
        assert not list(root.rglob("*"))
    print("PASS: success, failure, interruption, concurrency, and zero-leftover checks")


def main() -> int:
    args = parse_args()
    if args.self_test:
        self_test()
        return 0
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        raise SystemExit("a test command is required after --")
    owned_root = args.root is None
    root = args.root or Path(tempfile.mkdtemp(prefix="kuc-lifetime-parent-"))
    root.mkdir(parents=True, exist_ok=True)
    try:
        code, leftovers = run_isolated(command, root)
        if leftovers:
            print("temporary entries remained after the test:", file=sys.stderr)
            print("\n".join(leftovers), file=sys.stderr)
            return 1
        return code
    finally:
        if owned_root:
            shutil.rmtree(root, ignore_errors=False)


if __name__ == "__main__":
    raise SystemExit(main())
