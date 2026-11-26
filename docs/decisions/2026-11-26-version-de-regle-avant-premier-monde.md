# Décision : numéro de version d'une règle avant le premier monde sauvegardé

- **Date** : 2026-11-26
- **Statut** : acceptée
- **Modifie** : `2026-11-25-admission-des-regles.md` (précise la dernière phrase de A3)
- **Origine** : réponse de JF du 2026-11-26 (les deux fichiers de `regles/` changent de forme : rester en version 1)

## 1. Raison du changement

A3 dit : « Changer la forme d'une règle crée une nouvelle version. » La version sert à rejouer le passé avec la règle qui l'a produit (A4). Les fichiers des droits de douane et des licences changent de forme alors qu'aucune de leurs définitions n'a été enregistrée dans un monde sauvegardé : il n'y a aucun passé à rejouer.

## 2. Décision

La dernière phrase de A3 s'applique à une version à partir du moment où sa définition est enregistrée dans un monde sauvegardé, destiné à être rejoué. Avant ce moment, sa forme peut changer sous le même numéro. Les mondes que les tests construisent puis abandonnent ne comptent pas.

## 3. Conséquences

- `import_duty` et `licence_decision` restent en version 1.
- Dès le premier monde sauvegardé, tout changement de forme crée une version, sans exception.
