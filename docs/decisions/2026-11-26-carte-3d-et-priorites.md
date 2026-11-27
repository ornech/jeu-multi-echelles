# Décision : carte 3D du système sous Godot, ordre des travaux et dérogation de phase

- **Date** : 2026-11-26
- **Statut** : acceptée, modifiée par 2026-11-26-carte-fichiers-locaux-export-direct.md (JF, 2026-11-26)
- **Origine** : demande de JF du 2026-11-26 (persistance, carte, objets sur la carte, règles) et réponses aux questions fermées du même jour ; rédaction de Claude
- **Complète** : `2026-11-26-client-godot.md` (C3 et C4) ; suppose son acceptation
- **Gel** : dérogation confirmée par JF le 2026-11-26, consignée dans `docs/feuille-de-route.md`
- **Raison** : obtenir tôt une carte visible du système, puis y voir les stations et les vaisseaux

## Décision

### D1. La carte

1. La carte du système est en 3D, avec zoom, écrite avec Godot 4 en GDScript.
2. C'est un **outil de développement** : il montre des données de référence, puis la vérité du monde. Ce n'est jamais une surface de jeu (A15).
3. Elle lit un export de la base (`2026-11-26-stockage-des-donnees-astronomiques.md`). Aucune connexion au serveur, aucune intention, aucun changement du protocole, aucune règle de jeu.
4. Proposition de Claude : projet Godot distinct du client et du prototype, pour que rien de la vérité du monde ne passe dans le client par partage de code ou de fichiers.

### D2. Ordre

| Lot | Contenu |
| --- | --- |
| 1 | carte astronomique : import des données, base, export, affichage 3D avec zoom |
| 2 | stations et vaisseaux sur la carte |
| 3 | persistance minimale du FactLog |
| 4 | règle des droits de douane de bout en bout |

- L'outil d'observation (livrable de la phase 2) se poursuit en parallèle.
- La correction des vues Godot et la connexion au serveur (`2026-11-26-client-godot.md`, C4) commencent après le lot 1. Leur ordre par rapport aux lots 2 à 4 n'est pas fixé.
- Le travail sur les règles continue pendant les lots 1 à 3.

### D3. Dérogation de phase

Par dérogation à l'ordre des phases, les lots 1 à 3 sont autorisés avant la porte G2, dans les limites de D1 et D2. Le lot 4 relève de la phase 2. La dérogation de `2026-11-26-client-godot.md` (C3) reste inchangée pour le client : la carte n'en fait pas partie. Les critères de la porte G2 sont inchangés.

Chaque lot garde sa spécification courte, validée par JF avant tout code.

## Points ouverts

| Point | Bloque |
| --- | --- |
| Position des stations et des vaisseaux : le monde de référence n'a ni coordonnées ni éléments orbitaux ; modèle et valeurs à décider par JF | lot 2 |
| `2026-11-24-support-du-journal-postgresql.md` est « proposée » ; ses questions Q-A à Q-C sont ouvertes ; l'écriture du code déclenche la mesure M13 | lot 3 |
| Version de Godot à fixer et contrôles à ajouter à `tools/verifier.sh` | premier code Godot |

## Avantages et coûts acceptés

| Avantage | Coût ou piège |
| --- | --- |
| une seule technique d'affichage ; le travail sur la caméra et les échelles resservira | Godot n'est pas encore outillé dans le dépôt |
| carte tôt sans arrêter la phase 2 | plusieurs spécifications à valider en même temps ; plusieurs sessions sur le même dossier de travail |

## Modification de la feuille de route (à appliquer après acceptation)

1. **En-tête** : signaler la mise à jour et renvoyer à cette décision.
2. **Phase 2** : après les livrables, ajouter « **Travaux anticipés sous dérogation** (hors porte G2) : carte du système, stations et vaisseaux sur la carte, persistance minimale du FactLog (`2026-11-26-carte-3d-et-priorites.md`). »
3. **Sujets planifiés, ligne « Persistance »** : ajouter le renvoi à cette décision (déclencheur avancé).

## Conséquences

Aucun code n'est écrit par cette décision.
