#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Le verrou de lecture seule doit exister avant l'ouverture du disque, donc dès l'initramfs.
check() { return 0; }
install() {
  inst_multiple blockdev
  inst_rules 01-abib-secours.rules
}
