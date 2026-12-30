# Install shared KatanA AST lint CLI from crates.io
ast-lint-install:
    {{CARGO}} install katana-ast-lint --version ={{KAL_VERSION}} --locked --root {{quote(KAL_ROOT)}}

# Run shared KatanA Rust syntax checks
ast-lint:
    python3 scripts/hooks/file_length.py --all
    python3 scripts/assert-storybook-ui-harness.py
    @test "$({{KAL}} --version)" = "kal {{KAL_VERSION}}" || { echo "Run just ast-lint-install to use kal {{KAL_VERSION}}" >&2; exit 1; }
    {{KAL}} check
    python3 scripts/assert-runtime-macro-length.py
    KAL_BIN={{KAL}} python3 scripts/test-kal-length-gate.py
    python3 scripts/assert-kuc-state-ownership.py
    python3 scripts/assert-kuc-guardrails.py
    python3 scripts/assert-storybook-page-layout.py
    python3 scripts/test_assert_storybook_page_layout.py

# scoped変更でもKUC guard実体とscopeを独立して検証する。
kuc-guardrails-automation:
    python3 scripts/hooks/pre_commit_scope.py --assert automation
    python3 scripts/assert-kuc-guardrails.py
    python3 scripts/test_kuc_guardrails.py
    python3 scripts/release/check-scoped-validation.py --staged --write-staged-proof

kuc-guardrails-documentation:
    python3 scripts/hooks/pre_commit_scope.py --assert documentation
    python3 scripts/assert-kuc-guardrails.py
    python3 scripts/test_kuc_guardrails.py
    python3 scripts/release/check-scoped-validation.py --documentation
    python3 scripts/hooks/docs_scope.py validate --staged

kuc-guardrails-receipt:
    python3 scripts/hooks/pre_commit_scope.py --assert receipt
    python3 scripts/assert-kuc-guardrails.py
    python3 scripts/test_kuc_guardrails.py

_test-verification-state:
    python3 scripts/test_verify_release_target.py
    python3 scripts/test_verify_release_gate.py
    python3 scripts/test_verification_state.py
    python3 scripts/test_review_admission_wait.py
    python3 scripts/test_receipt_refresh.py
    python3 scripts/test_local_candidate.py
    python3 scripts/test_receipt_refresh_subprocess.py
    python3 scripts/test_ci_verification_state.py
    python3 scripts/test_pr_ci_full_gate.py

_test-ui-harness:
    python3 scripts/test_storybook_ui_harness.py
    python3 scripts/test_storybook_ui_harness_public_options.py
    python3 scripts/test_storybook_ui_harness_public_options_feedback.py
    python3 scripts/test_storybook_ui_harness_public_options_specialized.py

_test-ci-policy:
    python3 scripts/test_workflow_actions.py
    python3 scripts/test_coverage_xvfb.py
    python3 scripts/test_core_public_api_neutral.py
    python3 scripts/test_kuc_guardrails.py
    python3 scripts/test_native_ime_contract_ci.py
    python3 scripts/test_assert_v070_recovery.py
    python3 scripts/test_release_validation_scope.py
    python3 scripts/test_metadata_evidence.py
    python3 scripts/test_scoped_ci_contract.py

# Backward-compatible alias for older local workflows
kuw-guardrails: kuc-guardrails

# Verify the registry-safe raster host compiles without GUI runtime dependencies.
raster-host-contract:
    {{CARGO_GUARD}} run -- bash -c 'set -e; {{CARGO_TOOL}} check -p katana-ui-core --no-default-features --features raster-host --locked; CARGO="{{CARGO_TOOL}}" bash scripts/assert-core-dependency-boundary.sh; bash scripts/assert-core-public-api-neutral.sh'
    {{CARGO}} test -p katana-ui-core --locked --no-default-features --test tab_close_confirmation_contract --test tab_surface_contract
    {{CARGO}} test -p katana-ui-core --locked --no-default-features --features raster-host --test raster_tab_surface_contract --test raster_table_layout_contract --test raster_table_span_contract

# Install repository-local git hooks
install-hooks:
    bash scripts/install-git-hooks.sh

# Run hook policy validation fixtures.
hook:
    python3 scripts/test_hook_policy.py

ui-separation-contract:
    python3 scripts/ui_boundaries_runner.py
    python3 scripts/ui_boundaries/cargo_boundary_check.py --run-cargo "{{REPO_ROOT}}" --trees-dir tmp/verification/ui-boundaries
    python3 scripts/diagnostics_coverage/test_check.py
    python3 scripts/diagnostics_coverage/run_impacted.py
    python3 scripts/temp_history/test_recover.py
    python3 scripts/ui_comparison/test_snapshot.py
    python3 scripts/temp_lifetime/check.py --self-test
    {{CARGO_GUARD}} run -- python3 scripts/verify_test_lifetime.py
