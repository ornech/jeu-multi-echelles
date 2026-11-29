# Décision : une fiche par objet du catalogue, et « module » comme seul nom

- **Date** : 2026-11-29
- **Statut** : acceptée (JF, 2026-11-29, avec l'accord de renommer « modèle d'équipement » dans les scénarios) ; modifiée par `2026-11-29-classe-de-vaisseau.md`, `2026-11-29-prereglages-et-emplacements.md`, `2026-11-29-module-et-systeme-embarque.md`
- **Modifie** : `2026-11-22-aucune-donnee-du-monde-dans-le-code.md` (point 4 : un fichier par table ; noms des faits `equipment.model.defined` et du « modèle d'équipement »)
- **Concerne** : `2026-11-29-mfd-et-installations-de-bord.md` ; `2026-11-27-donnees-du-monde-dans-postgresql.md` (proposée) ; `2026-11-25-valeurs-de-catalogue-sans-source.md`
- **Origine** : réponses de JF du 2026-11-29 à des questions fermées ; rédaction de Claude

## 1. Problème

La définition d'un module est répartie entre plusieurs fichiers-tables (définition, valeurs, quantités par type de vaisseau). Les mêmes mentions de statut et de source se répètent ligne à ligne. Un même objet porte deux noms, « module de vaisseau » et « modèle d'équipement ». Les installations de bord ajouteraient encore des tables.

## 2. Décision (choix de JF)

| Repère | Choix |
| --- | --- |
| FM1 | Un fichier (une **fiche**) par module, par installation de bord et par type de vaisseau décrit en entier cet objet. |
| FM2 | Le statut et la source s'écrivent une fois par fiche et se corrigent valeur par valeur. |
| FM3 | Un seul nom, **module**, partout : documents, données, modèle de données et code, types de faits compris. |

## 3. Choix de rédaction de Claude

| Point | Choix |
| --- | --- |
| nom complet | « module de vaisseau », `VesselModule`, `vessel_module` : le nom reste qualifié, car le module de lieu existe (`specs/noyau/catalogue-des-vaisseaux.md`, §7) |
| mention provisoire | `provisoire` et `remplace_par` suivent la même règle que le statut et la source (FM2) |
| statut | chaque valeur garde un statut, le sien ou celui de sa fiche ; une fiche sans statut est refusée |
| format | les fiches restent en JSON suivi par git |
| hors périmètre | les autres tables du catalogue (propriétés, biens, robots, mines) et les données des vaisseaux réels (systèmes et composants) ne changent pas |
| faits du noyau | le regroupement en fiches ne les change pas ; seul le renommage les touche |
| ordre | fiches et renommage d'abord, sans changement de comportement ; installations de bord ensuite |

## 4. Ce que cette décision ne dit pas

Le détail des champs d'une fiche, les noms de dossiers et de fichiers, et les nouveaux noms exacts des faits, tables et colonnes : dans la spécification. Les points 1 à 3 et 5 à 10 de la décision modifiée restent en vigueur, au nom près.

## 5. Conséquences

| Fichier | Dépendance | Action proposée |
| --- | --- | --- |
| `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` | point 4, noms | statut seul : « acceptée, modifiée par » cette décision |
| `data/catalogue/` | `modele_d_equipement`, `declarer`, `type_de_vaisseau`, `systeme_prevu`, `emporter` | remplacés par des fiches |
| `crates/world`, `crates/world_db`, `tools/build_table_schemas.py`, `tools/build_world_sql.py`, `schemas/tables/`, `schemas/sql/monde.sql` | lecture, contrôles et tables | adapter ; l'import découpe les fiches en tables |
| `specs/noyau/controles-des-donnees-du-monde.md`, `specs/noyau/stockage-du-monde-postgresql.md` | colonnes, refus par fichier et ligne | à réviser |
| `specs/noyau/catalogue-du-monde.md`, `catalogue-des-vaisseaux.md`, `cargaison.md` | nom et fichiers | à réviser |
| `specs/noyau/mcd/7-catalogue.mcd`, `mcd/12-cargaison.mcd`, MLD engendré | entité « modèle d'équipement » | renommer ; accord de JF requis |
| `crates/kernel`, `crates/observer`, `schemas/facts/` | types de faits `equipment.model.defined` et `equipment.property.declared`, identifiants | renommer avant tout monde durable |
| fichiers `.feature` qui écrivent « modèle d'équipement » | texte des étapes | accord de JF du 2026-11-29 : remplacer ce seul terme par « module de vaisseau », sans toucher à ce qu'ils attendent ; avec le code |
| `tools/system_map/translations/fr.po` | clés de libellé `equipment.*` | à vérifier dans la spécification |
| `docs/glossaire.md` | deux noms | une seule ligne à l'acceptation |

## 6. Pièges

- L'équivalence se contrôle : les faits produits à partir des fiches doivent être ceux d'avant, au renommage près.
- Le statut hérité de la fiche peut masquer une valeur mal qualifiée : la spécification dit comment la corriger et la signaler.
