#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"

if ! command -v cross >/dev/null; then
  echo "cross is not installed. Please install cross first." >&2
  exit 1
fi

for app in heist getaway; do
  (cd "$app" && cross build --release --locked --target aarch64-unknown-linux-gnu)
done
