# Composant : contrôles et signalements des données du monde

- Statut : validée par JF le 2026-11-27 (questions fermées : liste des contrôles, signalement des fiches et des informations, statuts) ; amendement du 2026-11-27 issu du second audit (sections 3.3 et 3.5 à 3.7, QD-I2, QD-T11 à QD-T15) : validé par JF le 2026-11-27 (questions fermées)
- Date : 2026-11-27
- Porte visée : G2 (consolidation du stockage et du chargeur)
- Suppose : `specs/noyau/monde-de-reference.md`, `specs/noyau/stockage-du-monde-postgresql.md`, `specs/noyau/marche-au-lancement.md`, `specs/noyau/cohortes.md`
- Origine : deux audits du schéma `monde` du 2026-11-27

## 1. Objet

Trois défauts des données du monde :

1. des données incohérentes sont acceptées par la base, et pour une partie par le chargeur (un vaisseau à deux propriétaires, deux lignes de même rang) ;
2. des données importées ne deviennent aucun fait, sans que rien ne le dise ;
3. les valeurs du marché et de la population ne déclarent pas leur statut.

Hors périmètre : charger les données aujourd'hui ignorées ; le sens de l'association RELIER (décision reportée par JF) ; tout contrôle sur la composition des identifiants (écarté par JF) ; tout contrôle entre statut et source (écarté par JF au second audit : une valeur RÉEL à la source `aucune` reste acceptée, la décision `docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md` s'applique à la saisie) ; la conversion d'unités.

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

Chaque contrainte est déclarée une seule fois, dans `tools/build_table_schemas.py`, qui l'écrit dans les schémas de table. Le chargeur et `tools/build_world_sql.py` la lisent là. La validation JSON Schema des lignes l'ignore. Les lignes tirées des fiches de catalogue sont contrôlées comme les autres ; leur refus désigne la fiche et le champ (`specs/noyau/fiches-de-catalogue.md`, section 3.6).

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
| `module_de_vaisseau` | `designation`, `categorie_de_systeme`, `etat_initial` |
| `modele_de_foreuse`, `modele_de_mine`, `modele_de_robot` | `designation` |
| `motif_comptable` | `designation`, `sens` |
| `motif_de_creation` | `designation` |
| `organisation` | `nom`, `type` |
| `parametre_affirmable` | `nom`, `nature` |
| `parametre_de_message` | `nom`, `source` |
| `personnage` | `nom` |
| `regle_active` | `version` |
| `regle_de_consignation` | `type_de_fait`, `identifiant_de_message` |
| `source_de_pieces`, `type_d_interface`, `classe_de_vaisseau` | `designation` |
| `systeme_prevu` | `categorie_de_systeme` |
| `vaisseau` | `identite_permanente`, `nom`, `pavillon` |
| `valeur_sourcee` | `valeur`, `unite`, `statut`, `source` |
| `version_de_modele_de_robot` | `numero_de_version` |

S'y ajoutent `statut` et `source` des cinq tables de la section 3.3.

**Unicité.** `bien.code` ; `categorie_de_population.code` ; une ligne de marché par couple (`tenir_marche`, `porter_sur_bien`) ; une cohorte par couple (`habiter`, `relever_de`) ; une version de modèle de robot par couple (`versionner`, `numero_de_version`).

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
| `vaisseau` | exactement un propriétaire ; `amarrer` différent de `constituer_lieu` |
| `valeur_sourcee` et les tables de la section 3.3 | `statut` parmi les six de `CLAUDE.md` |

Dans la base seule, sur des colonnes que les fichiers de données n'ont pas : `rang` unique dans chaque table ; nom de paramètre non vide ; fichier d'import non vide ; empreinte au format SHA-256.

Une colonne ajoutée par une spécification ultérieure déclare ses contraintes avec elle.

### 3.2 Ordre des contrôles dans le chargeur

Les contraintes s'appliquent en dernier, après l'amorçage accepté par le noyau. Un cas déjà refusé garde ainsi son code (par exemple `market_incomplete_line`). Seul un cas aujourd'hui accepté reçoit le code nouveau `world.constraint_violation`, avec le fichier, la ligne et la première colonne en cause. Tables parcourues par nom, lignes dans l'ordre, première violation rapportée.

L'import applique les contrôles du chargeur : des données refusées ne touchent pas la base.

### 3.3 Statut des valeurs du marché, de la population et des équipements emportés

Les entités LIGNE_DE_MARCHÉ (vue 9), CATÉGORIE_DE_POPULATION et COHORTE, et les associations CONSOMMER (vue 10) et EMPORTER (vue 7), reçoivent les attributs `statut` et `source`.

- Un statut par ligne, pour toutes les valeurs de la ligne (choix de JF).
- Les deux sont obligatoires. Leur absence est refusée par `world.value_without_status_or_source`, comme pour `valeur_sourcee`.
- `source` est une clé de `docs/sources.bib` ou `aucune`. Le chargeur ne contrôle pas la clé.
- Les lignes actuelles du marché et de la population portent CHOIX FICTIF et `aucune`, statut déjà écrit dans les spécifications citées ; celles d'`emporter` portent DÉCISION DE CONCEPTION et `aucune` (choix de JF).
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

### 3.5 Contrôles propres au chargeur

La base ne porte pas ces contrôles, ou les refuse sans dire où. Le chargeur les applique avec les contraintes (section 3.2), dans le même parcours ; un cas déjà refusé garde son code.

| Contrôle | Code | Désigne |
| --- | --- | --- |
| l'unité d'une valeur sourcée citée est celle de la colonne qui la cite | `world.constraint_violation` | la valeur, colonne `unite` |
| pas deux lignes de même clé primaire composée | `world.duplicate_identifier` | la seconde ligne, première colonne de la clé |
| aucun texte d'une ligne ne contient le caractère nul | `world.constraint_violation` | la ligne, la colonne |

Un système concretise une catégorie présente dans la classe de son vaisseau : ce contrôle relève du noyau (`specs/noyau/classes-et-prereglages.md`, section 3.9, écart à la recette), plus du chargeur.

Les unités attendues sont déclarées dans `tools/build_table_schemas.py`, qui les écrit dans les schémas de table. Les valeurs sont comparées à l'identique, sans conversion.

| Colonne qui cite | Unité |
| --- | --- |
| `asteroide.contenir_reserve` | `g` |
| `modele_de_foreuse.rendre` | `g/h` |
| `modele_de_foreuse.durer_entre_pannes`, `durer_reparation` | `ms` |
| `modele_de_foreuse.multiplier_fiabilite` | `facteur` |
| `modele_de_foreuse.consommer_pieces`, `source_de_pieces.approvisionner` | `lot` |
| `modele_de_mine.stocker_jours` | `jour` |

La vue 8 écrit déjà `g`, `ms` et `g/h` ; elle reçoit `facteur`, `lot` et `jour`. L'unité devient une colonne lue.

### 3.6 Statut des paramètres de temps

`data/monde-reference/parametres/temps.json` reçoit `statut` et `source`, valables pour `k` et la durée du tick de région : DÉCISION DE CONCEPTION et `aucune` (choix de JF). `schemas/parametres/temps.schema.json` les déclare, avec les six statuts de `CLAUDE.md`. Leur absence est refusée par `world.value_without_status_or_source` ; un statut inconnu l'est comme toute autre erreur de schéma de ce fichier. Ils ne passent dans aucun fait.

### 3.7 Règles du modèle à reprendre avec le chargement

Ces règles portent sur des données pas encore chargées (choix de JF). La spécification qui charge une de ces données reprend la règle et son test.

| Vue du MCD | Règle |
| --- | --- |
| 3 | une interface est fixée à un lieu ou à un robot, exactement l'un des deux |
| 3 | un module de mémoire est dans un robot ou un lieu, exactement l'un des deux |
| 1 | un personnage exerce au plus une fonction, commandement compris |
| 1 | un seul chef par équipage ou organisation |
| 1 | un équipage a au moins un membre |
| 1 | l'allégeance personnelle concorde avec celle de l'équipage |
| 5 | le lieu constitué par un vaisseau n'a pas de propriétaire propre |
| 10 | l'organisation au pouvoir dans un lieu est distincte de son propriétaire |
| 5 | un personnage peut posséder un lieu : aujourd'hui refusé à tort (`world.higher_rank`) |

## 4. Invariants

- **QD-I1** Une contrainte est déclarée à un seul endroit.
- **QD-I2** Le chargeur applique toutes les contraintes de la section 3.1 que la base applique, et les clés primaires composées ; il applique seul les contrôles qui croisent des tables ; la base porte seule les contraintes sur ses colonnes propres.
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
| QD-T05 | section 3.3 | Dans chacune des cinq tables, un statut ou une source absents, ou un statut inconnu, sont refusés. | négatif |
| QD-T06 | QD-I4 | Le monde de référence donne le même FactLog avant et après l'ajout des statuts, paramètres de temps compris. | métamorphique |
| QD-T07 | QD-I5 | Chaque cas de ligne non chargée est signalé et le chargement réussit. | exemple |
| QD-T08 | QD-I5 | Une colonne remplie non lue est signalée une fois, avec son nombre de lignes. | exemple |
| QD-T09 | section 3.4 | Fichiers et base donnent les mêmes signalements. | métamorphique, avec base |
| QD-T10 | section 3.4 | Les quatre émetteurs écrivent les codes sur la sortie d'erreur sans changer leur code de sortie. | exemple, avec base pour `world_db` |
| QD-T11 | section 3.5 | Pour chacune des huit colonnes citantes, une valeur d'une autre unité est refusée. | négatif |
| QD-T12 | section 3.5 | Un système concrétisant une catégorie absente de la classe de son vaisseau est refusé par le noyau. | négatif |
| QD-T13 | QD-I2 | Une ligne en double dans `etre_affirmable` ou `relier` est refusée par le chargeur avec sa position. | négatif |
| QD-T14 | section 3.5 | Un texte contenant le caractère nul est refusé par le chargeur avec sa ligne et sa colonne. | négatif |
| QD-T15 | section 3.6 | Paramètres de temps sans statut, sans source ou au statut inconnu : refusés. | négatif |

## 6. Cas limites

- Table vide ou colonne entièrement vide : aucun signalement.
- Ligne non chargée : ses colonnes ne sont pas signalées en plus.
- Couple d'unicité dont une colonne est absente : pas de violation d'unicité.
- Valeurs d'une même ligne, ou des deux paramètres de temps, qui prendraient des statuts différents : revenir devant JF.
- Valeur citée par deux colonnes d'unités différentes : refusée.
- Valeur citée par aucune colonne : unité non contrôlée, ligne signalée.

## 7. Questions ouvertes

- Sens de l'association RELIER : à décider avant toute règle qui la lit ; ne bloque aucun test.

## 8. Sources

Aucune : composant technique.
