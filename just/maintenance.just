# 同じ静的検査を重ねず、一つの依存グラフで局所証跡を生成する。
local-verification-pipeline: _verified-guardrails egui-adapter-contract native-ime-contract overlay-lifecycle-lint menu-button-contract

# 有効期限と環境も照合する。長いビルドより先に直前の署名コミットを確認する。
_verified-guardrails:
    #!/usr/bin/env bash
    set -euo pipefail
    # Git 本体と同じコマンド探索順序で照合し、再実行時にも同じ環境を使う。
    git_exec="$(git --exec-path)"
    if [[ "${PATH%%:*}" != "$git_exec" ]]; then export PATH="$git_exec:$PATH"; fi
    if python3 scripts/hooks/full_guard_receipt.py --repo "{{REPO_ROOT}}" verify --commit HEAD; then
      echo "Reused full pre-commit guard for the same tree and environment"
    else
      unset KUC_GUARDRAILS_SCOPE
      just kuc-guardrails
    fi

# 実終了結果から証跡を作り、sourceに結び付けて保存する。
release-local-verification:
    {{PROXY}}python3 scripts/release/local_candidate.py

# 新規候補で全量検査も行い、同じ署名対象に macOS の検査結果を含める。
release-verified-check:
    {{PROXY}}python3 scripts/release/local_candidate.py --release {{quote(VERSION)}}

# workflowだけの変更は同等証跡と設定検査を再確認する。
release-refresh-verification:
    {{PROXY}}python3 scripts/release/verification_state.py refresh

# PRを変更せず、不足している工程条件を調べる。
release-state pr:
    {{PROXY}}python3 scripts/release/verification_state.py inspect --repository {{quote(RELEASE_REPO)}} --pr-number {{quote(pr)}}

# Sweep old build artifacts locally (older than 7 days)
sweep:
    @{{CARGO_GUARD}} clean -- {{CARGO_TOOL}} sweep --time 7

# Remove build artifacts
clean:
    {{CARGO_GUARD}} clean -- {{CARGO_TOOL}} clean

# Update dependency crates to latest compatible versions
update-safe:
    {{RTK_CMD}}cargo update

# Upgrade all dependency requirements, then update Cargo.lock
update:
    {{RTK_CMD}}cargo upgrade -i
    {{RTK_CMD}}cargo update

# Verify VERSION follows the published release line
release-target-check:
    bash scripts/release/verify-version.sh "{{VERSION}}"
    GH_TOKEN="${GH_TOKEN:-$(gh auth token 2>/dev/null || true)}" python3 scripts/release/verify-release-target.py --target-version "{{VERSION}}" --repo "{{RELEASE_REPO}}"

# Show recent Release workflow runs
release-status:
    gh run list --repo {{RELEASE_REPO}} --workflow Release --limit 5

# Show only KUC coverage cache volumes, including stopped-container references.
coverage-volume-preview:
    python3 scripts/coverage/volumes.py preview

# Refuse cleanup while a guarded Cargo/coverage run is active.
coverage-volume-clean:
    {{CARGO_GUARD}} clean -- python3 scripts/coverage/volumes.py remove-unused

# Real Docker regression with uniquely named disposable volumes.
coverage-volume-test:
    {{CARGO_GUARD}} run -- python3 scripts/coverage/test_volumes_docker.py
