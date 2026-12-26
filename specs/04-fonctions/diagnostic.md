# DIA : diagnostic et aide

Statut : Proposée · Lot 4 · Dépend de : [Écriture](../03-design/ecriture.md)

## But
Répondre à « pourquoi ? » par une mesure, puis proposer une action.

## Méthode
Chaque diagnostic est un arbre de règles : mesures, seuils, conclusion, action, réversibilité. Il est écrit en données, testé, relu. Aucun modèle n'intervient.

Vingt pannes en v1 : lenteur, chaleur, disque plein, disque usé, batterie faible, pas de Wi-Fi, Wi-Fi sans internet, portail, pas de son, micro muet, casque instable, imprimante, écran externe, caméra, application qui ferme, application lente, mise à jour bloquée, veille impossible, heure fausse, clavier inattendu.

```text
Ton ordinateur est lent parce que la mémoire est pleine.
Firefox utilise 2,9 Go sur 4 Go, avec 23 onglets.

Mettre en veille 18 onglets inactifs          annulable
Voir les autres causes possibles
```

## Exigences
- **DIA-001** : une conclusion DOIT citer la mesure qui la fonde. → S1
- **DIA-002** : sans cause trouvée, ABIB DOIT le dire et donner ce qui a été vérifié. → S2
- **DIA-003** : chaque panne DOIT avoir un test qui la provoque et contrôle la conclusion. → S1
- **DIA-004** : une action proposée DOIT être annulable, ou signalée comme non annulable. → revue
- **DIA-005** : le diagnostic NE DOIT recommander aucun « nettoyage » sans gain mesuré. → revue
- **DIA-006** : l'aide complète DOIT être disponible sans réseau, en français et en anglais, et cherchable. → revue
- **DIA-007** : une page d'aide DOIT commencer par la réponse, tenir en un écran et avoir été suivie par un débutant. → revue
- **DIA-008** : le rapport à partager DOIT suivre VIE-003. → revue

## Scénarios
### DIA-S1 : vingt pannes
Étant donné chacune des vingt pannes provoquée sur le banc, quand on lance le diagnostic, alors la bonne cause est citée en premier dans 18 cas au moins, et aucune action proposée n'aggrave la panne.
### DIA-S2 : rien d'anormal
Étant donné une machine saine, quand on dit qu'elle est lente, alors ABIB répond qu'il n'a rien trouvé, liste six vérifications et propose d'observer pendant 10 min.
