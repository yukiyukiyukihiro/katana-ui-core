#!/usr/bin/env bash
set -euo pipefail
source_sha="${SOURCE_SHA}"
if [[ ! "${source_sha}" =~ ^[0-9a-f]{40}$ ]]; then
  echo "source_sha must be a lowercase 40-character commit SHA" >&2
  exit 2
fi
git fetch --no-tags origin "${source_sha}"
test "$(git rev-parse FETCH_HEAD)" = "${source_sha}"
python3 scripts/coverage/measure-strict-coverage.py \
  --source-repo "${GITHUB_WORKSPACE}" \
  --source-sha "${source_sha}" \
  --work-root "${RUNNER_TEMP}/kuc-v072-strict-coverage" \
  --build-jobs 2 \
  --settings 2,4 \
  --replicates 1
