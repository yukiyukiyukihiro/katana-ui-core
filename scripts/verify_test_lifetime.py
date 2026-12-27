"""実際のテストバイナリに限定して一時領域を渡し、実行単位で残存を判定する。"""
from concurrent.futures import ThreadPoolExecutor
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

CORE = "katana-ui-core"
STORY = CORE + "-storybook"
CASES = {
    CORE: [
        "staging_encoder_writes_and_decodes_png_with_a_file",
        "rejects_missing_encoder_and_decode_failure",
        "write_rejects_invalid_and_non_rgba_png_payloads",
        "write_produces_png_and_manifest_with_expected_metadata",
        "cleanup_stage_output_removes_only_failed_stage_artifacts",
        "fake_encoders_keep_separate_specs",
    ],
    STORY: ["write_artifact_rejects_file_path_output_root"],
}


def binary(package):
    command = ["cargo", "test", "--locked", "-p", package, "--no-run", "--message-format=json"]
    if package == CORE:
        command.extend(["--lib", "--features", "storybook-artifacts"])
    else:
        command.append("--lib")
    result = subprocess.run(command, stdout=subprocess.PIPE, text=True)
    executables = []
    for raw in result.stdout.splitlines():
        msg = json.loads(raw)
        if msg["reason"] == "compiler-message":
            print(msg["message"]["rendered"])
        if msg["reason"] == "compiler-artifact" and msg["profile"]["test"] and msg["executable"]:
            executables.append(msg["executable"])
    result.check_returncode()
    if len(executables) != 1:
        raise RuntimeError(f"{package}: unexpected test executables {executables}")
    return executables[0]


def run(program, names, root):
    env = dict(os.environ, TMPDIR=str(root), TEMP=str(root), TMP=str(root))
    result = subprocess.run([program, *names], env=env, text=True, stdout=subprocess.PIPE)
    print(result.stdout, flush=True)
    result.check_returncode()
    passed = re.findall(r"^test (\S+) \.\.\. ok$", result.stdout, re.MULTILINE)
    for name in names:
        if not any(test.split("::")[-1] == name for test in passed):
            raise ValueError(f"expected test did not pass: {name}")


def assert_empty(root):
    remaining = sorted(p.relative_to(root) for p in root.rglob("*"))
    if remaining:
        raise RuntimeError(f"temporary files remained after test: {remaining}")


def exercise(program, cases):
    with tempfile.TemporaryDirectory(prefix="kuc-isolated-") as path:
        root = Path(path)
        for _ in range(2):
            run(program, cases, root)
            assert_empty(root)
        with ThreadPoolExecutor(max_workers=2) as pool:
            jobs = [pool.submit(run, program, cases, root) for _ in range(2)]
            for job in jobs:
                job.result()
        assert_empty(root)


if __name__ == "__main__":
    for package, cases in CASES.items():
        exercise(binary(package), cases)
        print(f"{package}: {len(cases)} cases x 4, no remaining entries", flush=True)
