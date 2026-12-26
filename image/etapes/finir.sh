#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Dernière étape de l'image : services, initramfs, inventaire, nettoyage.
set -euo pipefail

systemctl set-default graphical.target
systemctl preset-all
systemctl --global preset-all
# Une mise à jour se décide avec l'utilisateur, pas par un minuteur (MAJ-005).
systemctl mask bootc-fetch-apply-updates.timer

# IMG-009 : tous les claviers dans l'initramfs, qui est générique.
noyau=$(ls /usr/lib/modules)
DRACUT_NO_XATTR=1 dracut --force --no-hostonly --reproducible --kver "$noyau" "/usr/lib/modules/$noyau/initramfs.img"

# IMG-004 : inventaire SPDX, trié pour être comparable d'une version à l'autre.
mkdir -p /usr/share/abib
{
  printf '{"spdxVersion":"SPDX-2.3","dataLicense":"CC0-1.0","SPDXID":"SPDXRef-DOCUMENT","name":"abib-%s",' "$ABIB_VERSION"
  printf '"documentNamespace":"https://github.com/abib17Drame/ABIB/inventaire/%s",' "$ABIB_VERSION"
  printf '"creationInfo":{"created":"%s","creators":["Tool: abib-finir"]},"packages":[' "$(date -u -d "@$SOURCE_DATE_EPOCH" +%FT%TZ)"
  rpm -qa --qf '{"name":"%{NAME}","SPDXID":"SPDXRef-%{NAME}-%{ARCH}-%{VERSION}-%{RELEASE}","versionInfo":"%{VERSION}-%{RELEASE}","licenseDeclared":"NOASSERTION","licenseComments":"%{LICENSE}","downloadLocation":"NOASSERTION","filesAnalyzed":false\}\n' \
    | sed 's/\(SPDXRef-[^"]*\)[+~^_]/\1./g' | LC_ALL=C sort | paste -sd,
  printf ']}\n'
} > /usr/share/abib/inventaire.spdx.json
# rpm signale une erreur de format sans rendre de code d'erreur : on compte.
decrits=$(grep -o '"versionInfo"' /usr/share/abib/inventaire.spdx.json | wc -l)
[ "$decrits" -eq "$(rpm -qa | wc -l)" ] || { echo "inventaire incomplet : $decrits paquets décrits" >&2; exit 1; }

# IMG-005 : rien qui identifie une machine.
: > /etc/machine-id
rm -f /etc/ssh/ssh_host_* /var/lib/systemd/random-seed /var/lib/dbus/machine-id
rm -rf /tmp/* /var/tmp/* /var/log/* /var/cache/* /var/lib/dnf /run/dnf

# Après l'effacement ci-dessus : une graine ou un identifiant ne doit pas devenir un modèle livré à tous.
# /var n'est posé qu'à l'installation : une version suivante n'y ajoute rien. Ce que les paquets y ont mis
# se décrit donc dans /usr, et systemd le recrée à chaque démarrage.
connus=$(systemd-tmpfiles --cat-config | awk '$1 !~ /^#/ && NF > 1 {print $2}' | sort -u)
{
  echo '# Écrit par finir.sh.'
  find /var -mindepth 1 \( -path /var/cache -o -path /var/log -o -path /var/tmp -o -path /var/lib/dnf -o -path /var/lib/rpm \) -prune \
    -o -type d -printf 'd %p 0%m %u %g - -\n' -o -type l -printf 'L %p - - - - %l\n' -o -type f -printf 'C %p 0%m %u %g - -\n'
} | CONNUS="$connus" awk 'BEGIN {n = split(ENVIRON["CONNUS"], a, "\n"); for (i = 1; i <= n; i++) vu[a[i]] = 1} /^#/ || !vu[$2]' \
  | LC_ALL=C sort > /usr/lib/tmpfiles.d/abib-var.conf
# Une ligne « C » copie depuis /usr/share/factory.
while read -r genre chemin _; do
  [ "$genre" = C ] || continue
  install -D "$chemin" "/usr/share/factory$chemin"
done < /usr/lib/tmpfiles.d/abib-var.conf
find /run -mindepth 1 -maxdepth 1 ! -name .containerenv ! -name secrets -exec rm -rf {} + 2>/dev/null || true
