#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Construit abib-release et abib-logos. Entrée : /source. Sortie : /identite.
set -euo pipefail
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:?}"
for spec in abib-release abib-logos; do
  rpmbuild -bb "/source/image/identite/$spec.spec" \
    --define "abib_version ${ABIB_VERSION:?}" \
    --define "_topdir /tmp/rpmbuild" --define "_sourcedir /source" \
    --define "_rpmdir /identite" --define "_build_name_fmt %%{NAME}.rpm" \
    --define "_buildhost abib" --define "clamp_mtime_to_source_date_epoch 1" \
    --define "use_source_date_epoch_as_buildtime 1"
done
