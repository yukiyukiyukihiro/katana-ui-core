"""呼び出し側の権限・入力と、実際に利用する Action の固定先を照合する。"""
from pathlib import Path
import re
import unittest

from ci.workflow_source import LOCAL, workflow_source

ROOT = Path(__file__).resolve().parents[1]
WORKFLOWS = ROOT / ".github/workflows"
ACTIONS = ROOT / ".github/actions"
USES = re.compile(r"^ +(?:- )?uses: ([^.].*)$", re.M)


def pins(sources):
    result = {}
    for source in sources:
        for ref in USES.findall(source):
            match = re.fullmatch(r"([\w.-]+/[\w./-]+)@([a-f0-9]{40}) # (\S+)", ref)
            if not match:
                raise ValueError(f"expected commit and version: {ref}")
            repo, sha, tool = match.groups()
            key = (repo, tool if repo == "taiki-e/install-action" else "")
            if result.setdefault(key, sha) != sha:
                raise ValueError(f"inconsistent version: {ref}")
    return result


class WorkflowActions(unittest.TestCase):
    def test_external_actions_use_one_commit_per_tool(self):
        paths = [*WORKFLOWS.glob("*.y*ml"), *ACTIONS.glob("*/action.y*ml")]
        refs = pins(path.read_text() for path in paths)
        self.assertIn(("actions/checkout", ""), refs)
        self.assertIn(("taiki-e/install-action", "cargo-llvm-cov"), refs)

    def test_floating_or_conflicting_version_is_rejected(self):
        prefix = "      - uses: actions/checkout@"
        with self.assertRaisesRegex(ValueError, "expected commit"):
            pins([prefix + "main"])
        with self.assertRaisesRegex(ValueError, "inconsistent"):
            pins([prefix + sha * 40 + " # v1" for sha in "ab"])

    def test_each_local_action_is_checked_out_and_reachable(self):
        visited = set()
        for workflow in WORKFLOWS.glob("*.y*ml"):
            workflow_source(workflow)
            for line in workflow.read_text().splitlines():
                match = LOCAL.fullmatch(line)
                if match:
                    visited.add(match["name"])
        self.assertEqual(visited, {path.parent.name for path in ACTIONS.glob("*/action.yml")})

    def test_checkout_does_not_carry_over_between_jobs(self):
        pre = "  first:\n      - uses: actions/checkout@sha\n"
        for path in [".github", "recovery-tools/.github"]:
            call = f"      - uses: ./{path}/actions/test-matrix\n"
            with self.assertRaisesRegex(ValueError, "missing checkout"):
                workflow_source(WORKFLOWS / "test.yml", lambda _: pre + "  second:\n" + call)
        with self.assertRaisesRegex(ValueError, "missing checkout"):
            workflow_source(WORKFLOWS / "test.yml", lambda _: pre + call)

    def test_only_same_repository_runs_scope_and_only_downstream_waits(self):
        for job in ("test-and-build", "release-preflight", "native-ime-contract"):
            workflow = (WORKFLOWS / f"{job}.yml").read_text()
            wait = "false" if job == "release-preflight" else "true"
            self.assertIn("uses: ./.github/actions/validation-scope\n"
                          "        if: github.event.pull_request.head.repo.full_name == github.repository\n"
                          "        with:\n"
                          f"          wait-for-marker: '{wait}'", workflow)
            self.assertIn("steps.classify.outputs.scope || 'full'", workflow)

    def test_platform_is_passed_by_each_matrix(self):
        for job, step in [("test-and-build", "test-matrix"), ("release-preflight", "native-candidate"),
                          ("release", "recovery-native")]:
            source = (WORKFLOWS / f"{job}.yml").read_text()
            self.assertIn(".github/actions/" + step + "\n        with:\n"
                          "          platform: $" + "{{ matrix.os }}", source)
            self.assertIn("inputs.platform", (ACTIONS / step / "action.yml").read_text())


if __name__ == "__main__":
    unittest.main()
