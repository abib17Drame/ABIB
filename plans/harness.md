# Harness : preuve de déclenchement

Chaque garde reçoit un cas interdit. Sortie brute, le 26 décembre 2026. Les cas voisins permis sont dans `outils/essais/test_gardes.py`.

## garde-specs

```text
entrée : {"tool_input":{"file_path":"specs/constitution.md"}}
Refusé : specs/constitution.md est validée.
À faire : propose le changement au fondateur, ou écris un ADR dans decisions.md.
Si cette garde se trompe, dis-le au fondateur avec cette sortie. Ne la contourne pas.
sortie : 2
```

## garde-secrets

Déclenchée en conditions réelles : l'agent qui installait le harness avait écrit une fausse clé dans sa commande. Il l'a retirée.

```text
PreToolUse:Bash hook error: [command hook 2]: Refusé : le texte semble contenir : clé AWS. Il n'est pas recopié ici.
À faire : retire-le. Un secret vit hors du dépôt, chez une personne.
Si cette garde se trompe, dis-le au fondateur avec cette sortie. Ne la contourne pas.
```

## garde-commande

```text
entrée : {"tool_input":{"command":"true && mkfs.ext4 /dev/sda"}}
Refusé : mkfs.ext4 peut détruire des données sur cette machine.
À faire : les commandes de disque vivent dans la machine virtuelle, par `just image`.
Si cette garde se trompe, dis-le au fondateur avec cette sortie. Ne la contourne pas.
sortie : 2
```

## garde-commit

```text
entrée : {"tool_input":{"command":"git commit -m \"feat(maj): sans scénario\""}}
Refusé : un commit feat ou fix cite son scénario ou son exigence.
À faire : termine le titre par (MAJ-S2) ou (IMG-001).
Si cette garde se trompe, dis-le au fondateur avec cette sortie. Ne la contourne pas.
sortie : 2
```

## garde-fin-de-tour

```text
entrée : {}
Refusé : `just verifier` échoue :
76 fichiers, 457 exigences, 169 scénarios, 196 liens, 0 erreur(s)
Diff in /home/user/ABIB/bibliotheques/abib-jetons/src/lib.rs:19:
 pub use couleurs::{Ambiance, Contraste, Couleur, Palette, palette};
 pub use mesures::{Duree, Espace, Filet, Hachures, Pointage, Rayon, hauteur_barre, hauteur_controle};
 pub use typographie::{EchelleTexte, Famille, Style, StyleTexte};
[31m-pub fn mal(){}
[m[32m+pub fn mal() {}
[m 
python3 tools/spec_check.py
cargo fmt --all --check
error: recipe `verifier` failed on line 10 with exit code 1

À faire : corrige, ou explique pourquoi tu t'arrêtes là.
Si cette garde se trompe, dis-le au fondateur avec cette sortie. Ne la contourne pas.
sortie : 2
```
