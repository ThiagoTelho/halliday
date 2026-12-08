#!/bin/sh
# The passthrough's copy of the bottom cameras' lens numbers against the core's.
set -eu
cd "$(dirname "$0")/.."
python3 tools/tests/test_passthrough_lens_in_step.py
