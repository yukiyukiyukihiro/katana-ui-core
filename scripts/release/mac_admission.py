"""現PRの所有者が署名した同一ツリーの実行結果だけを許可する。"""
import json
import os
from pathlib import Path
import re
import subprocess
import sys

from ci_head_reuse_command import command, github
from mac_evidence import coverage, host
from verification_state_context import RECEIPT_RELATIVE
from verification_state_verify_local_receipt import local_accepted, verify_local_receipt

REPOSITORY_ID = 1233793465
OWNER_ID = 58550284


def authorized(pr, commit, number, base, head, branch):
    return (
        pr["state"] == "open" and pr["draft"] is False and pr["number"] == number
        and pr["base"]["repo"]["id"] == pr["head"]["repo"]["id"] == REPOSITORY_ID
        and pr["base"]["repo"]["owner"]["id"] == OWNER_ID
        and pr["base"]["ref"] == "master" and pr["head"]["ref"] == branch
        and re.fullmatch(r"release/v\d+\.\d+\.\d+", branch) is not None
        and pr["base"]["sha"] == base and pr["head"]["sha"] == head
        and commit["sha"] == head and [p["sha"] for p in commit["parents"]] == [base]
        and commit["committer"]["id"] == commit["author"]["id"] == OWNER_ID
        and commit["commit"]["verification"]["verified"] is True
        and commit["commit"]["verification"]["reason"] == "valid"
    )


def check(args, repo):
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())
    base = event["pull_request"]["base"]["sha"]
    branch = event["pull_request"]["head"]["ref"]
    head = args.head_sha
    if not (
        os.environ.get("GITHUB_EVENT_NAME") == "pull_request"
        and event["repository"]["id"] == REPOSITORY_ID
        and event["repository"]["full_name"] == args.repository
        and event["number"] == args.pr_number
        and event["pull_request"]["head"]["sha"] == head
        and os.environ["GITHUB_SHA"] == args.tested_sha
        and command("git", "rev-parse", "HEAD", cwd=repo) == args.tested_sha
        and command("git", "rev-parse", "HEAD^{tree}", cwd=repo)
        == command("git", "rev-parse", f"{head}^{{tree}}", cwd=repo)
    ):
        return None
    name = f"repos/{args.repository}"
    pr = github(f"{name}/pulls/{args.pr_number}", cwd=repo)
    commit = github(f"{name}/commits/{head}", cwd=repo)
    if not authorized(pr, commit, args.pr_number, base, head, branch):
        return None
    path = repo / RECEIPT_RELATIVE
    flags = verify_local_receipt(repo, path, require_context=False)
    if not local_accepted(flags, require_context=False) or not flags.get("tracked_input_manifest_matches"):
        return None
    return coverage(json.loads(path.read_text()), host(repo), base, branch)


def mac_scope(args):
    if args.runner != "macos-latest" or not args.github_output or not args.workflow:
        return None
    try:
        return check(args, args.repo.resolve())
    except (OSError, KeyError, IndexError, TypeError, ValueError, subprocess.CalledProcessError) as error:
        print(f"macOS evidence unavailable ({type(error).__name__}); running checks", file=sys.stderr)
        return None
