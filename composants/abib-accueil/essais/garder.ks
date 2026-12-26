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
ignoredisk --only-use=nvme0n1
clearpart --none
part /boot/efi --fstype=efi --noformat --onpart=nvme0n1p1
part /boot --fstype=ext4 --label=boot --onpart=nvme0n1p2
btrfs none --label=abib --useexisting LABEL=abib
btrfs / --subvol --name=racine LABEL=abib
btrfs /var --subvol --name=var LABEL=abib
btrfs /var/home --subvol --name=home --useexisting LABEL=abib
%post --erroronfail
set -eu
bootc switch --mutate-in-place --transport registry --enforce-container-sigpolicy ghcr.io/abib17drame/abib:stable
restorecon /var || echo "/var garde son étiquette"
%end
