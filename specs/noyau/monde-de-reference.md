# Composant : monde de référence (tables, schémas, chargeur)

- Statut : proposée, à valider par JF (valeurs R5 acceptées le 2026-11-22)
- Date : 2026-11-22
- Porte visée : G1
- Origine : décisions de JF du 2026-11-22 (« Monde de référence : spécification d'abord, pas de code »)

## 1. Objet

Définir le monde de référence : une description de l'état initial, selon le modèle logique de données (MLD) dérivé du MCD validé (une table par entité, identifiants stables écrits dans les données, liens par clés étrangères). Ce n'est pas une histoire de faits : les faits de création en sont déduits par le chargeur, qui les soumet au noyau. Le noyau ne lit jamais de fichier.

**Ordre de chargement : faits de définition, puis faits de création.** Les définitions (classes de vaisseau, modèles de robot, catégories, interfaces, motifs) sont décrites dans `specs/noyau/catalogue-du-monde.md` ; ce document ne traite que les données de création. Aucune donnée du monde n'est codée en dur dans le Rust (`docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md`, proposée).

Cette spécification ne contient aucun code de chargeur et ne modifie pas le noyau. Elle s'appuie sur `tools/build_mld.py` et ses tests.

## 2. Le MLD généré

### 2.1 Chaîne de génération

1. Les sept vues `specs/noyau/mcd/*.mcd` ne portent la définition complète d'une entité que dans leur vue d'origine ; ailleurs l'entité n'a que son identifiant.
2. `python3 tools/build_mld.py` fusionne les vues **par nom d'entité**, en gardant la définition complète, puis appelle Mocodo (`-t text:c debug`).
3. Sorties versionnées dans `specs/noyau/mld/` : `mcd-fusionne.mcd` (MCD fusionné), `mld.txt` (MLD lisible), `mld.tsv` (MLD tabulaire : une ligne par colonne, avec la nature — clé primaire, clé étrangère, attribut migré —, la facultativité, les unicités et l'association d'origine).
4. `python3 tools/build_mld.py --check` échoue si ces fichiers ne sont pas ceux que les vues produisent ; `tools/verifier.sh` l'appelle (étape 5).
5. L'outil refuse : deux définitions complètes différentes d'une même entité, deux identifiants différents, une association présente dans deux vues, une association sur une entité définie dans aucune vue, un nom répété dans une vue. Tests : `tests/tools/test_build_mld.py`.

### 2.2 Notation des vues

Les vues sont écrites dans la notation de Mocodo 4.3.3 : premier attribut = identifiant (sans « _ », qui signifie « pas identifiant »), aucune virgule dans un attribut ; la liste des types de PIÈCE est en commentaire. L'outil ne transforme plus rien : il refuse un identifiant commençant par « _ » et une parenthèse dans un attribut.

### 2.3 Choix que le MLD révèle (à valider par JF)

Le MLD complet est dans [specs/noyau/mld/mld.txt](mld/mld.txt) (tables d'entités et 1 table d'association : RELIER ; décompte exact dans le fichier). Ce que Mocodo a décidé sans que le MCD le dise :

| # | Constat | Conséquence retenue |
| --- | --- | --- |
| M1 | **Attributs d'association migrés.** `fonction` et `durée` de DÉTENIR_AUTORITÉ_ORGANISATION et de DÉTENIR_AUTORITÉ_ÉQUIPAGE sont migrés dans PERSONNAGE, en deux paires distinctes ; `date de synchronisation` de SERVIR_JOURNAL dans ROBOT. | Les colonnes sont rattachées à leur association (§3.2). Le MLD ne dit pas qu'une seule des deux fonctions peut être renseignée (voir M4). |
| M2 | **Entités réduites à l'identifiant : sans table.** JOUEUR n'a pas de table : `id compte` devient une colonne ordinaire de PERSONNAGE (unique, facultative). CLASSE_DE_VAISSEAU a une table depuis la vue 7 (désignation) : `id classe de vaisseau` est une clé étrangère de VAISSEAU (obligatoire). Mocodo fait de même sur un exemple minimal (constaté). | `id compte` n'est pas une clé étrangère : chaîne opaque fournie par le serveur. `id classe de vaisseau` désigne un type défini par un fait de définition du catalogue (`catalogue-du-monde.md`). |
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

Chaque schéma porte `additionalProperties: false`. L'ensemble des clés de la clé primaire composite (RELIER) est obligatoire. Les types sont les seuls que le TSV permet de déduire (le MCD n'a pas de types de données) ; si JF veut des types plus fins (entier pour `tick`, énumération pour `catégorie`), ils s'écrivent dans le MCD (`attribut [TYPE]`, syntaxe de Mocodo) et le MLD les reprend.

Chaque schéma porte aussi ses contraintes (`x-constraints`, `specs/noyau/controles-des-donnees-du-monde.md`).

Compléments choisis par JF le 2026-11-27 : les ticks (ALARME, ANNOTATION, ENTRÉE, SEGMENT_TRAJECTOIRE) et la date de synchronisation de ROBOT sont des entiers ≥ 0 ; la ligature « œ » s'écrit « oe » dans les noms.

Écart avec la consigne : les clés JSON ne reprennent pas verbatim les noms du MLD (M5 : `id lieu 1`, `id lieu 2` seraient illisibles). Le TSV garde les noms Mocodo ; le générateur applique la table ci-dessus.

### 3.3 Contenu minimal

Alma est dans l'Aube au départ ; Gabriel est à B1 (décision de JF). Les identifiants sont ceux proposés ; rien d'autre que le demandé n'existe, hormis ce que les liens obligatoires imposent (Q1).

| Table | Lignes |
| --- | --- |
| lieu | B1 (station) ; le lieu que constitue l'Aube |
| personnage | Alma (dans l'Aube) ; Gabriel (dans B1) |
| vaisseau | Aube (propriétaire Alma, amarrée à B1, type `light_freighter`) |
| journal | journal d'Alma (droits : Alma ; original : Aube) |
| robot | R1 (sert ce journal, dans le lieu de l'Aube) |
| interface | la prise de R1 |
| systeme, composant | ceux de la classe `light_freighter` (10 systèmes ; modules : `specs/noyau/calibrage-du-cargo-temoin.md`, section 3) |
| caisson | ceux de la soute de l'Aube, vides (`specs/noyau/cargaison.md`, section 3.2) |

**Valeurs de fiction provisoire [R5], acceptées par JF le 2026-11-22 telles quelles** : elles n'ont aucune source et ne se lisent pas comme règle de jeu. Le pavillon (`libre`) deviendra un lien vers l'autorité d'immatriculation lorsque ce concept sera spécifié.

| Donnée | Valeur proposée |
| --- | --- |
| Aube, identité permanente | `AUB-0001` |
| Aube, pavillon | `libre` |
| B1, établissement | `B1` (donné par JF) |
| B1, quartier | `quartier-des-quais` |
| B1, archétype | `station-relais` |
| Alma, Gabriel : statut | `actif` |
| Alma, Gabriel : état | `valide` |

Extrait (`null` : lien facultatif absent ; les valeurs ci-dessus ne sont pas recopiées, un fait à un seul endroit : elles iront dans les fichiers de données) :

`lieu.json` : `[{"id": 1, "etablissement": "B1", "nom": "Relais des Quais", "contenir_lieu": null, "controler_lieu": null}, {"id": 2, "contenir_lieu": null, "controler_lieu": null}]`.
`personnage.json` : `[{"id": 3, "se_trouver_personnage": 2}, {"id": 4, "se_trouver_personnage": 1}]` (Alma dans le lieu 2, Gabriel dans B1).
`vaisseau.json` : `[{"id": 5, "nom": "Aube", "etre_de_classe": "light_freighter", "constituer_lieu": 2, "amarrer": 1, "posseder_par_personnage": 3}]`.
`journal.json` : `[{"id": 6, "detenir_droits": 3, "placer_original": 5}]`.
`robot.json` : `[{"id": 7, "servir_journal": 6, "se_trouver_robot": 2, "equiper_robot": 8}]`.
`interface.json` : `[{"id": 8, "equiper_lieu": null}]`.

Les noms Alma et Gabriel deviendraient une colonne `nom` de PERSONNAGE si JF valide le complément (catalogue-du-monde, §2) ; le nom de R1 n'a pas d'attribut (Q6).

## 4. Correspondance tables → faits de création

Source : `docs/decisions/2026-11-22-faits-de-creation-complets.md` (acceptée). Genre `world`, émetteur `world-engine`, `reason` = motif du registre (Q7). Ces faits viennent après les faits de définition. Lignes d'une table par identifiant croissant :

| Rang | Table lue | Fait soumis | Champs tirés des tables |
| --- | --- | --- | --- |
| 1 | lieu, toutes les lignes (par id croissant) | `place.creation.completed` | `place` = `id` ; `enclosing_place` = `contenir_lieu` si non nul |
| 2 | personnage | `character.creation.completed` | `character` = `id` ; `place` = `se_trouver_personnage` |
| 3 | vaisseau (+ systeme, composant du vaisseau) | `vessel.registration.completed` | `vessel`, `owner` (personnage ou organisation, un seul), `vessel_class`, `place` = `constituer_lieu`, `moored_at` = `amarrer`, `permanent_identity`, `name`, `flag`, `systems` (+ `components`) |
| 4 | journal | `logbook.creation.completed` | `logbook`, `rights_holder` = `detenir_droits`, `original_vessel` = `placer_original` |
| 5 | robot (+ interface) | `robot.creation.completed` | `robot`, `logbook` = `servir_journal`, `place` = `se_trouver_robot`, `interface_port` = `equiper_robot`, `interface_type` = `type` de l'interface, `robot_model_version` (version de modèle installée, vue 7) |

Ordre : chaque lien obligatoire ne désigne qu'une entité déjà créée (lieux, y compris celui du vaisseau → personnages → vaisseau, qui a besoin du propriétaire, du lieu d'amarrage et de son lieu → journal, qui a besoin du personnage et du vaisseau → robot, qui a besoin du journal et du lieu). Le chargeur calcule cet ordre par table ; il refuse un monde dont un lien pointe vers une entité de rang supérieur (§5).

Le lieu constitué par un vaisseau est un lieu ordinaire, créé par `place.creation.completed` ; le fait d'immatriculation le cite (`docs/decisions/2026-11-22-le-vaisseau-cite-son-lieu.md`, acceptée).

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
| W1 | Chargement du monde minimal | succès ; sept faits de création (deux lieux, deux personnages, vaisseau, journal, robot), dans l'ordre du §4 ; état reconstruit : B1 et le lieu de l'Aube existent ; Alma est dans le lieu de l'Aube, Gabriel dans B1 ; l'Aube est amarrée à B1, possédée par Alma ; le journal d'Alma a pour détenteur Alma et pour original l'Aube ; R1 sert ce journal |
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

- **Q1. « Rien d'autre » et liens obligatoires.** Le MLD impose pour l'Aube un lieu qu'elle constitue, des systèmes et composants ; pour R1 une interface. Je les inclus. Faut-il que le chargeur les engendre depuis la classe de vaisseau plutôt que de les écrire dans `systeme.json` et `composant.json` ? Défaut : écrits dans les données, vérifiés contre la définition.
- **Q2. Attributs ordinaires obligatoires ou non.** Défaut : facultatifs dans le schéma. Les valeurs du §3.3 sont acceptées par JF (fiction R5).
- **Q3. Identifiants écrits dans les données et blocs de région** (`entites.md`, Q8). Défaut : entiers fixes dans un bloc réservé au monde de référence.
- **Q4. Colonnes sans champ de fait** (§4). Défaut : lues et validées, non soumises, tant qu'aucun fait ne les porte.
- **Q5.** Résolue par JF : Alma est dans l'Aube, Gabriel à B1. Avec ce monde, `logbook.entry.add` par Alma n'est plus refusé pour éloignement de l'original (même lieu).
- **Q6. Noms.** Résolue : PERSONNAGE.`nom` (vue 1) ; MODÈLE_DE_ROBOT a une désignation (vue 7) ; nom de R1 : toujours sans attribut.
- **Q7. Motif de création.** `reference_world` est défini par `world.creation_reason.defined` (catalogue-du-monde).
- **Q8. Tick de création.** Défaut : tick 0 pour les faits de création ; les définitions le précèdent dans l'ordre d'inscription.
- **Q9. Fichiers absents.** Défaut : absent = table vide.
- **Q10. Statut de `light_freighter`.** Fiction documentée provisoire (R5) ; le monde de référence en hérite.

Nom des lieux (2026-11-22) : le nom de B1, « Relais des Quais », a été validé par JF (2026-11-22) ; il reste une **[fiction R5]** provisoire, sans source, à remplacer. Tout lieu a un nom ; le chargeur refuse un lieu sans nom (sauf celui qu'un vaisseau constitue). Le lieu 2, constitué par l'Aube, n'a pas de `nom` propre : il porte le nom du vaisseau (« Aube »), lu à l'enregistrement ; le chargeur refuse un double nom.
