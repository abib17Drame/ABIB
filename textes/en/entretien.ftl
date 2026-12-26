# SPDX-License-Identifier: GPL-3.0-or-later

# Titre d'une partie. 40.
titre = Disk health

# État. 140.
pas-encore = ABIB reads the whole disk back every month, while you are away. Not done yet.

# État. 140.
en-cours = First check started. It moves forward on mains power, while you are away.

# État. $jour : date. 80.
faite = The whole disk was read back on { $jour }.

# État. 100.
reparees = { $n ->
    [one] One error was repaired by itself.
   *[other] { $n } errors were repaired by themselves.
}

# État. 80.
saine = No file is damaged.

# État. 180.
ailleurs = A fault was found, but none of your files is affected. Back up anyway.

# Alerte. 100.
abimes = { $n ->
    [one] One of your files is damaged.
   *[other] { $n } of your files are damaged.
}

# Suite de la liste. 40.
autres = { $n ->
    [one] and one more
   *[other] and { $n } more
}

# Conseil. 220.
quoi-faire = Bring them back from your backup. The history on this disk may share the same fault. If it happens again, replace the disk.

# Titre d'un avis. 50.
avis-titre = A file is damaged

# Avis. $nom : fichier. $n : combien d'autres. 220.
avis = { $n ->
    [0] { $nom } cannot be fully read any more. Bring it back from your backup.
    [one] { $nom } and one more cannot be fully read any more. Bring them back from your backup.
   *[other] { $nom } and { $n } more cannot be fully read any more. Bring them back from your backup.
}
