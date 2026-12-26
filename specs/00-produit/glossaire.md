# Glossaire

Un mot a un seul sens dans l'interface, le code et les specs.

| Terme | Sens | À ne pas dire |
|---|---|---|
| **Fil** | Historique restaurable d'une application, d'un fichier ou d'un réglage | timeline, historique magique |
| **Point** | Un état enregistré dans le Fil | snapshot, version |
| **Témoin** | Zone de la Barre qui montre ce que l'application active envoie ou capte | moniteur réseau, bouclier |
| **Échéance** | Condition qui met fin à un réglage provisoire | timer, automatisation |
| **Barre** | Bande ancrée en bas de l'écran | dock, panel, taskbar |
| **Avis** | Message du système ou d'une application | notification, toast |
| **Recherche** | Champ ouvert par la touche Super | lanceur, spotlight |
| **Espace** | Groupe de fenêtres | bureau virtuel, workspace |
| **Version** | Une image complète d'ABIB, comme `2027.06.1` | build, déploiement |
| **Version précédente** | L'image conservée pour le retour arrière | rollback |
| **Secours** | Environnement de réparation au démarrage | recovery |
| **Assistant** | Fonction d'aide facultative | IA, copilote, agent |
| **Demande** | Action typée proposée par l'Assistant et soumise au système | tool call, intent |
| **Invité** | Session effacée à la fermeture | session éphémère |

Les noms de composants (`abib-fil`, `abib-temoind`) restent dans le code et les journaux. Ils n'apparaissent pas dans l'interface.
