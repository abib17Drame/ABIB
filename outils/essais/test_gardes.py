# SPDX-License-Identifier: GPL-3.0-or-later
"""HAR-002 : chaque garde est déclenchée avec un cas interdit et un cas voisin permis."""
import json
import subprocess
import sys
import unittest
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
GARDES = RACINE / ".claude/hooks/gardes.py"


def lancer(garde, **outil):
    r = subprocess.run([sys.executable, GARDES, garde], input=json.dumps({"tool_input": outil}), capture_output=True, text=True)
    return r.returncode, r.stderr


class Gardes(unittest.TestCase):
    def refuse(self, garde, **outil):
        code, raison = lancer(garde, **outil)
        self.assertEqual(code, 2, outil)
        self.assertIn("À faire :", raison)
        self.assertIn("Ne la contourne pas", raison)
        return raison

    def accepte(self, garde, **outil):
        self.assertEqual(lancer(garde, **outil), (0, ""), outil)

    def test_specs(self):
        for f in ("specs/04-fonctions/mises-a-jour.md", "specs/constitution.md", "essais/acceptation/x.rs",
                  "essais/images/x.png", "plans/../specs/constitution.md"):
            self.refuse("specs", file_path=str(RACINE / f))
        for f in ("specs/01-architecture/decisions.md", "specs/04-fonctions/nouvelle.md", "plans/lot-0.md", "../ailleurs/specs/x.md"):
            self.accepte("specs", file_path=str(RACINE / f))

    def test_secrets(self):
        jeton = "ghp_" + "a1B2" * 10
        cle = "-----BEGIN ENCRYPTED SIGSTORE " + "PRIVATE KEY-----"
        for texte in (jeton, cle, "password = " + '"correct-horse-9"'):
            self.assertNotIn(texte, self.refuse("secrets", content=texte))
        self.accepte("secrets", content="token = os.environ['JETON']")
        self.accepte("secrets", content="-----BEGIN PUBLIC KEY-----")

    def test_commande(self):
        for c in ("dd if=/dev/zero of=/dev/sda", "true && sudo ls", "bash -c 'mkfs.ext4 /dev/sdb'",
                  "X=1 /usr/sbin/cryptsetup luksFormat x", "ls\nparted /dev/sda", "bootc switch x",
                  "git commit --no-verify -m x", "git push --force", "echo a | xargs -n 1 wipefs"):
            self.refuse("commande", command=c)
        for c in ("grep -rn 'bootc install' image", "git push --force-with-lease", "echo dd",
                  "cat > f <<'E'\nsudo dd\nE", "git commit -m 'docs: x\n\ndd efface tout'"):
            self.accepte("commande", command=c)

    def test_commit(self):
        for m in ("ajoute un truc", "feat(maj): sans identifiant", "docs: x\n\nCo-Authored-By: X <x@y>"):
            self.refuse("commit", command=f'git add -A && git commit -qm "{m}"')
        for m in ("feat(maj): T03 refuse une image non signée (MAJ-S2)", "fix(jet): corrige un arrondi (JET-005)", "docs: relit"):
            self.accepte("commit", command=f'git commit -m "{m}"')


if __name__ == "__main__":
    unittest.main()
