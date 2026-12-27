"""署名済みの Mac 検査が別の候補や別 OS に流用されないことを検査する。"""
from copy import deepcopy
from datetime import datetime, timedelta, timezone
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent / "release"))
import local_candidate as local
from mac_admission import OWNER_ID, REPOSITORY_ID, authorized, mac_scope
from mac_evidence import coverage, execution_digest, fingerprint, release_command
from verification_state_configured_executable_identity import cargo_context
from verification_state_context_digest import context_digest
from verification_state_refreshed_receipt_matches_full_gate import manifest_reuse_mode

BRANCH = "release/v1.2.3"
BASE = "a" * 40
HEAD = "b" * 40
NOW = datetime.now(timezone.utc)
CONTEXT = cargo_context(Path.cwd())
MACHINE = {"host": "aarch64-apple-darwin", "rust": "stable", "cargo": "stable", "execution": execution_digest(CONTEXT)}


def passed(step):
    return dict(name=step[0], command=list(step[1]), exit_code=0,
                started_at=(NOW - timedelta(seconds=90)).isoformat(), finished_at=NOW.isoformat())


def record():
    manifest = {"Cargo.lock": "a" * 64}
    context = dict(deepcopy(CONTEXT), platform="darwin")
    proof = dict(schema=1, machine=MACHINE.copy(), inputs=fingerprint(manifest),
                 environment=context_digest(context), base=BASE, branch=BRANCH, candidate=None)
    return dict(apple_silicon=proof, local_context=context, environment_digest=context_digest(context),
                tracked_input_manifest=manifest, verification_mode="full",
                pipeline=[passed(local.APPROVED_PIPELINE)])


class MacProof(unittest.TestCase):
    def test_different_cargo_settings_reject_internally_consistent_results(self):
        for key, value in (
            ("cargo_profile_test_debug_assertions", "false"), ("cargo_profile_test_overflow_checks", "false"),
            ("cargo_profile_dev_opt_level", "3"), ("cargo_configuration", [{"sha256": "changed"}]),
            ("configured_executables", {"RUSTC_WRAPPER": "changed"}), ("cargo_overrides_digest", "changed"),
            ("CARGO_BUILD_TARGET", "x86_64-apple-darwin"), ("RUSTFLAGS", "-Cdebug-assertions=no"),
            ("CARGO_ENCODED_RUSTFLAGS", "-Coverflow-checks=no"),
        ):
            with self.subTest(setting=key):
                p = record()
                context = p["local_context"]
                (context["environment_values"] if key.isupper() else context)[key] = value
                proof = p["apple_silicon"]
                proof["environment"] = p["environment_digest"] = context_digest(context)
                self.assertIsNone(coverage(p, MACHINE, BASE, BRANCH, NOW))
                proof["machine"]["execution"] = execution_digest(context)
                proof["candidate"] = passed(release_command("v1.2.3"))
                self.assertIsNone(coverage(p, MACHINE, BASE, BRANCH, NOW))

    def test_contracts_do_not_replace_unexecuted_workspace_checks(self):
        payload = record()
        self.assertEqual(coverage(payload, MACHINE, BASE, BRANCH, NOW), "contracts")
        proof = payload["apple_silicon"]
        proof["candidate"] = passed(release_command("v1.2.3"))
        self.assertEqual(coverage(payload, MACHINE, BASE, BRANCH, NOW), "matrix")
        for key, value in (("exit_code", False), ("exit_code", 1), ("command", ["just", "check"]),
                           ("started_at", (NOW + timedelta(minutes=1)).isoformat())):
            bad = deepcopy(payload)
            bad["apple_silicon"]["candidate"][key] = value
            self.assertIsNone(coverage(bad, MACHINE, BASE, BRANCH, NOW))

    def test_stale_environment_changed_input_and_wrong_scope_are_rejected(self):
        p = record()
        self.assertIsNone(coverage(p, MACHINE, BASE, BRANCH, NOW + timedelta(days=1)))
        for machine in (None, dict(MACHINE, rust="different"), dict(MACHINE, host="x86_64")):
            self.assertIsNone(coverage(p, machine, BASE, BRANCH))
        for k, value in (("verification_mode", "documentation"), ("environment_digest", "bad"),
                         ("tracked_input_manifest", {}), ("pipeline", []), ("apple_silicon", None)):
            self.assertIsNone(coverage(dict(p, **{k: value}), MACHINE, BASE, BRANCH))
        self.assertIsNone(coverage(p, MACHINE, HEAD, BRANCH))
        self.assertIsNone(coverage(p, MACHINE, BASE, "release/v2.0.0"))

    def test_ci_uses_current_pr_parent_owner_signature_and_exact_revision(self):
        owner = {"id": OWNER_ID}
        repo = {"id": REPOSITORY_ID, "owner": owner}
        pr = dict(number=5, draft=False, state="open", head=dict(ref=BRANCH, sha=HEAD, repo=repo),
                  base=dict(ref="master", sha=BASE, repo=repo))
        commit = dict(sha=HEAD, author=owner, committer=owner, parents=[dict(sha=BASE)],
                      commit={"verification": dict(verified=True, reason="valid")})
        self.assertTrue(authorized(pr, commit, 5, BASE, HEAD, BRANCH))
        for key, value in (("draft", True), ("number", 4), ("state", "closed"),
                           ("head", dict(pr["head"], repo=dict(id=1))),
                           ("base", dict(pr["base"], sha=HEAD))):
            self.assertFalse(authorized(dict(pr, **{key: value}), commit, 5, BASE, HEAD, BRANCH))
        for key, value in (("parents", []), ("sha", BASE), ("committer", dict(id=1)),
                           ("commit", {"verification": dict(verified=False)})):
            self.assertFalse(authorized(pr, dict(commit, **{key: value}), 5, BASE, HEAD, BRANCH))

    def test_missing_or_unavailable_receipt_runs_actual_checks(self):
        from types import SimpleNamespace
        args = SimpleNamespace(runner="macos-latest", github_output="job", workflow="ci", repo=Path.cwd())
        with patch("mac_admission.check", side_effect=KeyError("missing")) as check:
            for runner in ("windows-latest", "ubuntu-24.04"):
                args.runner = runner
                self.assertIsNone(mac_scope(args))
            check.assert_not_called()
            args.runner = "macos-latest"
            self.assertIsNone(mac_scope(args))
            check.assert_called_once()


class LocalSelection(unittest.TestCase):
    def test_unmapped_source_or_dependency_change_requires_full(self):
        old = {"lib.rs": "a" * 64, "docs/guide.md": "b" * 64}
        for name in ("lib.rs", "Cargo.lock", ".cargo/config.toml", "tests/app.rs"):
            self.assertEqual(manifest_reuse_mode(old, {**old, name: "c" * 64}), "full")
        self.assertEqual(manifest_reuse_mode(old, old), "exact")
        self.assertEqual(manifest_reuse_mode(old, {**old, "docs/guide.md": "c" * 64}), "documentation")

    def test_same_inputs_require_accepted_receipt_and_identical_context(self):
        p = record()
        with tempfile.TemporaryDirectory() as td:
            path = Path(td) / "candidate.json"
            path.write_text(json.dumps(p))
            with (patch.object(local.state, "tracked_input_manifest", return_value=p["tracked_input_manifest"]),
                  patch.object(local, "refreshed_receipt_matches_full_gate", return_value=True),
                  patch.object(local.state, "verify_local_receipt") as verify):
                flags = dict(receipt_valid=True, pipeline_passed=True, documentation_passed=True,
                             local_context_matches=True, worktree_clean=True, input_digest_matches=True)
                verify.return_value = flags
                self.assertEqual(local.selection(Path(td), path), "exact")
                for key in flags:
                    verify.return_value = dict(flags, **{key: False})
                    self.assertEqual(local.selection(Path(td), path), "full")
                for status in (False, 1):
                    p["pipeline"][0]["exit_code"] = status
                    path.write_text(json.dumps(p))
                    self.assertEqual(local.selection(Path(td), path), "full")


    def test_native_and_matrix_results_take_distinct_ci_paths(self):
        from types import SimpleNamespace
        import ci_head_reuse_main as entry
        with tempfile.TemporaryDirectory() as folder:
            output = Path(folder) / "out"
            for workflow, scope, expected in [
                ("native-ime-contract.yml", "contracts", "true"),
                ("test-and-build.yml", "contracts", "false"),
                ("test-and-build.yml", "matrix", "true"),
            ]:
                args = SimpleNamespace(workflow=workflow, runner="macos-latest", github_output=output,
                                       head_sha=HEAD, pr_number=5)
                output.write_text("")
                with (patch("argparse.ArgumentParser.parse_args", return_value=args),
                      patch("mac_admission.mac_scope", return_value=scope)):
                    self.assertEqual(entry.main(), 0)
                self.assertEqual(output.read_text().splitlines(), [f"reuse={expected}", "mac_contracts=true"])


class SelectionProtocol(unittest.TestCase):
    def test_exact_doc_and_product_changes_have_different_execution_sets(self):
        from cases_receipt_refresh_subprocess.configuration_log import git, run
        from cases_receipt_refresh_subprocess.isolated_protocol_repository import IsolatedProtocolRepository
        with IsolatedProtocolRepository() as f:
            def execute(mode):
                result = run([str(f.darwin_python), "scripts/release/local_candidate.py"], f.repo, f.environment)
                self.assertIn("mode=" + mode, result.stdout)
                return f.log.read_text().splitlines()

            def commit():
                git(f.repo, "add", ".")
                git(f.repo, "commit", "-m", "candidate")

            original = execute("full")
            commit()
            self.assertEqual(execute("exact"), original)
            guide = f.repo / "docs/guide.md"
            guide.parent.mkdir(exist_ok=True)
            guide.write_text("updated")
            commit()
            updated = execute("documentation")
            self.assertEqual(updated.count("pipeline"), 1)
            self.assertEqual(len(updated) - len(original), 3)
            commit()
            self.assertEqual(execute("exact"), updated)
            (f.repo / "src/product.rs").write_text("pub fn different() {}")
            commit()
            self.assertEqual(execute("full").count("pipeline"), 2)


if __name__ == "__main__":
    unittest.main()
