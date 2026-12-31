#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

FLAG="$1"
TEST_DIR="__test__"
NAPI_TEST_DIR="$TEST_DIR/peisar-core"
WASM_TEST_DIR="$TEST_DIR/peisar-wasm"
COMMON_MARK_TEST="$TEST_DIR/common_mark.test.js"
GFM_TEST="$TEST_DIR/gfm_spec.test.js"
WASM_COMMON_MARK_TEST="$TEST_DIR/wasm-cm.test.js"
WASM_GFM_TEST="$TEST_DIR/wasm-gfm.test.js"
MARK_API_TEST="$TEST_DIR/mark-api.test.js"
WASM_MARK_API_TEST="$TEST_DIR/wasm-mark-api.test.js"

if [[ "$FLAG" == "spec" ]]; then
	npm run build test
	# Testing Rust Surface
	# For Commonmark Spec
	cargo test --test common_mark
	# For GFM Spec
	cargo test --test gfm_spec
	# Testing NodeJS Surface
	# For Commonmark Spec
	node --test "$COMMON_MARK_TEST"
	# For GFM Spec
	node --test "$GFM_TEST"
	# Testing WASM Surface
	# For Commonmark Spec
	node --test "$WASM_COMMON_MARK_TEST"
	# For GFM Spec
	node --test "$WASM_GFM_TEST"
	echo "All spec tests are passed!!!"
	[ -d "$NAPI_TEST_DIR" ] && rm -rf "$NAPI_TEST_DIR"
	[ -d "$WASM_TEST_DIR" ] && rm -rf "$WASM_TEST_DIR"
	exit 0
elif [[ "$FLAG" == "api" ]]; then
	npm run build test
	# Testing Rust Surface
	cargo test --lib
	cargo test --test plugins
	# Testing NodeJS Surface
	node --test "$MARK_API_TEST"
	# Testing WASM Surface
	node --test "$WASM_MARK_API_TEST"
	echo "All api tests are passed!!!"
	[ -d "$NAPI_TEST_DIR" ] && rm -rf "$NAPI_TEST_DIR"
	[ -d "$WASM_TEST_DIR" ] && rm -rf "$WASM_TEST_DIR"
	exit 0
elif [[ "$FLAG" == "all" ]]; then
	npm run build test
	# Testing Rust Surface
	cargo test
	# Testing NodeJS Surface and WASM Surface
	node --test "$TEST_DIR"
	echo "All tests are passed!!!"
	[ -d "$NAPI_TEST_DIR" ] && rm -rf "$NAPI_TEST_DIR"
	[ -d "$WASM_TEST_DIR" ] && rm -rf "$WASM_TEST_DIR"
	exit 0
else
	echo "Unknown cli flag $FLAG"
	exit 1
fi
