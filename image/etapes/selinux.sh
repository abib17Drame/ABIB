#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail

# MEN-004 : l'accueil peut demander le premier compte. Une règle mal écrite arrête la construction.
semodule --noreload --priority 300 --install /usr/share/selinux/abib/abib.cil
matchpathcon -m socket /run/abib-accueil.sock | grep -q ':xdm_var_run_t:'
