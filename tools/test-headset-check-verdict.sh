#!/bin/bash
# The rules `make headset-check` judges a run by (tools/headset_check.py), on made-up logs.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
python3 "$root/tools/tests/test_headset_check.py"
