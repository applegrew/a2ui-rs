#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

# shellcheck disable=SC1090
if [ -s "$HOME/.nvm/nvm.sh" ]; then
  # shellcheck source=/dev/null
  source "$HOME/.nvm/nvm.sh"
fi

cargo run -q -p a2ui-core --example interop_messages > interop/messages.json

cd interop/a2ui-web-core
if [ ! -d node_modules ]; then
  npm install --silent
fi
node check.mjs
