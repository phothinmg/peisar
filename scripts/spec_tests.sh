#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

is_valid=true


TEST_DIR="__test__"
COMMON_MARK_TEST="$TEST_DIR/common_mark.test.js"
GFM_TEST="$TEST_DIR/gfm_spec.test.js"
DES_DIR="$TEST_DIR/peisar-core"



# Build Peisar Core

[ -d "$DES_DIR" ] && rm -rf "$DES_DIR"

npx napi build --platform --features npm --config-path napi.config.json --output-dir "$DES_DIR"

# Testing Rust Surface
# For Commonmark Spec
cargo test --test common_mark
# For GFM Spec
cargo test --test gfm
sleep 2
# Testing NodeJS Surface
# For Commonmark Spec
node --test "$COMMON_MARK_TEST"
# For GFM Spec
node --test "$GFM_TEST"
echo "All spec tests are passed!!!"
exit 0
