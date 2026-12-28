# Écrit par ABIB dans la mémoire vive, effacé après l'installation : la phrase du disque y est.
cmdline
lang fr_FR.UTF-8
keyboard --vckeymap=fr --xlayouts="fr"
timezone Etc/UTC --utc
network --hostname=abib
rootpw --lock
firstboot --disable
xconfig --startxonboot
reboot
bootloader --append="rd.vconsole.keymap=fr quiet splash"
ostreecontainer --stateroot=default --transport=dir --url=/run/install/repo/abib --no-signature-verification
%pre --interpreter=/usr/bin/python3 --erroronfail
import sys
sys.path.pop(0)
from pyanaconda.modules.common.constants.objects import DEVICE_TREE, DISK_SELECTION
from pyanaconda.modules.common.constants.services import STORAGE
from pyanaconda.modules.common.task import sync_run_task
STORAGE.get_proxy(DISK_SELECTION).ExclusiveDisks = ["nvme0n1"]
sync_run_task(STORAGE.get_proxy(STORAGE.get_proxy().ScanDevicesWithTask()))
disques = STORAGE.get_proxy(DEVICE_TREE)
with open("/run/abib-installation/phrase", encoding="utf-8", newline="") as fichier:
    phrase = fichier.read()
if not disques.UnlockDevice(disques.ResolveDevice("/dev/nvme0n1p3"), phrase):
    sys.exit("le coffre ne s'ouvre pas")
%end
ignoredisk --only-use=nvme0n1
clearpart --none
part /boot/efi --fstype=efi --noformat --onpart=nvme0n1p1
part /boot --fstype=ext4 --label=abib-refaite --onpart=nvme0n1p2
btrfs / --subvol --name=racine LABEL=abib
btrfs /var --subvol --name=var LABEL=abib
btrfs /var/home --subvol --name=home --useexisting LABEL=abib
%pre-install --erroronfail
set -eu
ostree admin --sysroot=/mnt/sysimage init-fs /mnt/sysimage
ostree config --repo=/mnt/sysimage/ostree/repo set sysroot.bootloader none
%end
%post --nochroot --erroronfail
set -eu
mkdir -p /mnt/sysroot/var/lib/abib
cp -a /var/lib/flatpak /mnt/sysroot/var/lib/
cp /var/lib/abib/applications-origine /var/lib/abib/applications-a-completer /mnt/sysroot/var/lib/abib/
%end
%post --erroronfail
set -eu
bootc switch --mutate-in-place --transport registry --enforce-container-sigpolicy ghcr.io/abib17drame/abib:stable
sed -i -E '/^[^#[:space:]]+[[:space:]]+\/[[:space:]]/d' /etc/fstab
restorecon /var || echo "/var garde son étiquette"
restorecon -R /var/lib/flatpak /var/lib/abib || echo "les applications gardent leur étiquette"
%end

%post --nochroot --erroronfail
set -eu
sync
e2label "$(findmnt -nro SOURCE -M /mnt/sysimage/boot | head -n1)" boot
sync
%end
