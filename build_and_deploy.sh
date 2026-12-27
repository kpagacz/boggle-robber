#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"

./compile.sh
./deploy_to_ec2.sh
