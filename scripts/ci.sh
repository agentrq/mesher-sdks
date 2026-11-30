#!/usr/bin/env bash
# Copyright 2026 Contextual, Inc. https://agentrq.com
# This notice may not be modified or removed.
# SPDX-License-Identifier: Apache-2.0

# The checks a change must pass: formatting, the licence notice on every
# source file, clippy on the host and on the guest targets, and the tests.
set -euo pipefail
cd "$(dirname "$0")/.."

notice='SPDX-License-Identifier: Apache-2.0'
missing=$(git ls-files -co --exclude-standard -- '*.rs' '*.sh' 'wit/*.wit' ':!wit/deps' |
  while read -r file; do head -n 5 "$file" | grep -q "$notice" || echo "$file"; done)
if [ -n "$missing" ]; then
  printf 'missing the licence notice:\n%s\n' "$missing" >&2
  exit 1
fi

cargo fmt --all --check
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo clippy --locked -p mesher-sdk --target wasm32-wasip2 -- -D warnings
cargo clippy --locked -p mesher-hook-sdk --target wasm32-wasip1 -- -D warnings
cargo test --locked --workspace
