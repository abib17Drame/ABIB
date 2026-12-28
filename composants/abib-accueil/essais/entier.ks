# Écrit par ABIB dans la mémoire vive, effacé après l'installation : la phrase du disque y est.
cmdline
lang fr_FR.UTF-8
keyboard --vckeymap=us-intl --xlayouts="us (intl)"
timezone Etc/UTC --utc
network --hostname=abib
rootpw --lock
firstboot --disable
xconfig --startxonboot
reboot
bootloader --append="rd.vconsole.keymap=us-intl quiet splash"
ostreecontainer --stateroot=default --transport=dir --url=/run/install/repo/abib --no-signature-verification
ignoredisk --only-use=nvme0n1
zerombr
clearpart --all --initlabel --disklabel=gpt --drives=nvme0n1
part /boot/efi --fstype=efi --size=1024 --ondisk=nvme0n1
part /boot --fstype=ext4 --label=abib-inacheve --size=2048 --ondisk=nvme0n1
part btrfs.01 --size=30000 --grow --ondisk=nvme0n1 --encrypted --luks-version=luks2 --pbkdf=argon2id --pbkdf-memory=524288 --pbkdf-time=2000 --passphrase="été \"à\\ côté\" %end"
btrfs none --label=abib btrfs.01
btrfs / --subvol --name=racine LABEL=abib
btrfs /var --subvol --name=var LABEL=abib
btrfs /var/home --subvol --name=home LABEL=abib
%post --nochroot --erroronfail
set -eu
cd /run/abib-installation
ici=$(findmnt -nvro SOURCE -T /mnt/sysimage)
for p in $(lsblk -slnpo NAME "$ici"); do
  if cryptsetup isLuks "$p" && cryptsetup open --test-passphrase --key-file phrase "$p"; then
    cryptsetup luksAddKey --batch-mode --pbkdf argon2id --pbkdf-memory 524288 --key-file phrase "$p" cle
    exit 0
  fi
done
exit 1
%end
%pre-install --erroronfail
set -eu
udevadm settle
demarrage=$(lsblk -dno PARTUUID "$(findmnt -nro SOURCE -M /mnt/sysimage/boot | head -n1)")
test -n "$demarrage"
coffre=
for p in $(lsblk -slnpo NAME "$(findmnt -nvro SOURCE -T /mnt/sysimage)"); do
  if cryptsetup isLuks "$p"; then coffre=$p; break; fi
done
cryptsetup config --label "abib-$demarrage" "$coffre"
sync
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
