"""同じ入力の合格を再利用し、限定更新または正式な検査で署名対象を生成する。"""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

import verification_state as state
from mac_evidence import bind, release_command
from verification_state_context import APPROVED_PIPELINE, AUDITED_WORKFLOW_READER_SOURCES
from verification_state_context_digest import workflow_reader_sources
from verification_state_latest_review_state import run_pipeline, write_receipt
from verification_state_refreshed_receipt_matches_full_gate import (
    manifest_reuse_mode, refreshed_receipt_matches_full_gate, validate_refresh_inputs,
    workflow_source_audit_fingerprint,
)


def successful(payload):
    steps = payload.get("pipeline")
    if not isinstance(steps, list) or len(steps) != 1 or not isinstance(steps[0], dict):
        return False
    step = steps[0]
    return (
        step.get("name") == APPROVED_PIPELINE[0] and step.get("command") == list(APPROVED_PIPELINE[1])
        and type(step.get("exit_code")) is int and step["exit_code"] == 0
    )


def selection(repo, receipt):
    try:
        payload = json.loads(receipt.read_text(encoding="utf-8"))
        if not isinstance(payload, dict) or not successful(payload):
            return "full"
        previous = payload["tracked_input_manifest"]
        current = state.tracked_input_manifest(repo)
        mode = manifest_reuse_mode(previous, current)
        if mode == "full" or not refreshed_receipt_matches_full_gate(payload, previous):
            return "full"
        if mode == "exact":
            flags = state.verify_local_receipt(repo, receipt)
            return "exact" if state.local_accepted(flags) else "full"
        if mode == "configuration" and (
            workflow_reader_sources(repo) != AUDITED_WORKFLOW_READER_SOURCES
            or payload["workflow_source_audit_fingerprint"] != workflow_source_audit_fingerprint(repo)
        ):
            return "full"
        if mode not in {"scoped-non-product", "documentation", "configuration"}:
            return "full"
        if payload["environment_digest"] != state.environment_digest(repo):
            return "full"
        if mode != "scoped-non-product":
            validate_refresh_inputs(payload, current, state.environment_digest(repo), mode)
        return mode
    except (OSError, ValueError, KeyError, TypeError, AttributeError):
        return "full"


def candidate(repo, version=None):
    if not state.worktree_clean(repo):
        raise ValueError("local verification requires a clean worktree")
    head = state.git_head(repo)
    receipt = repo / state.RECEIPT_RELATIVE
    mode = "full" if version else selection(repo, receipt)
    print(f"local verification mode={mode}", flush=True)
    if mode == "exact":
        return
    with tempfile.TemporaryDirectory() as directory:
        proof = Path(directory) / "local.json"
        if mode == "full":
            before = state.environment_digest(repo)
            payload = state.produce(repo, proof)
            if not successful(payload) or not state.documentation_results_passed(payload["documentation_results"]):
                raise ValueError("local verification failed")
            release = run_pipeline(repo, release_command(version)) if version else None
            if release and release["exit_code"] != 0:
                raise ValueError("release check failed")
            if before != state.environment_digest(repo):
                raise ValueError("toolchain changed during verification")
            bind(repo, payload, release)
            write_receipt(proof, payload)
        else:
            proof.write_bytes(receipt.read_bytes())
            subprocess.run(
                ["rtk", "proxy", "python3", "scripts/release/verification_state.py",
                 "--receipt", str(proof), "refresh"], cwd=repo, check=True,
            )
            payload = json.loads(proof.read_text(encoding="utf-8"))
            payload.pop("apple_silicon", None)
        if head != state.git_head(repo) or not state.local_accepted(state.verify_local_receipt(repo, proof)):
            raise ValueError("candidate inputs changed or verification incomplete")
        write_receipt(receipt, payload)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--release")
    candidate(Path.cwd(), parser.parse_args().release)
