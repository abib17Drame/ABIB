# SPDX-License-Identifier: GPL-3.0-or-later
set shell := ["bash", "-euo", "pipefail", "-c"]

# Liste les commandes
defaut:
    @just --list

# Format, lint, types, règles. Rapide : à chaque fin de tour
verifier: specs
    cargo fmt --all --check
    cargo clippy --workspace --all-targets --locked -- -D warnings
    python3 outils/regles.py

# Tout, sauf image et matériel
controler: verifier trace
    cargo test --workspace --locked
    cargo build --workspace --locked
    python3 outils/contrats.py
    python3 -m unittest discover -q -s outils/essais

# Confirme qu'un test échoue pour la bonne raison : just rouge MAJ-S3
rouge scenario:
    python3 outils/rouge.py {{scenario}}

# Format, lint et essais de la Barre. À part : libcosmic est long à compiler
interface:
    cd composants/abib-barre && cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings && cargo test --workspace --locked

# Failles, licences, crates retirées, nouveaux éditeurs. Demande le réseau et cargo-deny
dependances:
    python3 outils/dependances.py

# Relie exigences, scénarios, tests et commits
trace:
    python3 outils/tracabilite.py

# Contrôle les specs
specs:
    python3 tools/spec_check.py

# Construit l'image, puis la démarre en machine virtuelle
image version:
    python3 outils/composants.py
    python3 outils/image.py telecharger
    python3 outils/image.py construire {{version}}
