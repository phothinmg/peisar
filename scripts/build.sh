#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

FLAG="$1"
NAPI_BUILD="scripts/napi_build.sh"
WASM_BUILD="scripts/wasm_build.sh"

if [[ "$FLAG" == "test" ]]; then
	bash "$NAPI_BUILD" "$FLAG"
	bash "$WASM_BUILD" "$FLAG"
	echo "Finished build for test"
elif [[ "$FLAG" == "pkg" ]]; then
	bash "$NAPI_BUILD" "$FLAG"
	bash "$WASM_BUILD" "$FLAG"
	# Write gitHead
	node -e "
const fs = require('fs');
const pkg = require('./package.json');
try {
  pkg.gitHead = require('child_process').execSync('git rev-parse HEAD').toString().trim();
  fs.writeFileSync('./package.json', JSON.stringify(pkg, null, 2));
  console.log('Successfully added gitHead:', pkg.gitHead);
} catch (e) {
  console.error('Failed to read git HEAD or write package.json', e);
}
"

	# Format package.json
	npx oxfmt --write package.json

	echo "Finished build for publish"
else
	echo "Unknown cli flag $FLAG"
	exit 1
fi
