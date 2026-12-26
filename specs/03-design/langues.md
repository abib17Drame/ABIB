# Langues

Statut : Proposée

## Langues livrées

Français et anglais, complets : interface ABIB, aide, installation, Secours. Les documents et les pages web s'affichent dans toutes les écritures.

COSMIC, LibreOffice et Firefox gardent leurs propres traductions. L'interface peut donc mélanger deux langues. L'accueil le dit au moment du choix.

## Exigences

- **LNG-001** : aucun caractère français ou anglais NE DOIT manquer dans la police de l'interface, capitales accentuées, `œ` et guillemets compris. → lint
- **LNG-002** : aucune traduction automatique NE DOIT être livrée sans relecture humaine. → revue
- **LNG-003** : langue, clavier, format de date, monnaie et fuseau DOIVENT être indépendants. → S1
- **LNG-004** : au Sénégal, les valeurs par défaut DOIVENT être : A4, lundi, 24 h, `F CFA` sans décimale, fuseau `Africa/Dakar`. → S1
- **LNG-005** : un texte écrit de droite à gauche, dans un nom de fichier ou un champ, DOIT s'afficher et se sélectionner correctement. → S2
- **LNG-006** : une chaîne absente dans une langue DOIT s'afficher dans l'autre, jamais sous forme de clé. → lint
- **LNG-007** : la recherche DOIT ignorer les accents et la casse : « memoire » trouve « Mémoire ». → S3
- **LNG-008** : le choix de langue écrit chaque nom dans sa langue : Français, English. → revue

## Production des textes

Le français est écrit en premier, l'anglais est rédigé pour lui-même et non calqué. Une personne relit chaque langue. L'IA signale une incohérence ou une chaîne manquante.

## Scénarios

### LNG-S1 : interface anglaise à Dakar
Étant donné l'anglais comme langue et le Sénégal comme région,
quand on ouvre l'agenda et un tableur,
alors la semaine commence lundi, le papier est A4 et la monnaie F CFA.

### LNG-S2 : deux sens d'écriture
Étant donné un nom de fichier mêlant arabe et français,
quand on déplace le curseur et sélectionne,
alors l'ordre visuel et l'ordre logique sont respectés.

### LNG-S3 : sans accent
Étant donné un fichier « Mémoire.odt »,
quand on cherche « memoire »,
alors il apparaît.
