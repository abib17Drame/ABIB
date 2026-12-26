# SPDX-License-Identifier: GPL-3.0-or-later
Name:           abib-logos
Version:        %{?abib_version}%{!?abib_version:0}
Release:        1
Summary:        Logo et icônes d'ABIB
License:        CC-BY-SA-4.0
URL:            https://github.com/abib17Drame/ABIB
BuildArch:      noarch
Provides:       system-logos = %{version}
Provides:       system-logos(httpd-logo-ng) = %{version}
Conflicts:      fedora-logos
Conflicts:      generic-logos

%description
Le Cran, le mot et les 71 icônes d'ABIB.

%prep

%build

%install
hicolor=%{buildroot}%{_datadir}/icons/hicolor/scalable
install -d $hicolor/apps $hicolor/actions %{buildroot}%{_datadir}/abib/logo
install -m 0644 %{_sourcedir}/design/logo/cran-tuile.svg $hicolor/apps/abib.svg
install -m 0644 %{_sourcedir}/design/logo/*.svg %{buildroot}%{_datadir}/abib/logo/
for f in %{_sourcedir}/design/icones/*.svg; do
  install -m 0644 "$f" "$hicolor/actions/abib-$(basename "$f")"
done

%files
%{_datadir}/icons/hicolor/scalable/apps/abib.svg
%{_datadir}/icons/hicolor/scalable/actions/abib-*.svg
%{_datadir}/abib
