#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

FLAG="$1"
# TESTS
TEST_DIR="__test__"
TEST_DES_DIR="$TEST_DIR/peisar-core"
TEST_MJS_FILE="$TEST_DES_DIR/index.mjs"
TEST_D_CTS_FILE="$TEST_DES_DIR/index.d.cts"
TEST_D_MTS_FILE="$TEST_DES_DIR/index.d.mts"
TEST_PACKAGE_JSON_FILE="$TEST_DES_DIR/package.json"
# Main Package
PKG_MJS_FILE="index.mjs"
PKG_D_CTS_FILE="index.d.cts"
PKG_D_MTS_FILE="index.d.mts"

if [[ "$FLAG" == "test" ]]; then
	# Remove old test dir if it exists
	[ -d "$TEST_DES_DIR" ] && rm -rf "$TEST_DES_DIR"
	# build napi-rs
	npx napi build --release --platform --js index.cjs --dts index.d.cts --features npm --config-path napi.config.json --output-dir "$TEST_DES_DIR"
	# write index.mjs
	cat <<'EOF' >"$TEST_MJS_FILE"
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const nativeBinding = require("./index.cjs");
export const Mark = nativeBinding.Mark;
export const MarkAst = nativeBinding.MarkAst;
export const TaskState = nativeBinding.TaskState;
EOF
	# copy declaration file
	cp "$TEST_D_CTS_FILE" "$TEST_D_MTS_FILE"
	# write package.json
	cat <<'EOF' >"$TEST_PACKAGE_JSON_FILE"
{
  "name": "peisar-core",
  "type": "module",
  "main": "index.cjs",
  "types": "index.d.cts",
  "module": "index.mjs",
  "exports": {
    ".": {
      "require": {
        "types": "./index.d.cts",
        "default": "./index.cjs"
      },
      "import": {
        "types": "./index.d.mts",
        "default": "./index.mjs"
      }
    }
  }
}
EOF
	echo "Finished napi-rs build for test"
elif [[ "$FLAG" == "pkg" ]]; then
	# build napi-rs
	npx napi build --release --platform --js index.cjs --dts index.d.cts --features npm --config-path napi.config.json
	# write index.mjs
	cat <<'EOF' >"$PKG_MJS_FILE"
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const nativeBinding = require("./index.cjs");
export const Mark = nativeBinding.Mark;
export const MarkAst = nativeBinding.MarkAst;
export const TaskState = nativeBinding.TaskState;
EOF
	# copy declaration file
	cp "$PKG_D_CTS_FILE" "$PKG_D_MTS_FILE"
	#  Lint and format generated JS files
	npx oxlint index.cjs index.mjs index.d.cts index.d.mts
	npx oxfmt --write index.cjs index.mjs index.d.cts index.d.mts
	# remove binary file
	rm -f peisar.*.node
	echo "Finished napi-rs build for publish"
else
	echo "Unknown cli flag $FLAG"
	exit 1
fi
