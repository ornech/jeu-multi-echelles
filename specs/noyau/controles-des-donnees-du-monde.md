# Composant : contrôles et signalements des données du monde

- Statut : validée par JF le 2026-11-27 (questions fermées : liste des contrôles, signalement des fiches et des informations, statuts)
- Date : 2026-11-27
- Porte visée : G2 (consolidation du stockage et du chargeur)
- Suppose : `specs/noyau/monde-de-reference.md`, `specs/noyau/stockage-du-monde-postgresql.md`, `specs/noyau/marche-au-lancement.md`, `specs/noyau/cohortes.md`
- Origine : audit du schéma `monde` du 2026-11-27

## 1. Objet

Trois défauts des données du monde :

1. des données incohérentes sont acceptées par la base, et pour une partie par le chargeur (un vaisseau à deux propriétaires, deux lignes de même rang) ;
2. des données importées ne deviennent aucun fait, sans que rien ne le dise ;
3. les valeurs du marché et de la population ne déclarent pas leur statut.

Hors périmètre : charger les données aujourd'hui ignorées ; le sens de l'association RELIER (décision reportée par JF) ; tout contrôle sur la composition des identifiants (écarté par JF) ; la cohérence entre statut et source (décision `docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md`).

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| chaque valeur du monde déclare son statut | `CLAUDE.md` |
| une valeur de catalogue garde un statut obligatoire | décision citée, S1 |
| aucune chaîne affichable (A12) | `docs/decisions/2026-11-20-internationalisation.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | modèle de données | MCD puis MLD |
| entrée | données du monde | fichiers ou base |
| sortie | schémas de table | portent les contraintes (clé `x-constraints`) |
| sortie | `schemas/sql/monde.sql` | les mêmes contraintes en SQL |
| sortie | refus | code, fichier, ligne, colonne |
| sortie | signalements | codes, sur la sortie d'erreur |

### 3.1 Contraintes

Chaque contrainte est déclarée une seule fois, dans `tools/build_table_schemas.py`, qui l'écrit dans les schémas de table. Le chargeur et `tools/build_world_sql.py` la lisent là. La validation JSON Schema des lignes l'ignore.

**Colonnes obligatoires.**

| Table | Colonnes |
| --- | --- |
| `asteroide` | `designation`, `classe_spectrale` |
| `bien` | `code`, `designation`, `unite` |
| `categorie_d_entree` | `designation` |
| `categorie_de_population` | `code`, `designation` |
| `cohorte` | `effectif` |
| `composant` | `etat` |
| `consommation_par_habitant` | `quantite_pour_mille_habitants`, `duree_de_periode` |
| `emporter` | `quantite` |
| `ligne_de_marche` | les dix valeurs, de `stock_initial` à `sensibilite_du_prix` |
| `modele_d_equipement` | `designation`, `categorie_de_systeme`, `etat_initial` |
| `modele_de_foreuse`, `modele_de_mine`, `modele_de_robot` | `designation` |
| `motif_comptable` | `designation`, `sens` |
| `motif_de_creation` | `designation` |
| `organisation` | `nom`, `type` |
| `parametre_affirmable` | `nom`, `nature` |
| `parametre_de_message` | `nom`, `source` |
| `personnage` | `nom` |
| `regle_active` | `version` |
| `regle_de_consignation` | `type_de_fait`, `identifiant_de_message` |
| `source_de_pieces`, `type_d_interface`, `type_de_vaisseau` | `designation` |
| `systeme_prevu` | `categorie_de_systeme` |
| `vaisseau` | `identite_permanente`, `nom`, `pavillon` |
| `valeur_sourcee` | `valeur`, `unite`, `statut`, `source` |
| `version_de_modele_de_robot` | `numero_de_version` |

S'y ajoutent `statut` et `source` des quatre tables de la section 3.3.

**Unicité.** `bien.code` ; `categorie_de_population.code` ; une ligne de marché par couple (`tenir_marche`, `porter_sur_bien`) ; une cohorte par couple (`habiter`, `relever_de`).

**Cohérence.** Une colonne absente ne viole ni une borne ni une liste de valeurs.

| Table | Contrainte |
| --- | --- |
| `categorie_de_population` | les cinq colonnes de départ et `motif_de_depart` : toutes ou aucune |
| `categorie_de_population` | `rang_de_service` > 0 ; `seuil_de_troubles` ≤ `seuil_de_depart` < 1000 ; `rythme_de_depart` ≤ 1000 |
| `composant` | déposé ou intégré, exactement l'un |
| `consommation_par_habitant` | `duree_de_periode` > 0 |
| `emporter` | `quantite` > 0 |
| `entree` | écrite par un personnage ou par un robot, exactement l'un |
| `lieu` | au plus un propriétaire ; un lieu ne se contient pas lui-même |
| `ligne_de_marche` | `duree_de_periode`, `premiere_echeance`, `prix_de_reference`, `couverture` > 0 |
| `motif_comptable` | `sens` : `creation` ou `destruction` |
| `motif_de_creation` | `admis_en_genese` : 0 ou 1 |
| `parametre_affirmable` | `nature` : `text`, ou `entity:` suivi d'une nature d'entité |
| `parametre_de_message` | `source` : `base` ou `tick` |
| `personnage` | au plus un ravisseur ; au plus une autorité ; fonction et durée d'une autorité seulement avec elle |
| `vaisseau` | exactement un propriétaire |
| `valeur_sourcee` et les tables de la section 3.3 | `statut` parmi les six de `CLAUDE.md` |

Dans la base seule, sur des colonnes que les fichiers de données n'ont pas : `rang` unique dans chaque table ; nom de paramètre non vide ; fichier d'import non vide ; empreinte au format SHA-256.

Une colonne ajoutée par une spécification ultérieure déclare ses contraintes avec elle.

### 3.2 Ordre des contrôles dans le chargeur

Les contraintes s'appliquent en dernier, après l'amorçage accepté par le noyau. Un cas déjà refusé garde ainsi son code (par exemple `market_incomplete_line`). Seul un cas aujourd'hui accepté reçoit le code nouveau `world.constraint_violation`, avec le fichier, la ligne et la première colonne en cause. Tables parcourues par nom, lignes dans l'ordre, première violation rapportée.

L'import applique les contrôles du chargeur : des données refusées ne touchent pas la base.

### 3.3 Statut des valeurs du marché et de la population

Les entités LIGNE_DE_MARCHÉ (vue 9), CATÉGORIE_DE_POPULATION et COHORTE, et l'association CONSOMMER (vue 10), reçoivent les attributs `statut` et `source`.

- Un statut par ligne, pour toutes les valeurs de la ligne (choix de JF).
- Les deux sont obligatoires. Leur absence est refusée par `world.value_without_status_or_source`, comme pour `valeur_sourcee`.
- `source` est une clé de `docs/sources.bib` ou `aucune`. Le chargeur ne contrôle pas la clé.
- Les lignes actuelles portent CHOIX FICTIF et `aucune`, statut déjà écrit dans les spécifications citées.
- Ils ne passent dans aucun fait : le FactLog est inchangé.

### 3.4 Données non chargées

Une donnée est **non chargée** quand elle ne devient aucun fait et n'entre dans aucun contrôle propre au chargeur. La seule vérification d'une référence, ou d'une contrainte de la section 3.1, ne compte pas comme un usage. Une donnée non chargée est signalée, jamais refusée.

| Code | Cas | Précisions données |
| --- | --- | --- |
| `world.row_not_loaded` | ligne entière non chargée | table, position de la ligne |
| `world.column_not_loaded` | colonne remplie non chargée, dans des lignes par ailleurs chargées | table, colonne, nombre de lignes |

Lignes concernées aujourd'hui : toute ligne de `alarme`, `annotation`, `entree`, `equipage`, `memoire`, `piece`, `relier`, `segment_trajectoire` ; une ligne de `statuts` portant un attribut ; un `composant` déposé dans un lieu ; une `interface` qui n'est la prise d'aucun robot ; une `valeur_sourcee` qu'aucun modèle ne cite ; un `type_affirmable` qu'aucune catégorie d'entrée ne retient, et ses paramètres.

Colonnes : le chargeur déclare par table celles qu'il lit ; toute autre colonne remplie est signalée. Une colonne nouvelle est donc signalée tant que le chargeur ne la déclare pas. La clé primaire, `statut` et `source` des valeurs ne sont jamais signalés.

La position est celle de la colonne `rang` : les signalements sont les mêmes depuis les fichiers et depuis la base. Ordre : par table, puis position ou colonne.

Émetteurs, sur la sortie d'erreur : `world_db import`, `world_db check` (sur les fichiers), le lancement du serveur, et l'outil d'observation quand il a produit sa page ; s'il échoue, seul son message d'erreur sort. Un signalement ne change ni le code de sortie ni le FactLog. Un refus l'emporte : aucun signalement n'accompagne des données refusées.

## 4. Invariants

- **QD-I1** Une contrainte est déclarée à un seul endroit.
- **QD-I2** Le chargeur et la base appliquent la même liste ; seules les contraintes sur des colonnes propres à la base leur échappent.
- **QD-I3** Un cas refusé avant ce composant garde son code.
- **QD-I4** Ni les statuts ni les signalements ne changent un octet du FactLog.
- **QD-I5** Toute donnée remplie est chargée, contrôlée ou signalée.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| QD-T01 | QD-I1 | Chaque contrainte de la section 3.1 figure dans les schémas de table et dans `monde.sql`. | exemple |
| QD-T02 | section 3.1 | Chaque contrainte violée est refusée par le chargeur. | négatif |
| QD-T03 | QD-I2 | La base refuse la violation de chaque forme de contrainte. | négatif, avec base |
| QD-T04 | QD-I3 | Une ligne de marché incomplète garde son code. | exemple |
| QD-T05 | section 3.3 | Dans chacune des quatre tables, un statut ou une source absents, ou un statut inconnu, sont refusés. | négatif |
| QD-T06 | QD-I4 | Le monde de référence donne le même FactLog avant et après l'ajout des statuts. | métamorphique |
| QD-T07 | QD-I5 | Chaque cas de ligne non chargée est signalé et le chargement réussit. | exemple |
| QD-T08 | QD-I5 | Une colonne remplie non lue est signalée une fois, avec son nombre de lignes. | exemple |
| QD-T09 | section 3.4 | Fichiers et base donnent les mêmes signalements. | métamorphique, avec base |
| QD-T10 | section 3.4 | Les quatre émetteurs écrivent les codes sur la sortie d'erreur sans changer leur code de sortie. | exemple, avec base pour `world_db` |

## 6. Cas limites

- Table vide ou colonne entièrement vide : aucun signalement.
- Ligne non chargée : ses colonnes ne sont pas signalées en plus.
- Couple d'unicité dont une colonne est absente : pas de violation d'unicité.
- Valeurs d'une même ligne qui prendraient des statuts différents : le statut par ligne ne suffit plus ; revenir devant JF.

## 7. Questions ouvertes

- Sens de l'association RELIER : à décider avant toute règle qui la lit ; ne bloque aucun test.

## 8. Sources

Aucune : composant technique.
