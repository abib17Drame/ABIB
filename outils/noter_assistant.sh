#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Note l'Assistant sur les cas écrits par des personnes : bash outils/noter_assistant.sh [cas.jsonl]
set -eu
export ABIB_CAS; ABIB_CAS=$(realpath "${1:-$(dirname "$0")/../essais/assistant/cas.jsonl}")
cd "$(dirname "$0")/.."
cargo test --quiet --locked -p abib-assistant -- --ignored --exact --nocapture demande::essais::note::noter
