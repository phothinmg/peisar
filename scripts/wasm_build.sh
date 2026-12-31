#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

FLAG="$1"
# TESTS
TEST_DIR="__test__"
TEST_DES_DIR="$TEST_DIR/peisar-wasm"
TEST_PACKAGE_JSON_FILE="$TEST_DES_DIR/package.json"
TEST_GIT_IGNORE_FILE="$TEST_DES_DIR/.gitignore"
TEST_LICENSE_FILE="$TEST_DES_DIR/LICENSE"
TEST_README_FILE="$TEST_DES_DIR/README.md"

# Main Package
PKG_DES_DIR="wasm"
PKG_PACKAGE_JSON_FILE="$PKG_DES_DIR/package.json"
PKG_GIT_IGNORE_FILE="$PKG_DES_DIR/.gitignore"
PKG_LICENSE_FILE="$PKG_DES_DIR/LICENSE"
PKG_README_FILE="$PKG_DES_DIR/README.md"

if [[ "$FLAG" == "test" ]]; then
	# Remove old test dir if it exists
	[ -d "$TEST_DES_DIR" ] && rm -rf "$TEST_DES_DIR"
	# wasm build
	npx wasm-pack build --out-dir $TEST_DES_DIR --release --target web --features wasm
	# Remove package.json .gitignore LICENSE README.md
	[ -f "$TEST_PACKAGE_JSON_FILE" ] && rm "$TEST_PACKAGE_JSON_FILE"
	[ -f "$TEST_GIT_IGNORE_FILE" ] && rm "$TEST_GIT_IGNORE_FILE"
	[ -f "$TEST_LICENSE_FILE" ] && rm "$TEST_LICENSE_FILE"
	[ -f "$TEST_README_FILE" ] && rm "$TEST_README_FILE"
	# write package.json
	cat <<'EOF' >"$TEST_PACKAGE_JSON_FILE"
{
  "name": "peisar-wasm",
  "type": "module",
  "main": "peisar.js",
  "types": "peisar.d.ts"
}
EOF
	echo "Finished wasm build for test"
elif [[ "$FLAG" == "pkg" ]]; then
	# wasm build
	npx wasm-pack build --out-dir $PKG_DES_DIR --release --target web --features wasm
	# Remove package.json .gitignore LICENSE README.md
	[ -f "$PKG_PACKAGE_JSON_FILE" ] && rm "$PKG_PACKAGE_JSON_FILE"
	[ -f "$PKG_GIT_IGNORE_FILE" ] && rm "$PKG_GIT_IGNORE_FILE"
	[ -f "$PKG_LICENSE_FILE" ] && rm "$PKG_LICENSE_FILE"
	[ -f "$PKG_README_FILE" ] && rm "$PKG_README_FILE"
	echo "Finished wasm build for publish"
else
	echo "Unknown cli flag $FLAG"
	exit 1
fi
