"""配布物またはレジストリの完全一致版を独立した利用側から検査する。"""
import argparse
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = Path(__file__).resolve().parents[2]
CASES = (
    "egui_diagnostics_retention_contract",
    "egui_diagnostics_list_adapter_contract",
    "egui_consumer_artifact_plan_public_contract",
    "diagnostics_list_contract",
    "diagnostics_retained_controls_contract",
)


def unpack(archive, temp, version):
    with tarfile.open(archive) as files:
        prefix = f"katana-ui-core-{version}/"
        for member in files:
            if not member.name.startswith(prefix) or not member.isfile():
                raise ValueError(f"unexpected package entry {member.name}")
            name = member.name.removeprefix(prefix)
            if name.startswith(("scripts/", "target/", "tmp/", "examples/kuc-consumer-app/")):
                raise ValueError(f"verification tool in package: {name}")
        files.extractall(temp, filter="data")
    package = temp / prefix
    manifest = tomllib.loads((package / "Cargo.toml").read_text())
    expected = tomllib.loads((ROOT / "crates/katana-ui-core/Cargo.toml").read_text())
    if manifest["features"] != expected["features"] or manifest["package"]["name"] != "katana-ui-core":
        raise ValueError("package name or features differ from candidate")
    if manifest["package"].get("publish") is not None:
        raise ValueError("package is not publishable on crates.io")
    if manifest["package"]["version"] != version:
        raise ValueError("package version mismatch")
    for section in [manifest, *manifest.get("target", {}).values()]:
        for group in ("dependencies", "dev-dependencies", "build-dependencies"):
            for name, dep in section.get(group, {}).items():
                if {"git", "path", "workspace"}.intersection(dep):
                    raise ValueError(f"unpublished dependency: {name}")
    print("crate sha256", hashlib.sha256(archive.read_bytes()).hexdigest(), flush=True)
    for area in ("src", "tests"):
        original = ROOT / "crates/katana-ui-core" / area
        packaged = package / area
        actual = {f.relative_to(packaged) for f in packaged.rglob("*.rs")}
        if not actual or actual != {f.relative_to(original) for f in original.rglob("*.rs")}:
            raise ValueError(f"incomplete Rust file set: {area}")
        for relative in actual:
            if (packaged / relative).read_bytes() != (original / relative).read_bytes():
                raise ValueError(f"stale packaged source: {area}/{relative}")
    return package


def consumer(temp, version, archive):
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    package = unpack(archive, temp, version) if archive else None
    location = f", path = {json.dumps(str(package))}" if package else ""
    manifest = f'''[package]
name = "independent-ui-consumer"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[features]
default = ["storybook-artifacts"]
egui = ["katana-ui-core/egui"]
storybook-artifacts = ["egui", "katana-ui-core/storybook-artifacts"]

[dependencies]
katana-ui-core = {{version = "={version}"{location}}}
'''
    for name in ("egui", "hex", "image", "serde", "serde_json", "sha2", "tempfile"):
        dep = workspace["dependencies"][name]
        if isinstance(dep, str):
            manifest += f"{name} = {json.dumps(dep)}\n"
        else:
            settings = ", ".join(f"{key} = {json.dumps(value)}" for key, value in dep.items())
            manifest += f"{name} = {{{settings}}}\n"
    (temp / "Cargo.toml").write_text(manifest)
    cases = temp / "tests"
    cases.mkdir()
    for name in CASES:
        source = ROOT / "crates/katana-ui-core/tests" / name
        shutil.copy(source.with_suffix(".rs"), cases)
        if source.is_dir():
            shutil.copytree(source, cases / name)
    return package


def verify(temp, version, package):
    command = ["cargo", "metadata", "--format-version", "1"]
    metadata = json.loads(subprocess.check_output(command, cwd=temp))
    matches = [p for p in metadata["packages"] if p["name"] == "katana-ui-core"]
    if len(matches) != 1 or matches[0]["version"] != version:
        raise ValueError("unexpected resolved version")
    source = matches[0]["source"]
    if package:
        if source is not None or Path(matches[0]["manifest_path"]).parent.resolve() != package.resolve():
            raise ValueError("package was substituted")
    elif source != "registry+https://github.com/rust-lang/crates.io-index":
        raise ValueError(f"expected crates.io, got {source}")
    print(version, source or package, flush=True)
    print("lock", hashlib.sha256((temp / "Cargo.lock").read_bytes()).hexdigest(), flush=True)
    command = ["cargo", "test", "--locked"]
    for case in CASES:
        command.extend(["--test", case])
    output = subprocess.check_output(command, text=True, cwd=temp)
    print(output, flush=True)
    counts = re.findall(r"^test result: ok\. (\d+) passed", output, re.MULTILINE)
    if len(counts) != len(CASES) or "0" in counts:
        raise ValueError(f"missing consumer tests: {counts}")
    tests = sorted(re.findall(r"^test (\S+) \.\.\. ok$", output, re.MULTILINE))
    if len(tests) != sum(map(int, counts)):
        raise ValueError("test count mismatch")
    return tests


def compare(temp, version, archive):
    names = []
    for location, source in [("candidate", archive), ("registry", None)]:
        workspace = temp / location
        workspace.mkdir()
        package = consumer(workspace, version, source)
        names.append(verify(workspace, version, package))
    if names[0] != names[1]:
        raise ValueError("consumer test names differ")
    print("identical consumer tests", len(names[0]))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("version")
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--registry", action="store_true")
    mode.add_argument("--package", type=Path)
    mode.add_argument("--compare", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="independent-ui-") as directory:
        root = Path(directory)
        os.environ["CARGO_TARGET_DIR"] = str(root / "target")
        os.environ["CARGO_PROFILE_TEST_DEBUG"] = "0"
        if args.compare:
            compare(root, args.version, args.compare)
        else:
            verify(root, args.version, consumer(root, args.version, args.package))
