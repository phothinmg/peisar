#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$repo_root"

# 1. Generate JS/TS bindings and browser entrypoints
npx napi build --platform --config-path napi.config.json

# 2. Lint and format generated JS files
npx oxlint index.js browser.js peisar.wasi-browser.js
npx oxfmt --write index.js index.d.ts browser.js peisar.wasi-browser.js

# 3. Remove local host .node binary
rm -f peisar.*.node

# 4. Write gitHead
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

# 5. Format package.json
npx oxfmt --write package.json

echo "Finished Build"
