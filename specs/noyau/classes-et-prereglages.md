# Composant : fiches de classe, préréglages, systèmes embarqués, modules et emplacements

- Statut : validée par JF le 2026-11-29 (questions fermées) ; révise le vocabulaire sous la décision `docs/decisions/2026-11-29-module-et-systeme-embarque.md` (acceptée) ; plan de la classe ajouté le 2026-11-30, validé sur délégation de JF, à confirmer
- Date : 2026-11-29
- Porte visée : G3 (préalable à la spécification des installations de bord)
- Décisions servies : `docs/decisions/2026-11-29-module-et-systeme-embarque.md` (acceptée), `docs/decisions/2026-11-29-prereglages-et-emplacements.md` (acceptée, modifiée)
- Suppose : `specs/noyau/fiches-de-catalogue.md` (étapes 1 et 2 faites), `specs/noyau/cargaison.md`, `specs/noyau/catalogue-du-monde.md`, `specs/noyau/stockage-du-monde-postgresql.md`

## 1. Objet

Une classe de vaisseau se décrit en entier dans sa fiche. Elle admet plusieurs préréglages. Chaque vaisseau du monde liste ses **systèmes embarqués** et ses **modules**, dans la limite des emplacements et des places de sa classe.

Vocabulaire (décision `2026-11-29-module-et-systeme-embarque.md`) :

- **système embarqué** : équipement fonctionnel interchangeable, rangé par catégorie et compté par emplacement (réacteur de fusion, propulseur, radar, transpondeur, liaison de données).
- **module** : espace installé à bord, qui occupe une place de module (module médical, lieu de vie, cabine équipage, soute).
- **catégorie** : une des dix fonctions (propulsion, énergie, chaleur, support vie, structure, capteurs et communications, navigation, cargo, médical, sécurité).

Hors périmètre : changement d'un système embarqué en cours de jeu (`docs/decisions/2026-12-24-ameliorations-de-vaisseau.md`), achat d'un vaisseau (`docs/decisions/2026-12-23-chantier-naval.md`), nombre définitif de places de module (fixé avec l'espace de vie), contenu des écrans et des MFD, caractéristiques d'un capteur ou d'une arme, désignation du vaisseau d'un joueur.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| aucune donnée du monde dans le code | `CLAUDE.md` | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| description complète d'une classe (PR1 à PR4, PR9) | décision des préréglages | idem |
| emplacements, préréglages, vaisseaux libres dans les emplacements (PR5 à PR7, PR11) | décision des préréglages | idem |
| informations de la classe dans la base (PR12, PR13) | décision des préréglages | idem |
| aucun texte affichable dans le noyau (PR8) | A12 | `docs/decisions/2026-11-20-internationalisation.md` |
| capteurs et armes par fiches (PR10) | décision des préréglages | idem |
| modules, systèmes embarqués et écrans (MS1 à MS6) | décision du vocabulaire | `docs/decisions/2026-11-29-module-et-systeme-embarque.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | fiches de module | `data/catalogue/modules/`, une fiche par module |
| entrée | fiches de système embarqué | `data/catalogue/equipements/`, une fiche par système embarqué |
| entrée | fiches de classe | `data/catalogue/vaisseaux/`, une fiche par classe |
| entrée | fiches de préréglage | `data/catalogue/prereglages/`, une fiche par préréglage |
| entrée | sortes de système embarqué | `data/catalogue/sortes.json` |
| entrée | catégories | `data/catalogue/systemes.json` |
| sortie | faits de définition | section 3.8 |
| sortie | refus | code, fiche, champ |

Chaque fiche porte le nom de son identifiant, suivi de `.json`. Statut, source, mention provisoire et correction valeur par valeur : `specs/noyau/fiches-de-catalogue.md`, section 3.4, pour les quatre sortes de fiches. Toute valeur entière peut être corrigée.

### 3.1 Catégories et sortes

`systemes.json` liste les dix catégories de `docs/decisions/2026-11-20-systemes-vaisseau.md` (identifiant et clé de libellé). L'ordre du fichier est celui des catégories d'un vaisseau.

`sortes.json` donne à chaque sorte de système embarqué un identifiant, une clé de libellé et sa catégorie.

| Sorte | Catégorie | Systèmes embarqués d'aujourd'hui |
| --- | --- | --- |
| `reactor` | `propulsion` | `fusion_reactor` |
| `thruster` | `propulsion` | `thruster` |
| `fuel_tank` | `propulsion` | `fuel_tank` |
| `generator` | `power` | `generator` |
| `radiator` | `heat_rejection` | `radiator` |
| `recycler` | `life_support` | `recycler` |
| `antenna` | `sensors_comms` | `antenna` |
| `flight_computer` | `navigation` | `flight_computer` |
| `airlock_control` | `security` | `airlock_control` |

Radar, TCAS, transpondeur et liaison de données seront des sortes nouvelles, avec leur système embarqué, au moment où ils seront créés ; aucune n'est créée ici. Un module (espace) n'a ni sorte ni catégorie.

### 3.2 Fiche de système embarqué

```json
{
  "id": "thruster",
  "designation": "onboard_system.thruster",
  "sorte": "thruster",
  "etat_initial": "operational",
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "proprietes": { "mass": 4000, "thrust": 608220, "exhaust_velocity": 1000000 },
  "ecran": { "nom": "propulsion", "designation": "screen.propulsion" }
}
```

- `ecran` est facultatif ; il donne le nom d'écran et sa clé de libellé. Aucun chemin Godot n'entre dans une fiche.
- Les performances ne s'écrivent qu'ici : poussée et vitesse d'éjection (consommation de carburant) dans le propulseur, capacité de carburant dans le réservoir.

### 3.3 Fiche de module (espace)

```json
{
  "id": "hold",
  "designation": "module.hold",
  "etat_initial": "operational",
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "proprietes": { "mass": 3500, "container_capacity": 10000 },
  "ecran": { "nom": "cargo", "designation": "screen.cargo" }
}
```

- Le module de soute ne déclare pas `container_slots` ; le nombre de caissons est fixé par la classe.
- Un module porte son propre MFD, consulté sur place ; `ecran` est facultatif.
- Le module `hull` disparaît : la coque appartient à la classe.

### 3.4 Fiche de classe

```json
{
  "id": "light_freighter",
  "designation": "vessel_class.light_freighter",
  "description": "vessel_class.light_freighter.description",
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "provisoire": "calibrated_class_values",
  "remplace_par": "des classes aux caractéristiques sourcées",
  "informations": {
    "role": "vessel_class.light_freighter.role",
    "equipage": { "minimum": 1, "maximum": 4 }
  },
  "dimensions_m": { "longueur": 60, "largeur": 18, "hauteur": 14 },
  "masse_a_vide_kg": 15000,
  "categories": {
    "propulsion": true, "power": true, "heat_rejection": true,
    "life_support": true, "structure_armor": true, "sensors_comms": true,
    "navigation": true, "cargo": true, "medical": true, "security": true
  },
  "soute": { "caissons": 4 },
  "places_de_module": 4,
  "emplacements": {
    "reactor": 1, "thruster": 4, "fuel_tank": 2, "generator": 1,
    "radiator": 1, "recycler": 1, "antenna": 1, "flight_computer": 1,
    "airlock_control": 1
  },
  "plan": {
    "pieces": [
      { "id": "bridge", "genre": "bridge", "rect": [2, 6, 6, 6] },
      { "id": "corridor", "genre": "corridor", "rect": [8, 7, 38, 4] },
      { "id": "bay_1", "genre": "module_bay", "rect": [46, 1, 7, 8] },
      { "id": "propulsion", "genre": "system_room", "categorie": "propulsion", "rect": [16, 12, 6, 4] }
    ],
    "portes": [
      { "entre": ["bridge", "corridor"], "rect": [8, 8, 1, 2] }
    ]
  }
}
```

Extrait : le plan du cargo léger compte quatre pièces fixes, dix pièces de système et quatre places de module ; dix-sept portes les relient.

- Tous les champs de l'exemple sont obligatoires, sauf `provisoire` et `remplace_par`.
- `categories` cite chaque catégorie, avec vrai ou faux. Une catégorie sans système embarqué est permise (`structure_armor`).
- `places_de_module` est un entier positif ou nul ; toute place accepte tout module.
- `emplacements` donne un nombre positif par sorte offerte ; une sorte absente n'a aucun emplacement. La catégorie d'une sorte offerte doit être présente.
- `masse_a_vide_kg` et les trois dimensions sont des entiers positifs ; `caissons` est un entier positif ou nul.
- `equipage` : deux entiers positifs, le minimum au plus égal au maximum.
- Dimensions, rôle et équipage informent ; seules `longueur` et `largeur` donnent le cadre.
- `plan` décrit le pont en mètres entiers, origine au coin avant-bâbord : `x` vers l'arrière, `y` vers tribord. Deux vaisseaux d'une même classe ont le même plan (`2026-11-30-plan-du-vaisseau-a-l-ecran.md`, IJ4).
- Une pièce : `id` unique dans sa classe, sans « / » ; `genre` parmi `bridge`, `airlock`, `corridor`, `quarters`, `mess`, `module_bay`, `system_room`, et `rect` = `[x, y, largeur, hauteur]`. Le plan a exactement une pièce `bridge`, au moins une `corridor`, et autant de `module_bay` que `places_de_module`.
- Une pièce `system_room` déclare `categorie` : chaque catégorie vraie a une pièce, aucune fausse n'en a.
- Les pièces ne se chevauchent pas ; chacune a au moins une porte.
- Une porte : `entre` nomme deux pièces déclarées et différentes ; `rect` est sur leur cloison commune.

### 3.5 Fiche de préréglage

```json
{
  "id": "light_freighter.standard",
  "classe": "light_freighter",
  "designation": "vessel_preset.light_freighter.standard",
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "systemes": [
    { "systeme": "fusion_reactor", "quantite": 1 },
    { "systeme": "thruster", "quantite": 2 }
  ],
  "modules": ["hold", "infirmary"]
}
```

Extrait : le préréglage standard cite les neuf systèmes embarqués et les deux modules du cargo léger. C'est l'équipement d'aujourd'hui sans la coque.

- Pour chaque sorte, le nombre de systèmes embarqués cités ne dépasse pas le nombre d'emplacements de la classe. Des emplacements peuvent rester vides.
- Deux systèmes embarqués d'une même sorte peuvent partager les emplacements de cette sorte.
- Le nombre de modules cités ne dépasse pas `places_de_module`.
- Un préréglage est une configuration de départ : aucune sorte ni aucun module n'y est exigé.

### 3.6 Vaisseaux du monde

Un vaisseau cite sa classe et liste ses systèmes embarqués (composants) et ses modules. Il ne cite aucun préréglage. À la création :

- ses catégories sont les catégories présentes de la classe, dans l'ordre du fichier `systemes.json` ;
- chaque composant est rangé dans la catégorie de la sorte de son système embarqué, et prend l'état initial de ce système ;
- les modules, une unité par place, occupent les places de module par ordre d'identifiant de module, dans les pièces `module_bay` par ordre d'identifiant de pièce ; une place non occupée reste vide (IJ5) ;
- pour chaque sorte, le nombre de composants ne dépasse pas le nombre d'emplacements ; le nombre de modules ne dépasse pas `places_de_module`.

La stricte égalité avec la recette de la classe disparaît. L'Aube, la Navette et l'Entraide perdent leur composant de coque ; leurs autres systèmes embarqués, leurs modules, leur propriétaire, leur amarrage, leur plein et leurs caissons ne changent pas.

### 3.7 Caractéristiques et caissons

1. La valeur d'une propriété pour un vaisseau agrège, selon la propriété, les valeurs de ses systèmes embarqués, de ses modules et de sa classe.
2. La classe déclare `mass` (masse à vide) et `container_slots` (caissons). La règle d'une propriété exigée porte sur les systèmes embarqués et les modules.
3. Une soute est un module dont la fiche déclare `container_capacity` ; sinon `cargo_not_a_hold`.
4. Un caisson est refusé (`cargo_hold_full`) quand les caissons à bord, toutes soutes réunies, atteignent la valeur `container_slots` du vaisseau (nulle si absente).

| Aube, Navette et Entraide ; préréglage standard | Aujourd'hui | Après |
| --- | --- | --- |
| masse sans carburant ni cargaison (kg) | 60 000 | 60 000 |
| poussée (N) | 1 216 440 | 1 216 440 |
| vitesse d'éjection (m/s) | 1 000 000 | 1 000 000 |
| capacité de carburant (kg) | 24 000 | 24 000 |
| caissons | 4 | 4 |

### 3.8 Faits et base de données

| Fait | Contenu |
| --- | --- |
| `vessel.class.defined` | classe, catégories présentes dans l'ordre ; pour chaque sorte offerte, sa catégorie et le nombre d'emplacements ; places de module ; plan (cadre, pièces, portes) |
| `vessel.class.property.declared` | classe, propriété, valeur |
| `vessel.system.defined` (nouveau) | système embarqué, sorte, état initial, propriétés, écran |
| `vessel.module.defined` (redéfini) | module (espace), état initial, propriétés, écran |
| `vessel.preset.defined` | préréglage, classe, systèmes embarqués et quantités par catégorie, modules |
| `vessel.registration.completed` | forme changée : catégories et systèmes embarqués, modules |

Le noyau garde la classe de chaque vaisseau. Les formats restent en version 1, sans convertisseur : aucun monde sauvegardé n'est à conserver. Les bases d'essai sont recréées.

Le fait de la classe porte le plan, cadre compris : les dimensions n'entrent dans un fait que par ce cadre. Description, rôle et équipage n'entrent dans aucun fait. La base reçoit les sortes, les catégories, les emplacements, les places de module, les préréglages, le plan de chaque classe et, avec la classe, la clé de sa description, la clé de son rôle, ses trois dimensions et son équipage ; les empreintes de l'import couvrent les nouveaux fichiers.

### 3.9 Refus

| Cas | Refus | Qui |
| --- | --- | --- |
| champ manquant, inconnu ou de mauvais type ; catégorie non citée | écart au schéma ou à la table | chargeur |
| sorte, catégorie, système embarqué, module ou classe inconnus ; nom de fichier différent | codes actuels | chargeur |
| emplacement d'une sorte dont la catégorie est absente | `vessel_class_category_absent` | noyau |
| préréglage dépassant les emplacements d'une sorte | `vessel_preset_slots_exceeded` | noyau |
| préréglage avec un système embarqué d'une catégorie absente | `vessel_preset_category_absent` | noyau |
| préréglage dépassant les places de module | `vessel_preset_places_exceeded` | noyau |
| vaisseau dépassant les emplacements d'une sorte | `vessel_slots_exceeded` | noyau |
| vaisseau dépassant les places de module | `vessel_places_exceeded` | noyau |
| catégories autres que celles de la classe ; composant dans une autre catégorie que celle de sa sorte, ou dans un autre état initial | refus actuel d'écart à la recette | noyau |
| plan absent ; pas exactement une pièce `bridge` ; aucune `corridor` ; nombre de places de module différent de `places_de_module` ; catégorie présente sans pièce ou pièce d'une catégorie fausse ; pièce hors du cadre ou chevauchant une autre ; pièce sans porte ; porte nommant une pièce absente ou deux fois la même | `world.vessel_class_plan_invalid` | chargeur |

## 4. Invariants

- **CP-I1** Une caractéristique d'un vaisseau vient de sa classe, de ses systèmes embarqués et de ses modules, jamais d'un préréglage.
- **CP-I2** Aucun préréglage admis ne dépasse les emplacements ou les places de sa classe, ni n'emploie une catégorie absente.
- **CP-I3** Aucun vaisseau admis ne dépasse les emplacements ou les places de sa classe.
- **CP-I4** Les caissons à bord ne dépassent jamais le nombre admis par le vaisseau.
- **CP-I5** Les mêmes fiches donnent les mêmes octets de FactLog.

## 5. Critères d'acceptation

### 5.1 Scénarios (nouveau fichier `prereglages.feature`)

| Id | Scénario |
| --- | --- |
| PR-S1 | La masse d'un vaisseau est la masse à vide de sa classe (15 000) plus celle de ses systèmes embarqués et de ses modules : 60 000 pour le cargo témoin. |
| PR-S2 | Deux vaisseaux d'une même classe, montés à deux et à quatre propulseurs, ont 1 216 440 et 2 432 880 de poussée. |
| PR-S3 | Cinq propulseurs pour quatre emplacements sont refusés, sur un vaisseau comme dans un préréglage. |
| PR-S4 | Sur un vaisseau à deux soutes dont la classe admet quatre caissons, le cinquième est refusé, quelle que soit la soute. |

Les vaisseaux et préréglages d'essai sont un CHOIX FICTIF. Les scénarios validés existants ne changent pas.

### 5.2 Tests

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| CP-T01 | 3.7 | L'Aube, la Navette et l'Entraide chargées du dépôt ont les cinq valeurs du tableau. | exemple |
| CP-T02 | CP-I1 | Changer le système embarqué de propulseur d'un vaisseau change la poussée et la vitesse d'éjection sans toucher à la classe. | métamorphique |
| CP-T03 | CP-I2 | Pour un préréglage, un dépassement, une catégorie absente et une sorte offerte sans sa catégorie sont refusés. | négatif |
| CP-T04 | 3.4 | Une fiche de classe à laquelle manque un champ ou une catégorie, ou aux nombres hors bornes, est refusée. | négatif |
| CP-T05 | CP-I3, 3.6 | Un vaisseau sous ses emplacements et ses places est admis ; un composant en trop, mal rangé ou dans un autre état est refusé. | exemple, négatif |
| CP-T06 | CP-I4 | Pour toute suite de déclarations de caissons, leur nombre à bord ne dépasse pas la limite. | propriété |
| CP-T07 | PR10 | Un système embarqué d'essai d'une sorte nouvelle, avec une propriété nouvelle, se charge sans changement de code. | exemple |
| CP-T08 | PR8 | Chaque clé de libellé citée par une fiche a sa traduction. | porte |
| CP-T09 | CP-I5 | Deux chargements donnent les mêmes octets ; fichiers et base donnent le même FactLog. | propriété, avec base |
| CP-T10 | 3.8 | Une fiche de préréglage ou une table de sortes modifiée change la comparaison des empreintes. | exemple |
| CP-T11 | 3.8, PR12 | Les informations descriptives d'une classe sont les mêmes lues de la fiche et de la base importée. | métamorphique, avec base |
| CP-T12 | MS6 | Tout `ecran` déclaré a sa clé de libellé ; la correspondance entre un nom d'écran et une scène Godot est vérifiée avec les panneaux (étape 3 du client), pas avant. | porte |
| CP-T13 | 3.4 | Une fiche dont le plan n'a pas exactement une passerelle, ou pas autant de places de module que `places_de_module`, ou une pièce hors du cadre, chevauchante, sans porte, une catégorie sans pièce, une porte vers une pièce absente est refusée. | négatif |
| CP-T14 | 3.6, 3.8 | Le fait de la classe porte le plan de la fiche, cadre compris, sans autre dimension. | exemple |

## 6. Cas limites

| Cas | Attendu |
| --- | --- |
| classe sans préréglage | permis |
| préréglage sans système embarqué | permis ; une propriété que seule la classe déclare a sa valeur |
| vaisseau sans propulseur | permis ; un départ est refusé comme aujourd'hui, faute de poussée |
| classe sans emplacement | permis |
| classe sans place de module | aucune pièce `module_bay` ; le plan garde ses autres pièces |
| catégorie présente dont aucun système n'est à bord | la pièce existe au plan ; la vue la retire |
| classe à zéro caisson avec un module de soute | tout caisson est refusé (`cargo_hold_full`) |
| même système embarqué cité deux fois dans un préréglage | `world.duplicate_identifier` |
| même module cité deux fois dans un préréglage | `world.duplicate_identifier` |

## 7. Questions ouvertes

1. `places_de_module` du cargo léger : **4**, décidé par JF le 2026-11-29 (soute, infirmerie, et deux places pour la cabine et le lieu de vie de l'étape 4).
2. Contenu des écrans : spécifié avec l'écran DATA et les MFD (décision `2026-11-29-mfd-de-base.md`, proposée).

## 8. Sources

Aucune : valeurs de conception, non sourcées.
