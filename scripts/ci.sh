#!/usr/bin/env bash
# Copyright 2026 Contextual, Inc. https://mesher.sh
# This notice may not be modified or removed.
# SPDX-License-Identifier: Apache-2.0

# The checks a change must pass: the licence notice on every source file,
# formatting, clippy on the host and on the guest targets, the tests, and
# cargo deny (deny.toml: advisories, licences, bans, sources).
# .github/workflows/ci.yml and license-review.yml run the same jobs.
#
#   scripts/ci.sh              every job
#   scripts/ci.sh fmt clippy   only those (notice fmt clippy test deny)
set -euo pipefail
cd "$(dirname "$0")/.."

job_notice() {
  local mark='SPDX-License-Identifier: Apache-2.0' missing
  missing=$(git ls-files -co --exclude-standard -- '*.rs' '*.sh' 'wit/*.wit' ':!wit/deps' |
    while read -r file; do head -n 5 "$file" | grep -q "$mark" || echo "$file"; done)
  if [ -n "$missing" ]; then
    printf 'missing the licence notice:\n%s\n' "$missing" >&2
    return 1
  fi
}

job_fmt() {
  cargo fmt --all --check
}

job_clippy() {
  cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
  cargo clippy --locked -p mesher-sdk --target wasm32-wasip2 -- -D warnings
  cargo clippy --locked -p mesher-hook-sdk -p mesher-hook-generic --target wasm32-wasip1 -- -D warnings
}

job_test() {
  cargo test --locked --workspace
}

job_deny() {
  cargo deny --locked check
}

jobs=("$@")
[ ${#jobs[@]} -gt 0 ] || jobs=(notice fmt clippy test deny)
for job in "${jobs[@]}"; do
  case "$job" in
  notice | fmt | clippy | test | deny)
    echo "== $job"
    "job_$job"
    ;;
  *)
    echo "unknown job: $job (notice fmt clippy test deny)" >&2
    exit 2
    ;;
  esac
done
