#!/bin/bash
# Manual deploy of the binaries built by compile.sh. Pushing to main normally
# does this through GitHub Actions.
set -euo pipefail
cd "$(dirname "$0")"

INST="52.59.249.245"
IDENTITY="$HOME/.ssh/WjazdDoCentraliKurwa"
TARGET="target/aarch64-unknown-linux-gnu/release"

tar -czf - -C "$PWD/heist/$TARGET" heist -C "$PWD/getaway/$TARGET" getaway |
  ssh -i "$IDENTITY" "ubuntu@$INST" sudo /usr/local/sbin/boggle-deploy
