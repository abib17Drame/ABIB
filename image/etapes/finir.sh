#!/usr/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Dernière étape de l'image : services, initramfs, inventaire, nettoyage.
set -euo pipefail

# Les outils de l'amont appelés par leur chemin. Un absent ne doit pas se découvrir chez quelqu'un.
for outil in bwrap curl pdftotext systemd-run; do
  [ -x "/usr/bin/$outil" ] || { echo "outil absent : $outil" >&2; exit 1; }
done

systemctl set-default graphical.target
systemctl preset-all
systemctl --global preset-all
# Une mise à jour se décide avec l'utilisateur, pas par un minuteur (MAJ-005).
systemctl mask bootc-fetch-apply-updates.timer
# systemd croit /boot libre et le démonte après 120 s sans usage : la mise à jour ne peut plus s'y poser à l'arrêt.
# ostree monte déjà /boot par boot.mount. Le générateur de systemd écrit après /usr, ce lien l'emporte.
ln -s /dev/null /usr/lib/systemd/system/boot.automount
# MAJ-003 : greenboot compte à partir du premier échec, 2 donne donc trois démarrages. Et une machine sans réseau est saine (C2).
sed -i 's/^GREENBOOT_MAX_BOOT_ATTEMPTS=.*/GREENBOOT_MAX_BOOT_ATTEMPTS=2/; s/^DISABLED_HEALTHCHECKS=.*/DISABLED_HEALTHCHECKS=("01_repository_dns_check.sh" "01_update_platforms_check.sh")/' /etc/greenboot/greenboot.conf
grep -cE '^(GREENBOOT_MAX_BOOT_ATTEMPTS=2|DISABLED_HEALTHCHECKS=\("01.*)$' /etc/greenboot/greenboot.conf | grep -qx 2

# RES-009 : rien n'entre par défaut. NetworkManager refuse un profil que tout le monde peut lire.
sed -i 's/^DefaultZone=.*/DefaultZone=abib/' /etc/firewalld/firewalld.conf
grep -qx 'DefaultZone=abib' /etc/firewalld/firewalld.conf
firewall-offline-cmd --check-config
chmod 0600 /usr/lib/NetworkManager/system-connections/*.nmconnection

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
rm -rf /tmp/* /var/tmp/* /var/cache/* /var/lib/dnf /run/dnf
# Les journaux partent, leurs dossiers restent : sous SELinux, tuned-ppd ne peut pas recréer le sien.
find /var/log -type f -delete
