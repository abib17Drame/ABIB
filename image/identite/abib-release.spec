# SPDX-License-Identifier: GPL-3.0-or-later
# Remplace fedora-release, comme le demande la règle de marque de Fedora (IMG-006).
%global base 45

Name:           abib-release
Version:        %{?abib_version}%{!?abib_version:0}
Release:        1
Summary:        Identité d'ABIB
License:        GPL-3.0-or-later
URL:            https://github.com/abib17Drame/ABIB
Source0:        image/identite/os-release.in
BuildArch:      noarch

Provides:       system-release = %{base}
Provides:       system-release(%{base})
Provides:       system-release(releasever) = %{base}
Provides:       base-module(platform:f%{base})
Provides:       fedora-release = %{base}-1
Provides:       fedora-release-common = %{base}-1
Provides:       fedora-release-identity = %{base}-1
Provides:       fedora-release-variant = %{base}-1
Obsoletes:      fedora-release <= %{base}-9999
Obsoletes:      fedora-release-common <= %{base}-9999
Obsoletes:      fedora-release-identity-basic <= %{base}-9999
Obsoletes:      fedora-release-identity-container <= %{base}-9999
Requires:       fedora-repos(%{base})

%description
Nom, version et préréglages de services d'ABIB, dérivé de Fedora Linux.
ABIB n'est ni produit ni approuvé par le projet Fedora.

%prep

%build

%install
install -d %{buildroot}%{_sysconfdir} %{buildroot}%{_prefix}/lib %{buildroot}%{_rpmmacrodir}
sed -e 's/@VERSION@/%{version}/g' -e 's/@BASE@/%{base}/g' %{_sourcedir}/image/identite/os-release.in > %{buildroot}%{_prefix}/lib/os-release
ln -s ../usr/lib/os-release %{buildroot}%{_sysconfdir}/os-release
echo 'ABIB %{version}' > %{buildroot}%{_prefix}/lib/system-release
ln -s ../usr/lib/system-release %{buildroot}%{_sysconfdir}/system-release
ln -s ../usr/lib/system-release %{buildroot}%{_sysconfdir}/redhat-release
echo 'ABIB %{version} \l' > %{buildroot}%{_prefix}/lib/issue
ln -s ../usr/lib/issue %{buildroot}%{_sysconfdir}/issue
# L'outillage RPM de Fedora s'appuie sur ces macros.
cat > %{buildroot}%{_rpmmacrodir}/macros.dist <<'FIN'
%%fedora %{base}
%%dist .fc%{base}
%%fc%{base} 1
FIN
# Les préréglages portés par les paquets que l'on remplace sont repris tels quels.
# Ceux d'un autre paquet restent chez lui. ABIB passe avant avec 10-abib.preset.
: > prereglages
for d in system-preset user-preset; do
  install -d %{buildroot}%{_prefix}/lib/systemd/$d
  for f in %{_prefix}/lib/systemd/$d/*.preset; do
    proprietaire=$(rpm -qf --qf '%%{NAME}' "$f") || proprietaire=aucun
    echo "préréglage $f : $proprietaire"
    case $proprietaire in fedora-release*) install -m 0644 "$f" "%{buildroot}$f"; echo "$f" >> prereglages ;; esac
  done
done

%files -f prereglages
%{_prefix}/lib/os-release
%{_prefix}/lib/system-release
%{_prefix}/lib/issue
%{_sysconfdir}/os-release
%{_sysconfdir}/system-release
%{_sysconfdir}/redhat-release
%{_sysconfdir}/issue
%{_rpmmacrodir}/macros.dist
%dir %{_prefix}/lib/systemd/system-preset
%dir %{_prefix}/lib/systemd/user-preset
