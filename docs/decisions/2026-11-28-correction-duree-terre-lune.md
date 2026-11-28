# Décision : durée du trajet Terre–Lune à 1 g (correction)

- **Date** : 2026-11-28
- **Statut** : proposée
- **Modifie** : `2026-11-25-acceleration-des-vaisseaux.md` (tableau « Durées de trajet », ligne Terre–Lune seulement), à l'acceptation
- **Origine** : erreur constatée par Claude le 2026-11-28 ; correction demandée par JF le même jour (question fermée)
- **Raison du changement** : la ligne ne suit pas la formule de la décision

## 1. Constat

Formule de la décision : t = 2 √(d / a), avec a = 9,81 m/s². Pour d = 384 000 km, t ≈ 12 513 s, soit environ 3 h 29 min. La décision et l'architecture donnent « environ 6,6 min ».

Contrôle : `2026-11-20-valeur-de-k.md` donne environ 11 h à 0,1 g ; à 1 g, la durée est √10 fois plus courte, soit environ 3 h 30. Les autres lignes recalculées le même jour (Terre–Mars, Mars–ceinture à 0,7 et 1,5 ua, stations voisines) concordent.

## 2. Décision

| Trajet | Distance | Temps du monde | Temps réel (k = 24) |
| --- | --- | --- | --- |
| Terre–Lune | environ 384 000 km | environ 3 h 30 | environ 8 min 40 |

Le reste de la décision modifiée ne change pas.

## 3. À faire à l'acceptation

| Fichier | Modification |
| --- | --- |
| `2026-11-25-acceleration-des-vaisseaux.md` | ligne Statut seulement : « acceptée, modifiée par ce fichier » |
| `docs/decisions/README.md` | même statut pour l'ancienne décision ; « acceptée » pour celle-ci |
| `docs/architecture.md`, section 7 | ligne Terre–Lune : « environ 3 h 30 » et « environ 8 min 40 » ; la décision d'accélération, citée comme « proposée », y est notée « acceptée » |

## 4. Conséquences

Aucune spécification, règle ni aucun test trouvé ne reprend l'ancienne durée (recherche dans `docs/` et `specs/`). Aucun code n'est écrit.
