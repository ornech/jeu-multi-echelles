# Composant : monde de référence (tables, schémas, chargeur)

- Statut : proposée, à valider par JF
- Date : 2026-11-22
- Porte visée : G1
- Origine : décisions de JF du 2026-11-22 (« Monde de référence : spécification d'abord, pas de code »)

## 1. Objet

Définir le monde de référence : une description de l'état initial, selon le modèle logique de données (MLD) dérivé du MCD validé (une table par entité, identifiants stables écrits dans les données, liens par clés étrangères). Ce n'est pas une histoire de faits : les faits de création en sont déduits par le chargeur, qui les soumet au noyau. Le noyau ne lit jamais de fichier.

Cette spécification ne contient aucun code de chargeur. Elle est accompagnée d'un outil de génération du MLD (`tools/build_mld.py`) et de ses tests, que JF a demandés explicitement (point 2 des décisions) ; les vues du MCD ne sont pas modifiées.

## 2. Le MLD généré

### 2.1 Chaîne de génération

1. Les six vues `specs/noyau/mcd/*.mcd` ne portent la définition complète d'une entité que dans leur vue d'origine ; ailleurs l'entité n'a que son identifiant.
2. `python3 tools/build_mld.py` fusionne les vues **par nom d'entité**, en gardant la définition complète, puis appelle Mocodo (`-t text:c debug`).
3. Sorties versionnées dans `specs/noyau/mld/` : `mcd-fusionne.mcd` (MCD fusionné), `mld.txt` (MLD lisible), `mld.tsv` (MLD tabulaire : une ligne par colonne, avec la nature — clé primaire, clé étrangère, attribut migré —, la facultativité, les unicités et l'association d'origine).
4. `python3 tools/build_mld.py --check` échoue si ces fichiers ne sont pas ceux que les vues produisent ; `tools/verifier.sh` l'appelle (étape 5).
5. L'outil refuse : deux définitions complètes différentes d'une même entité, deux identifiants différents, une association présente dans deux vues, une association sur une entité définie dans aucune vue, un nom répété dans une vue. Tests : `tests/tools/test_build_mld.py`.

### 2.2 Deux adaptations, faites sur le MCD fusionné et jamais sur les vues

- **Soulignement de l'identifiant.** Mocodo 4.3.3 prend le premier attribut de l'entité pour l'identifiant et lit un « _ » initial comme son contraire. Les vues écrivent `_id x` ; sans retrait du « _ », le MLD n'aurait ni clé primaire ni clé étrangère. L'outil retire ce « _ » dans le MCD fusionné.
- **Virgules dans une parenthèse.** Mocodo coupe sur toutes les virgules ; `type (manifeste, données de vol, plan de vol…)` de PIÈCE est donc écrit avec des « ; » dans le MCD fusionné.

### 2.3 Choix que le MLD révèle (à valider par JF)

Le MLD complet est dans [specs/noyau/mld/mld.txt](mld/mld.txt) (20 tables d'entités, 2 tables d'association : RELIER et S_APPLIQUER). Ce que Mocodo a décidé sans que le MCD le dise :

| # | Constat | Conséquence retenue |
| --- | --- | --- |
| M1 | **Attributs d'association migrés.** `fonction` et `durée` de DÉTENIR_AUTORITÉ_ORGANISATION et de DÉTENIR_AUTORITÉ_ÉQUIPAGE sont migrés dans PERSONNAGE, en deux paires distinctes ; `date de synchronisation` de SERVIR_JOURNAL dans ROBOT. | Les colonnes sont rattachées à leur association (§3.2). Le MLD ne dit pas qu'une seule des deux fonctions peut être renseignée (voir M4). |
| M2 | **Entités réduites à l'identifiant : sans table.** JOUEUR et TYPE_DE_VAISSEAU n'ont pas de table. `id compte` devient une colonne ordinaire de PERSONNAGE (unique, facultative) ; `id type de vaisseau` une colonne ordinaire de VAISSEAU (obligatoire). Mocodo fait de même sur un exemple minimal (constaté). | Ces deux colonnes ne sont pas des clés étrangères : `id type de vaisseau` est une chaîne, identifiant du registre des recettes de vaisseau (cohérent avec `vessel_type` du schéma du fait) ; `id compte` est une chaîne opaque fournie par le serveur. |
| M3 | **Associations (1,1)–(0,1) et (1,1)–(0,N).** La clé étrangère va dans la table du côté (1,1) (obligatoire) ou (0,1) (facultative). Les liens (0,1)–(0,1) portent une unicité (marquée ¹ ², ³ dans `mld.txt`). | Colonne obligatoire si le MLD la marque `!`, facultative si `?`. |
| M4 | **Exclusions non portées.** Propriétaire personnage ou organisation (MCD-7), amarré ou en vol (MCD-8), autorité d'équipage ou d'organisation, minimums (1,N) côté « N » (un vaisseau a au moins un système ; un équipage au moins un membre) : le MLD les ignore. | Le chargeur les vérifie (§5) ; elles sont déjà des exigences du MCD. |
| M5 | **Colonnes en double.** Un même couple de tables porte plusieurs liens (PERSONNAGE → ÉQUIPAGE ×3, → ORGANISATION ×3 ; VAISSEAU → LIEU ×2 et → PERSONNAGE ×2). Mocodo les numérote (`id lieu 1`, `id lieu 2`). | Le MLD lisible garde la numérotation ; le fichier de données nomme la colonne d'après l'association (§3.2), car `id lieu 2` ne dit rien. |
| M6 | **Attributs ordinaires sans facultativité.** Le MCD ne dit pas si `quartier`, `archétype`, `statut`, `état`, `modules`, `nom`, `pavillon`… sont obligatoires ; Mocodo ne marque que les liens. | Voir Q2 : la valeur par défaut proposée est « facultatif dans le schéma », ce qui évite d'inventer une valeur. |
| M7 | **Tables sans attribut propre.** JOURNAL, MÉMOIRE, ÉQUIPAGE n'ont que leur identifiant et leurs liens. | Aucune. |

## 3. Les fichiers de données

### 3.1 Structure

`data/monde-reference/<table>.json` : un fichier par table du MLD, nom ASCII en minuscules (`lieu.json`, `personnage.json`, `vaisseau.json`, `journal.json`, `robot.json`, `systeme.json`, `composant.json`, `interface.json`). Chaque fichier est un tableau JSON de lignes ; une ligne est un objet dont les clés sont les colonnes (§3.2). Un fichier absent est une table vide ; un fichier dont le nom n'est pas celui d'une table du MLD est refusé.

Les identifiants sont des entiers ≥ 0, écrits dans les données, **uniques dans tout le monde de référence** (et non par table), car le noyau tient une table unique identifiant → nature (`creation::known`). Tension avec `specs/noyau/entites.md` (Q8 : identifiants attribués par blocs de région) : voir Q3.

### 3.2 Schémas de table : engendrés à partir du MLD

**Choix : les schémas sont engendrés, non écrits à la main.** Raison : une seule source, le MLD, lui-même engendré du MCD validé. Un schéma écrit à la main puis comparé au MLD ferait deux sources et un test de plus pour les rapprocher. Le générateur (`tools/build_table_schemas.py`, prochain outil, spécifié ici et non écrit) lit `mld.tsv` et écrit `schemas/tables/<table>.schema.json` ; `verifier.sh` contrôle qu'ils sont à jour, comme pour le MLD.

Règles de génération, par colonne du TSV :

| Nature (TSV) | Clé JSON | Type |
| --- | --- | --- |
| clé primaire | `id` | entier ≥ 0, obligatoire |
| clé étrangère | nom de l'association en ASCII minuscules (`amarrer`, `constituer_lieu`, `posseder_par_personnage`) | entier ≥ 0 ; obligatoire si `!`, sinon `null` permis |
| attribut migré d'une association | `<association>_<attribut>` (`detenir_autorite_equipage_fonction`) | chaîne non vide, facultative |
| attribut ordinaire | nom en ASCII minuscules, espaces en « _ » (`etablissement`, `identite_permanente`) | chaîne non vide, facultative (Q2) |
| clé étrangère « ex » (M2) | nom de l'association | chaîne non vide ; obligatoire si `!` |

Chaque schéma porte `additionalProperties: false`. L'ensemble des clés de la clé primaire composite (RELIER, S_APPLIQUER) est obligatoire. Les types sont les seuls que le TSV permet de déduire (le MCD n'a pas de types de données) ; si JF veut des types plus fins (entier pour `tick`, énumération pour `catégorie`), ils s'écrivent dans le MCD (`attribut [TYPE]`, syntaxe de Mocodo) et le MLD les reprend.

Écart avec la consigne : les clés JSON ne reprennent pas verbatim les noms du MLD (M5 : `id lieu 1`, `id lieu 2` seraient illisibles). Le TSV garde les noms Mocodo ; le générateur applique la table ci-dessus.

### 3.3 Contenu minimal

Les identifiants sont ceux proposés ; rien d'autre que le demandé n'existe, hormis ce que les liens obligatoires imposent (Q1).

| Table | Lignes |
| --- | --- |
| lieu | B1 (station) ; le lieu que constitue l'Aube |
| personnage | Alma ; Gabriel (tous deux dans B1) |
| vaisseau | Aube (propriétaire Alma, amarrée à B1, type `light_freighter`) |
| journal | journal d'Alma (droits : Alma ; original : Aube) |
| robot | R1 (sert ce journal) |
| interface | la prise de R1 |
| systeme, composant | ceux de la recette `light_freighter` (10 systèmes, 12 composants), imposés par le type |

Extrait (valeurs entre guillemets : fournies par JF ; `null` : lien facultatif absent ; valeurs non données : questions Q2, Q4, Q5) :

`lieu.json`

```json
[
  {"id": 1, "etablissement": "B1", "contenir_lieu": null, "controler_lieu": null},
  {"id": 2, "contenir_lieu": null, "controler_lieu": null}
]
```

`personnage.json`

```json
[
  {"id": 3, "se_trouver_personnage": 1},
  {"id": 4, "se_trouver_personnage": 1}
]
```

`vaisseau.json`

```json
[
  {"id": 5, "nom": "Aube", "etre_de_type": "light_freighter",
   "constituer_lieu": 2, "amarrer": 1, "posseder_par_personnage": 3}
]
```

`journal.json` : `[{"id": 6, "detenir_droits": 3, "placer_original": 5}]`.
`robot.json` : `[{"id": 7, "servir_journal": 6, "se_trouver_robot": 2, "equiper_robot": 8}]`.
`interface.json` : `[{"id": 8, "equiper_lieu": null}]`.

Les noms de personnages (Alma, Gabriel) et de robot (R1) ne sont pas des colonnes du MLD : le MCD n'a pas d'attribut « nom » pour PERSONNAGE ni ROBOT (Q6).

## 4. Correspondance tables → faits de création

Source : `docs/decisions/2026-11-22-faits-de-creation-complets.md` (acceptée). Genre `world`, émetteur `world-engine`, `reason` = motif du registre (Q7). Ordre de chargement, lignes d'une table par identifiant croissant :

| Rang | Table lue | Fait soumis | Champs tirés des tables |
| --- | --- | --- | --- |
| 1 | lieu, lignes **non** désignées par `vaisseau.constituer_lieu` | `place.creation.completed` | `place` = `id` ; `enclosing_place` = `contenir_lieu` si non nul |
| 2 | personnage | `character.creation.completed` | `character` = `id` ; `place` = `se_trouver_personnage` |
| 3 | vaisseau (+ lieu désigné par `constituer_lieu`, + systeme, composant du vaisseau) | `vessel.registration.completed` | `vessel`, `owner` (personnage ou organisation, un seul), `vessel_type`, `place` = `constituer_lieu`, `moored_at` = `amarrer`, `permanent_identity`, `name`, `flag`, `systems` (+ `components`) |
| 4 | journal | `logbook.creation.completed` | `logbook`, `rights_holder` = `detenir_droits`, `original_vessel` = `placer_original` |
| 5 | robot (+ interface) | `robot.creation.completed` | `robot`, `logbook` = `servir_journal`, `place` = `se_trouver_robot`, `interface_port` = `equiper_robot`, `interface_type` = `type` de l'interface |

Ordre : chaque lien obligatoire ne désigne qu'une entité déjà créée (lieu → personnage → vaisseau, qui a besoin du propriétaire et du lieu d'amarrage → journal, qui a besoin du personnage et du vaisseau → robot, qui a besoin du journal et du lieu). Le chargeur calcule cet ordre par table ; il refuse un monde dont un lien pointe vers une entité de rang supérieur (§5).

Le lieu constitué par un vaisseau n'est pas créé par `place.creation.completed` : c'est le fait d'enregistrement du vaisseau qui le crée (`creation::known` le confirme). La ligne de `lieu.json` qui lui correspond ne produit donc aucun fait de lieu.

**Colonnes sans champ de fait.** `date de synchronisation` (égale au tick de création, la décision n'y met pas de champ), `modules` (ROBOT), `statut` et `état` (PERSONNAGE), `état` (COMPOSANT) : voir Q4. Les attributs de LIEU et de PERSONNAGE sont portés par leur fait ; leurs noms sont fixés au codage (décision citée).

## 5. Chargeur : crate séparé

Crate `crates/world` (avec `std`), dépendant du noyau ; le noyau ne dépend pas de lui. Il :

1. lit chaque `data/monde-reference/*.json` ;
2. valide chaque ligne contre le schéma de sa table ;
3. vérifie : unicité globale des identifiants ; chaque clé étrangère désigne une ligne existante de la bonne table ; liens obligatoires présents ; exclusions du MCD (M4) ; rang de création (§4) ;
4. soumet les faits dans l'ordre du §4, au tick 0 ;
5. s'arrête à la première erreur, avec la table, la ligne (identifiant) et la colonne en cause. Aucune chaîne affichable (A12) : l'erreur porte un identifiant de cause et des clés, pas un texte.

Les scénarios Gherkin des règles restent autonomes : ils ne partent pas du monde de référence.

## 6. Tests prévus

Un `.feature` du chargeur (à écrire et à faire valider après cette spécification) et des tests Rust pour les garanties techniques :

| # | Test | Attendu |
| --- | --- | --- |
| W1 | Chargement du monde minimal | succès ; cinq faits de création, dans l'ordre du §4 ; état reconstruit : B1 et le lieu de l'Aube existent ; Alma et Gabriel sont dans B1 ; l'Aube est amarrée à B1, possédée par Alma ; le journal d'Alma a pour détenteur Alma et pour original l'Aube ; R1 sert ce journal |
| W2 | Reproductibilité | même fichiers → mêmes faits, même suite d'identifiants |
| W3 | Clé étrangère cassée (`amarrer: 99`) | refusé, cause « lien vers une ligne inexistante », table et colonne nommées ; aucun fait soumis |
| W4 | Lien obligatoire absent (`constituer_lieu` retiré) | refusé, cause « lien obligatoire absent » |
| W5 | Lien vers un rang supérieur (le journal désigne un robot) | refusé |
| W6 | Propriétaire double (personnage et organisation) ou nul | refusé (MCD-7) |
| W7 | Amarré et en vol, ou ni l'un ni l'autre | refusé (MCD-8) |
| W8 | Identifiant en double, d'une table à l'autre | refusé |
| W9 | Colonne inconnue, type faux, fichier de nom inconnu | refusé par le schéma |
| W10 | Le chargeur n'appelle le noyau que par ses faits ; le noyau ne dépend pas de `crates/world` | test de dépendances (comme `structure-du-depot.md`) |
| W11 | Schémas à jour par rapport au MLD | `verifier.sh` échoue sinon |

## 7. Questions ouvertes

- **Q1. « Rien d'autre » et liens obligatoires.** Le MLD impose, pour l'Aube : un lieu qu'elle constitue (CONSTITUER_LIEU), les systèmes et composants de sa recette. Pour R1 : une interface. Je les inclus. Faut-il aussi que le chargeur les engendre depuis la recette (ids attribués par lui) plutôt que de les écrire dans `systeme.json` et `composant.json` ? Défaut retenu : écrits dans les données, vérifiés contre la recette par le validateur.
- **Q2. Attributs ordinaires obligatoires ou non.** Défaut : facultatifs dans le schéma. Mais `vessel.registration.completed` exige `permanent_identity`, `name`, `flag` non vides : **JF doit fournir l'identité permanente et le pavillon de l'Aube** (le nom, Aube, est donné). Mêmes questions : établissement, quartier, archétype de B1 (le fait de lieu les porte, noms fixés au codage) ; statut et état de chaque personnage.
- **Q3. Identifiants écrits dans les données et blocs de région** (`entites.md`, Q8). Défaut : entiers fixes (B1 = 1 … composants 19 à 30), dans un bloc réservé au monde de référence. À confirmer.
- **Q4. Colonnes sans champ de fait** (§4). Défaut : le chargeur lit et valide ces colonnes mais ne les soumet pas, tant qu'aucun fait ne les porte ; sinon il faut ajouter des champs aux faits de création ou retirer les attributs du MCD.
- **Q5. Où est Alma ?** Alma est dans B1. Or la règle 2 du journal exige que l'auteur soit « là où est l'original » ; l'original est dans le lieu que constitue l'Aube (`original_place`), pas dans B1. Avec ce monde, `logbook.entry.add` par Alma est refusé (`logbook.original_unreachable`). Sans objet pour le chargement (les règles Gherkin ne partent pas du monde de référence) ; à savoir si ce monde doit servir plus tard à une démonstration. Même question pour R1 : défaut, dans le lieu de l'Aube.
- **Q6. Noms de personnages et du robot.** Le MCD n'a pas d'attribut « nom » pour PERSONNAGE ni ROBOT ; Alma, Gabriel et R1 n'ont donc aucune colonne. Les ajouter au MCD (décision de JF) ou les garder dans un fichier de libellés hors noyau (A12) ?
- **Q7. Motif de création.** Un identifiant de registre (par exemple `reference_world`, la décision cite « monde de référence ») est à ajouter au registre des motifs.
- **Q8. Tick de création.** Défaut : tick 0 pour les cinq faits (ordre d'inscription fait foi).
- **Q9. Fichiers absents.** Défaut : absent = table vide. Alternative : exiger les 22 fichiers.
- **Q10. Statut de `light_freighter`.** Fiction documentée provisoire (R5) ; le monde de référence en hérite et ne doit pas se lire comme règle de jeu.
