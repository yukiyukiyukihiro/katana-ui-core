#!/usr/bin/env python3
"""Cargo metadata/tree の公開面と feature 依存境界を検査する。"""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

from cargo_features import BASE as NORMAL_CORE_DEPS, CORE, EDGES, OPTIONAL as OPTIONAL_CORE_DEPS
from cargo_features import check_core, tree_errors
from cargo_generate_inputs import FEATURES as TREE_FEATURES

EXPECTED_MEMBERS = {
    "katana-ui-core",
    "katana-ui-core-storybook",
    "katana-ui-core-native-ime-evidence",
    "kuc-consumer-app",
}
EXPECTED_FEATURES = set(EDGES)


def metadata_errors(metadata: dict) -> list[str]:
    errors: list[str] = []
    packages = metadata.get("packages")
    if not isinstance(packages, list) or not packages:
        return ["metadata.packages is missing or empty"]
    names = {p.get("name") for p in packages}
    if names != EXPECTED_MEMBERS:
        errors.append(f"workspace members changed: expected {sorted(EXPECTED_MEMBERS)}, got {sorted(names)}")
    publishable = [p.get("name") for p in packages if p.get("publish") != []]
    if publishable != ["katana-ui-core"]:
        errors.append(f"expected one publishable package katana-ui-core, got {publishable}")
    core = next((p for p in packages if p.get("name") == "katana-ui-core"), None)
    if core is None:
        return errors + ["katana-ui-core is absent from metadata"]
    features = set(core.get("features", {}))
    if features != EXPECTED_FEATURES:
        errors.append(f"feature surface changed: expected {sorted(EXPECTED_FEATURES)}, got {sorted(features)}")
    if core.get("publish") is not None:
        errors.append("katana-ui-core must remain publishable on crates.io")
    if {p["id"] for p in packages} != set(metadata.get("workspace_members", [])) or len(packages) != 4:
        errors.append("metadata must describe exactly the workspace members")
    for package in packages:
        if package["name"] == CORE:
            continue
        dependencies = [d for d in package["dependencies"] if d["name"] == CORE]
        if len(dependencies) != 1 or not dependencies[0].get("path") or dependencies[0]["req"] != "^" + core["version"]:
            errors.append(f"{package['name']} -> {CORE} missing versioned workspace dependency")
    errors.extend(check_core(core))
    return errors


def generate_cargo_inputs(root: Path, trees_dir: Path) -> list[str]:
    trees_dir.mkdir(parents=True, exist_ok=True)
    guard = root / "scripts" / "maintenance" / "cargo_guard.py"
    generator = Path(__file__).with_name("cargo_generate_inputs.py")
    command = [sys.executable, str(guard), "run", "--", sys.executable, str(generator), str(root), str(trees_dir)]
    result = subprocess.run(command, cwd=root, text=True, capture_output=True, check=False)
    (trees_dir / "cargo-guard-run.txt").write_text(
        result.stdout + result.stderr + f"exit={result.returncode}\n", encoding="utf-8"
    )
    return [] if result.returncode == 0 else [f"one guarded cargo batch failed ({result.returncode})"]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--metadata", type=Path, help="cargo metadata JSON; stdin when omitted")
    parser.add_argument("--trees-dir", type=Path, help="cargo tree -e normal snapshots named <feature>.txt")
    parser.add_argument("--run-cargo", type=Path, metavar="ROOT", help="generate all guarded inputs before checking")
    args = parser.parse_args()
    generation_errors = generate_cargo_inputs(args.run_cargo, args.trees_dir) if args.run_cargo and args.trees_dir else []
    if args.run_cargo and not args.trees_dir:
        generation_errors.append("--run-cargo requires --trees-dir")
    if generation_errors:
        for error in generation_errors:
            print(f"cargo-boundary: {error}", file=sys.stderr)
        return 2
    if args.run_cargo:
        args.metadata = args.trees_dir / "metadata.json"
    raw = args.metadata.read_text(encoding="utf-8") if args.metadata else sys.stdin.read()
    try:
        metadata = json.loads(raw)
    except json.JSONDecodeError as error:
        print(f"metadata: invalid JSON: {error}", file=sys.stderr)
        return 2
    errors = metadata_errors(metadata)
    if args.trees_dir:
        for feature in TREE_FEATURES:
            path = args.trees_dir / f"{feature}.txt"
            if not path.is_file():
                errors.append(f"{feature}: missing cargo tree snapshot {path}")
                continue
            errors.extend(tree_errors(feature, path.read_text(encoding="utf-8")))
    for error in errors:
        print(f"cargo-boundary: {error}", file=sys.stderr)
    if errors:
        return 1
    print("cargo-boundary: PASS (4 workspace members, 1 publishable package)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
