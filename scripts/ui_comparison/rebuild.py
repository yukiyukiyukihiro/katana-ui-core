"""同じ一時コピーで変更ごとのコンパイル対象を実測する。macOS の time -l を使用。"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import time

KUC = "katana-ui-core"
STORY = KUC + "-storybook"
CORE = Path("crates") / KUC
CASES = {
    "unchanged": None,
    "model": (CORE / "src/molecule/structured/diagnostics_list/projection.rs",
              "let hidden =", "let hidden: BTreeSet<_> ="),
    "height": (CORE / "src/egui/text_command_surface/composition/layout.rs",
               "HEIGHT_PX: f32 = 28.0;", "HEIGHT_PX: f32 = 29.0;"),
    "encoder": (Path("crates") / STORY / "src/visual/artifact_io.rs",
                "DELAY_MS: u32 = 160;", "DELAY_MS: u32 = 161;"),
    "test": (CORE / "tests/egui_diagnostics_list_adapter_contract/geometry.rs",
             'format!("row {i}")', 'format!("row-{i}")'),
}


def snapshot(root):
    digest = hashlib.sha256()
    paths = subprocess.check_output(["git", "ls-files", "-z", "--cached", "--others",
                                     "--exclude-standard", "--", "crates", "examples", "Cargo.toml",
                                     "Cargo.lock", ".cargo", "rust-toolchain.toml"])
    for name in sorted(paths.decode().split("\0")):
        source = Path(name)
        if source.is_file():
            dest = root / source
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, dest)
            digest.update(name.encode() + b"\0" + hashlib.sha256(dest.read_bytes()).digest())
    return digest.hexdigest()


def edit(root, case):
    if case is None:
        return None
    file, old, new = case
    original = (root / file).read_text()
    if original.count(old) != 1:
        raise ValueError(file)
    data = original.replace(old, new).encode()
    (root / file).write_bytes(data)
    return hashlib.sha256(data).hexdigest()


def build(root, report, tag, mode, env):
    command = ["cargo", "build", "--locked", "--timings", "--message-format=json", "--jobs", "4",
               "-p", KUC, "-p", STORY, "--features", f"{KUC}/storybook-artifacts",
               "--bin", STORY, "--test", "egui_diagnostics_list_adapter_contract"]
    if mode == "B":
        command.extend(["--example", "story_comparison_encoder"])
    start = time.monotonic()
    result = subprocess.run(["/usr/bin/time", "-l", *command], cwd=root, env=env,
                            text=True, capture_output=True)
    duration = time.monotonic() - start
    (report / f"{tag}.log").write_text(result.stderr)
    messages = [json.loads(line) for line in result.stdout.splitlines()]
    artifacts = [m for m in messages if m["reason"] == "compiler-artifact"]
    if result.returncode or not artifacts:
        (report / f"{tag}.failed").write_text(result.stdout)
        raise RuntimeError(f"{tag} exit {result.returncode}\\n{result.stderr[-400:]}")
    names = [a["target"]["name"] for a in artifacts]
    if not {STORY, "egui_diagnostics_list_adapter_contract"}.issubset(names):
        raise ValueError(names)
    if ("story_comparison_encoder" in names) != (mode == "B"):
        raise ValueError("unexpected encoder target")
    elapsed = time.monotonic()
    timing = root / "target/cargo-timings/cargo-timing.html"
    shutil.copyfile(timing, report / f"{tag}.html")
    fresh = [(a["target"]["name"], a["fresh"]) for a in artifacts]
    (report / f"{tag}.json").write_text(json.dumps(fresh))
    peak = re.search(r"(\d+)\s+maximum resident set size", result.stderr)
    return dict(run=tag, command=command, seconds=duration, code=result.returncode,
                bytes=sum(Path(a["executable"]).stat().st_size for a in artifacts if a["executable"]),
                peak=int(peak[1]), report_seconds=time.monotonic()-elapsed,
                considered=len(fresh), rebuilt=[name for name, cached in fresh if not cached])


def run(root, report):
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), CARGO_PROFILE_DEV_DEBUG="0",
               CARGO_INCREMENTAL="1")
    meta = dict(head=subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip(),
                rustc=subprocess.check_output(["rustc", "-vV"], text=True),
                machine=subprocess.check_output(["sysctl", "hw.memsize", "hw.ncpu"], text=True),
                lock=hashlib.sha256(Path("Cargo.lock").read_bytes()).hexdigest(),
                source=snapshot(root), jobs=4, debug=0, incremental=1)
    (report / "inputs.json").write_text(json.dumps(meta, indent=2))
    original = {c[0]: (root / c[0]).read_bytes() for c in CASES.values() if c}
    if shutil.disk_usage(root).free < 6 * 1024**3:
        raise OSError("insufficient space for isolated build")
    # 両案の初回前に第三者依存を同じ状態へそろえる。準備計測は集計しない。
    build(root, report, "prepare", "B", env)
    with (report / "runs.jsonl").open("x") as log:
        for i in range(3):
            for mode in ("AB" if i % 2 == 0 else "BA"):
                # 保持するのは第三者依存だけ。両案で製品を初回からビルドする。
                subprocess.run(["cargo", "clean", "--locked", "-p", KUC, "-p", STORY],
                               cwd=root, env=env, check=True)
                for path, data in original.items():
                    (root / path).write_bytes(data)
                for label, case in [("first", None), *CASES.items()]:
                    changed = edit(root, case)
                    tag = f"{i}-{mode}-{label}"
                    row = build(root, report, tag, mode, env)
                    row.update(change=changed, source=meta["source"])
                    print(json.dumps(row), file=log, flush=True)
                    print(tag, round(row["seconds"], 2), len(row["rebuilt"]), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("report", type=Path)
    args = parser.parse_args()
    args.report.mkdir(parents=True, exist_ok=False)
    with tempfile.TemporaryDirectory(prefix="ui-rebuild-") as path:
        run(Path(path), args.report.resolve())
