# Sources

Consultées le 26 décembre 2026. **Lue** : page ouverte. **Extrait** : connue par un résultat de recherche, à ouvrir avant de s'appuyer dessus. **Mesuré** : contrôlé ici.

## Système

| Fait | Source | Niveau |
|---|---|---|
| Moteur composefs stable, sans comptage de démarrage, sans passage depuis ostree | https://bootc.dev/bootc/bootc-composefs.7.html | Lue |
| `/var` partagé, fusion de `/etc` à la mise à jour | https://bootc.dev/bootc/bootc-filesystem.7.html | Lue |
| Préparation, téléchargement seul, retour | https://bootc.dev/bootc/bootc-upgrades.7.html | Lue |
| `/etc` revient en arrière avec la version | https://gitlab.com/fedora/bootc/docs/-/blob/main/modules/ROOT/pages/manual-rollbacks.adoc | Citée par Codex |
| Rejeu du journal Btrfs en lecture seule | https://btrfs.readthedocs.io/en/latest/ch-mount-options.html | Citée par Codex |
| Regroupement d'événements inotify | https://man7.org/linux/man-pages/man7/inotify.7.html | Citée par Codex |
| bootc sur Debian encore expérimental | https://frostyard.github.io/docs/status/ | Extrait |
| `systemd-sysupdate` hors garantie de stabilité, rupture chez KDE Linux | https://planet.kde.org/nate-graham-2026-04-01-this-month-in-kde-linux-march-2026/ | Extrait |
| Fedora 45 publiée le 3 novembre 2026 | https://phoronix.com/news/Fedora-45-Released | Extrait |
| Paquets à retirer d'un dérivé de Fedora | https://docs.fedoraproject.org/en-US/legal/trademarks/ | Extrait |
| Composants de COSMIC | https://github.com/pop-os/cosmic-epoch | Lue |
| Composefs stable, limites de l'installation | https://github.com/bootc-dev/bootc , https://github.com/luminusOS/images/issues/209 | Résumé de recherche, à relire |
| Feuille de route COSMIC Epoch 2 et 3 | https://system76.com/blog/post/cosmic-epoch-2-and-3-roadmap | Résumé de recherche |
| Chiffrement TPM d'Ubuntu 26.04 | https://ostechnix.com/ubuntu-26-04-lts-resolute-raccoon-features-release-notes/ | Secondaire |
| Icônes pleines ou en contour, 1 260 participants | https://www.viget.com/articles/are-hollow-icons-really-harder-to-recognize-a-research-study/ | Résumé de recherche |
| Protocoles offerts aux clients non isolés | https://github.com/pop-os/cosmic-comp/blob/master/src/state.rs | Lue |
| Agencement `fr(oss)` | `/usr/share/X11/xkb/symbols/fr` | Lue |
| Limites de `ManagedOOMPreference` | `man systemd.resource-control` | Lue |
| Liste de lancement inscrite dans le code | https://github.com/pop-os/cosmic-session/blob/master/src/main.rs | Lue |
| libcosmic : MPL-2.0, accessibilité expérimentale | https://github.com/pop-os/libcosmic | Lue |
| Mémoire de COSMIC, valeurs discordantes | https://botmonster.com/self-hosting/cosmic-desktop-1-0-daily-driving-system76-rust-de/ | Extrait |

## Sécurité

| Fait | Source | Niveau |
|---|---|---|
| Exigences pour faire signer un shim | https://github.com/rhboot/shim-review | Lue |
| Expiration du certificat de 2011 | https://www.redhat.com/en/blog/expiration-secure-boot-signing-certificates-2026 | Extrait |
| Apple : volume système scellé | https://support.apple.com/guide/security/signed-system-volume-security-secd698747c9/web | Lue |
| Google : mises à jour A/B, états de démarrage | https://source.android.com/docs/core/ota/ab | Lue |
| Google : ChromiumOS, versions croissantes | https://www.chromium.org/chromium-os/chromiumos-design-docs/security-overview/ | Lue |
| Google : diffusion par paliers | https://sre.google/workbook/canarying-releases/ | Lue |
| Permissions Flatpak | https://docs.flatpak.org/en/latest/sandbox-permissions.html | Lue |
| SLSA, page v1.0 retirée au profit de v1.2 | https://slsa.dev/spec/v1.0/levels | Lue |
| Séparation des clés racines et de publication | https://theupdateframework.github.io/specification/v1.0.20/ | Citée par Codex |
| Identité envoyée avant le contrôle du serveur (EAP) | https://www.rfc-editor.org/rfc/rfc3748.html#section-5.1 | Citée par Codex |
| Politique de signature d'images | https://universal-blue.discourse.group/t/getting-container-signing-working/11151 | Extrait |
| Cyber Resilience Act et intendants | https://www.linuxfoundation.org/blog/taking-stock-of-the-state-of-european-cyber-resilience-act-cra-compliance-an-urgent-wake-up-call-for-the-open-source-ecosystem | Extrait |
| Loi sénégalaise et réforme en attente | https://www.osiris.sn/donnees-personnelles-la-legislation-senegalaise-doit-etre-modernisee-et-adaptee.html | Extrait |
| Blocage de l'hibernation par le verrouillage du noyau | `man 7 kernel_lockdown` : hibernation non chiffrée interdite | Lue ; à confirmer sur le banc avec un échange chiffré |

## Intelligence artificielle

| Fait | Source | Niveau |
|---|---|---|
| Meta : règle des deux | https://ai.meta.com/blog/practical-ai-agent-security/ | Lue |
| Google DeepMind : CaMeL | https://arxiv.org/abs/2503.18813 | Extrait |
| Microsoft : 18 lignes directrices | https://www.microsoft.com/en-us/research/blog/guidelines-for-human-ai-interaction-design/ | Lue |
| Mesures de petits modèles sur processeur | https://aitoollabs.dev/posts/best-small-llm-for-cpu/ | Extrait |
| NLLB-200, licence non commerciale | https://huggingface.co/facebook/nllb-200-distilled-600M | Citée par Codex |

## Design

| Fait | Source | Niveau |
|---|---|---|
| Google : 46 études, 18 000 personnes ; l'expressivité ne remplace pas la fonction, la familiarité compte | https://design.google/library/expressive-material-design-google-research | Lue |
| Limites de 0,1, 1 et 10 s | https://www.nngroup.com/articles/response-times-3-important-limits/ | Lue |
| WCAG 2.2 | https://www.w3.org/TR/WCAG22/ | Lue en partie |
| Signes d'interface générée | https://supercharge.design/blog/60-signs-of-ai-slop-in-ui-design | Lue |
| Défaut de deuxième génération | https://yage.ai/share/llm-ui-smells-two-step-audit-en-20261212.md | Lue ; texte lui-même généré par IA |

## Mesuré ici

**Polices.** Noto Sans n'a pas les flèches `→ ↗` : elles sont dessinées comme icônes. **Contrastes** : voir [Jetons](../03-design/jetons.md).

## Méthode

Guide « Claude Code, en vrai », Maïmouna Diallo, ESP/UCAD, novembre 2026.
