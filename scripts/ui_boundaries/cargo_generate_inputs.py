#!/usr/bin/env python3
"""cargo_guard の1 lease内で metadata と全 feature tree を生成する。"""
from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

FEATURES = (
    "default", "none", "text-raster", "svg-raster", "raster-host", "egui",
    "storybook-artifacts", "native-ime-evidence", "egui-native-ime-evidence",
    "all-features",
)


def command_for(feature: str) -> list[str]:
    command = ["cargo", "tree", "-p", "katana-ui-core", "--locked", "-e", "normal", "--prefix", "depth"]
    if feature == "default":
        return command
    if feature == "none":
        return [*command, "--no-default-features"]
    if feature == "all-features":
        return [*command, "--all-features"]
    selected = "egui,native-ime-evidence" if feature == "egui-native-ime-evidence" else feature
    return [*command, "--no-default-features", "--features", selected]


def run(command: list[str], root: Path, output: Path) -> int:
    result = subprocess.run(command, cwd=root, text=True, capture_output=True, check=False)
    output.write_text(result.stdout, encoding="utf-8")
    output.with_suffix(output.suffix + ".stderr").write_text(result.stderr, encoding="utf-8")
    return result.returncode


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    metadata = ["cargo", "metadata", "--format-version", "1", "--locked", "--no-deps"]
    failures = []
    if run(metadata, args.root, args.output / "metadata.json"):
        failures.append("metadata")
    for feature in FEATURES:
        if run(command_for(feature), args.root, args.output / f"{feature}.txt"):
            failures.append(feature)
    if failures:
        print(f"cargo input generation failed: {', '.join(failures)}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
