"""署名対象のローカル検査結果を、実行した検査ごとに識別する。"""
from datetime import datetime, timedelta, timezone
import hashlib
import json
from pathlib import Path
import platform

from verification_state_context import APPROVED_PIPELINE
from verification_state_configured_executable_identity import cargo_context
from verification_state_context_digest import command_output, receipt_environment_matches_context


def release_command(version):
    return ("candidate", ("rtk", "proxy", "just", f"VERSION={version}", "storybook-check", "release-check"))


def fingerprint(manifest):
    return hashlib.sha256(json.dumps(manifest, sort_keys=True).encode()).hexdigest()


def execution_digest(context):
    # ツールチェーンの実体と Cargo 設定は比較し、配置先と並列数は比較しない。
    settings = {key: value for key, value in context.items()
                if key not in {"platform", "tools", "python", "python_executable"}}
    settings["environment_values"] = {
        key: value for key, value in context["environment_values"].items()
        if key not in {"CARGO_HOME", "CARGO_TARGET_DIR", "CARGO_BUILD_JOBS", "RUSTUP_TOOLCHAIN"}
    }
    return fingerprint(settings)


def host(repo: Path):
    if platform.system() != "Darwin" or platform.machine() != "arm64":
        return None
    rust = command_output(repo, "rustc", "-vV")
    if "host: aarch64-apple-darwin" not in rust.splitlines():
        return None
    return {
        "host": "aarch64-apple-darwin",
        "rust": rust,
        "cargo": command_output(repo, "cargo", "--version").strip(),
        "execution": execution_digest(cargo_context(repo)),
    }


def passed(record, expected, now):
    if not isinstance(record, dict):
        return False
    start = datetime.fromisoformat(record["started_at"])
    end = datetime.fromisoformat(record["finished_at"])
    return (
        record["name"] == expected[0] and record["command"] == list(expected[1])
        and type(record["exit_code"]) is int and record["exit_code"] == 0
        and now - timedelta(hours=24) <= start <= end <= now + timedelta(minutes=2)
    )


def bind(repo, payload, candidate):
    machine = host(repo)
    if not machine:
        return
    payload["apple_silicon"] = {
        "schema": 1,
        "base": command_output(repo, "git", "rev-parse", "HEAD^").strip(),
        "branch": command_output(repo, "git", "branch", "--show-current").strip(),
        "inputs": fingerprint(payload["tracked_input_manifest"]),
        "environment": payload["environment_digest"],
        "machine": machine,
        "candidate": candidate,
    }


def coverage(payload, machine, base, branch, now=None):
    """通常の証跡は native・fmt・AST・raster。配布前検査も通した場合のみ全体を扱う。"""
    now = now or datetime.now(timezone.utc)
    proof = payload.get("apple_silicon")
    if not machine or not isinstance(proof, dict):
        return None
    if not (
        type(proof["schema"]) is int and proof["schema"] == 1 and proof["machine"] == machine
        and proof["branch"] == branch and proof["base"] == base
        and machine["execution"] == execution_digest(payload["local_context"])
        and proof["inputs"] == fingerprint(payload["tracked_input_manifest"])
        and proof["environment"] == payload["environment_digest"]
        and receipt_environment_matches_context(payload)
        and payload["local_context"]["platform"] == "darwin"
        and payload["verification_mode"] == "full"
        and len(payload["pipeline"]) == 1 and passed(payload["pipeline"][0], APPROVED_PIPELINE, now)
    ):
        return None
    candidate = proof["candidate"]
    if candidate is None:
        return "contracts"
    version = branch.removeprefix("release/")
    return "matrix" if passed(candidate, release_command(version), now) else None
