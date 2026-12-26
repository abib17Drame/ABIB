#!/bin/bash
# SPDX-License-Identifier: GPL-3.0-or-later
# FAM-S1 et FAM-S2 de bout en bout, avec de vrais comptes dans un espace de montage privé et de faux logind :
#   unshare -m dbus-run-session -- bash outils/atelier/famille.sh
# Demande root et target/debug/abib-accueil. /etc, /run, /var/home et /var/lib/abib sont des copies jetables.
. "$(dirname "$0")/commun.sh"
set -u
[ "$(readlink /proc/self/ns/mnt)" != "$(readlink /proc/1/ns/mnt)" ] || { echo "lance-moi avec unshare -m" >&2; exit 1; }
rm -rf "$A/etc"; cp -a /etc "$A/etc"; mount --bind "$A/etc" /etc
mkdir -p /var/home /var/lib/abib /usr/libexec
for d in /var/home /var/lib/abib /usr/libexec /run; do mount -t tmpfs jetable $d; done
mkdir -p /run/essai; echo no > /run/essai/verrou
install -m 755 "$R/target/debug/abib-accueil" /usr/libexec/abib-accueil
sed -i 's#^\#* *HOME=.*#HOME=/var/home#' /etc/default/useradd
awk -F: '$3<1000 || $3>=60000' "$A/etc/passwd" > "$A/passwd"; cat "$A/passwd" > /etc/passwd
groupadd -f wheel; useradd -m -u 1500 -c Mouhamadou -G wheel abib; useradd -m -u 1501 -c "Awa Sarr" awa
printf '#!/bin/bash\necho "$(basename "$0") $*" >> /run/essai/log\n' > "$A/note"
for nom in malcontent-client systemctl; do
    [ -e /usr/bin/$nom ] || touch /usr/bin/$nom
    install -m 755 "$A/note" "$A/$nom"; mount --bind "$A/$nom" /usr/bin/$nom
done
[ -e /usr/bin/loginctl ] || touch /usr/bin/loginctl
install -m 755 "$R/outils/atelier/faux/loginctl" "$A/loginctl"; mount --bind "$A/loginctl" /usr/bin/loginctl
demander() { printf '%s\n' "$1" | PKEXEC_UID=1500 /usr/libexec/abib-accueil famille; }
regler() { demander "{\"acte\":\"regler\",\"compte\":\"awa\",\"regles\":{\"debut\":$1,\"fin\":$2,\"minutes\":0,\"age\":7}}"; }
ici=$(( $(date +%-H) * 60 + $(date +%-M) )); jour=1440
regler $(( (ici + jour - 60) % jour )) $(( (ici + 4) % jour ))
/usr/libexec/abib-accueil famille-garde & G=$!; sleep 2
echo "reste $(cat /run/abib-famille/awa) s, écran verrouillé : $(cat /run/essai/verrou)   (attendu : moins de 240, no)"
grep avis /run/essai/log
regler $(( (ici + jour - 60) % jour )) $(( (ici + jour - 1) % jour )); sleep 4
echo "heure passée, écran verrouillé : $(cat /run/essai/verrou)   (attendu : yes)"
demander '{"acte":"accorder","compte":"awa","minutes":30}'; sleep 4
echo "après l'accord : $(cat /run/abib-famille/awa) s   (attendu : près de 1800)"
kill $G
