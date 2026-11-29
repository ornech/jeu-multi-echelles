# Composant : fiches de classe, préréglages de vaisseau et emplacements de module

- Statut : validée par JF le 2026-11-29 (questions fermées)
- Date : 2026-11-29
- Porte visée : G3 (préalable à la spécification des installations de bord)
- Décisions servies : `docs/decisions/2026-11-29-prereglages-et-emplacements.md` (acceptée)
- Suppose : `specs/noyau/fiches-de-catalogue.md` (étapes 1 et 2 faites), `specs/noyau/cargaison.md`, `specs/noyau/catalogue-du-monde.md`, `specs/noyau/stockage-du-monde-postgresql.md`

## 1. Objet

Une classe de vaisseau se décrit en entier dans sa fiche. Elle admet plusieurs préréglages, qui sont des configurations de modules ; chaque vaisseau liste les siens dans la limite des emplacements de sa classe. Les caractéristiques d'un vaisseau viennent de sa classe (coque, soute) et de ses modules (performances).

Hors périmètre : changement de module en cours de jeu, achat d'un vaisseau, places d'installation, écrans et MFD, caractéristiques d'un capteur ou d'une arme, désignation du vaisseau d'un joueur.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| aucune donnée du monde dans le code | `CLAUDE.md` | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| description complète d'une classe (PR1 à PR4, PR9) | décision des préréglages | idem |
| emplacements, préréglages, vaisseaux libres dans les emplacements (PR5 à PR7, PR11) | décision des préréglages | idem |
| informations de la classe dans la base (PR12, PR13) | décision des préréglages | idem |
| aucun texte affichable dans le noyau (PR8) | A12 | `docs/decisions/2026-11-20-internationalisation.md` |
| capteurs et armes par fiches (PR10) | décision des préréglages | idem |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | fiches de module | `data/catalogue/modules/` |
| entrée | fiches de classe | `data/catalogue/classes-de-vaisseau/` |
| entrée | fiches de préréglage | `data/catalogue/prereglages-de-vaisseau/` |
| entrée | sortes de modules | `data/catalogue/sorte_de_module.json` |
| entrée | catégories de système | `data/catalogue/categorie_de_systeme.json` |
| sortie | faits de définition | section 3.7 |
| sortie | refus | code, fiche, champ |

Chaque fiche porte le nom de son identifiant, suivi de `.json`. Statut, source, mention provisoire et correction valeur par valeur : `specs/noyau/fiches-de-catalogue.md`, section 3.4, pour les trois sortes de fiches. Toute valeur entière peut être corrigée.

### 3.1 Catégories et sortes

`categorie_de_systeme.json` liste les dix catégories de `docs/decisions/2026-11-20-systemes-vaisseau.md` (identifiant et clé de libellé). L'ordre du fichier est celui des systèmes d'un vaisseau.

`sorte_de_module.json` donne à chaque sorte un identifiant, une clé de libellé et sa catégorie.

| Sorte | Catégorie | Modules d'aujourd'hui |
| --- | --- | --- |
| `reactor` | `propulsion` | `fusion_reactor` |
| `thruster` | `propulsion` | `thruster` |
| `fuel_tank` | `propulsion` | `fuel_tank` |
| `generator` | `power` | `generator` |
| `radiator` | `heat_rejection` | `radiator` |
| `recycler` | `life_support` | `recycler` |
| `antenna` | `sensors_comms` | `antenna` |
| `flight_computer` | `navigation` | `flight_computer` |
| `hold` | `cargo` | `hold` |
| `infirmary` | `medical` | `infirmary` |
| `airlock_control` | `security` | `airlock_control` |

Les sortes `hold` et `infirmary` portent la mention provisoire `facilities_as_module_slots`, remplacée par les installations de bord et leurs places.

### 3.2 Fiche de module

Par rapport à `specs/noyau/fiches-de-catalogue.md` : `categorie_de_systeme` est remplacé par `sorte`. Le module `hold` ne déclare plus `container_slots` et garde `container_capacity`. Le module `hull` disparaît.

```json
{
  "id": "thruster",
  "designation": "vessel_module.thruster",
  "sorte": "thruster",
  "etat_initial": "operational",
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "proprietes": { "mass": 4000, "thrust": 608220, "exhaust_velocity": 1000000 }
}
```

La mention provisoire actuelle des modules est gardée ; elle est omise dans cet exemple.

Les performances ne s'écrivent qu'ici : poussée et vitesse d'éjection (consommation de carburant) dans le propulseur, capacité de carburant dans le réservoir. Un capteur ou une arme sera une fiche de module de plus, avec sa sorte et ses propriétés déclarées en données ; aucune n'est créée ici. Une arme demandera en plus une catégorie de système, par décision.

### 3.3 Fiche de classe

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
  "systemes": {
    "propulsion": true,
    "power": true,
    "heat_rejection": true,
    "life_support": true,
    "structure_armor": true,
    "sensors_comms": true,
    "navigation": true,
    "cargo": true,
    "medical": true,
    "security": true
  },
  "soute": { "caissons": 4 },
  "emplacements": {
    "reactor": 1,
    "thruster": 4,
    "fuel_tank": 2,
    "generator": 1,
    "radiator": 1,
    "recycler": 1,
    "antenna": 1,
    "flight_computer": 1,
    "hold": 1,
    "infirmary": 1,
    "airlock_control": 1
  }
}
```

- Tous les champs de l'exemple sont obligatoires, sauf `provisoire` et `remplace_par`.
- `systemes` cite chaque catégorie, avec vrai ou faux.
- `emplacements` donne un nombre positif par sorte offerte ; une sorte absente n'a aucun emplacement. La catégorie d'une sorte offerte doit être présente.
- `masse_a_vide_kg` et les trois dimensions sont des entiers positifs ; `caissons` est un entier positif ou nul.
- `equipage` : deux entiers positifs, le minimum au plus égal au maximum.
- Dimensions, rôle et équipage informent : aucune règle ne les emploie.
- Un système présent sans module est permis (aujourd'hui `structure_armor`).

### 3.4 Fiche de préréglage

```json
{
  "id": "light_freighter.standard",
  "classe": "light_freighter",
  "designation": "vessel_preset.light_freighter.standard",
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "modules": [
    { "module": "fusion_reactor", "quantite": 1 },
    { "module": "thruster", "quantite": 2 }
  ]
}
```

Extrait : le préréglage standard cite les onze modules, deux propulseurs et un exemplaire de chacun des autres. C'est l'équipement d'aujourd'hui sans la coque.

- Pour chaque sorte, le nombre de modules cités ne dépasse pas le nombre d'emplacements de la classe. Des emplacements peuvent rester vides.
- Deux modules d'une même sorte peuvent partager les emplacements de cette sorte.
- Un préréglage est une configuration de départ : aucune sorte n'y est exigée.

### 3.5 Vaisseaux du monde

Un vaisseau cite sa classe, comme aujourd'hui, et liste ses composants, chacun avec son module. Il ne cite aucun préréglage. À la création :

- ses systèmes sont les systèmes présents de la classe, dans l'ordre des catégories ;
- chaque composant est rangé dans le système de la catégorie de son module, et prend l'état initial de ce module ;
- pour chaque sorte, le nombre de composants ne dépasse pas le nombre d'emplacements ; des emplacements peuvent rester vides.

La stricte égalité avec la recette de la classe disparaît. L'Aube et la Navette perdent leur composant de coque ; leurs autres modules, leur propriétaire, leur amarrage, leur plein et leurs caissons ne changent pas.

### 3.6 Caractéristiques et caissons

1. La valeur d'une propriété pour un vaisseau agrège, selon la propriété, les valeurs de ses modules et celle de sa classe.
2. La classe déclare `mass` (masse à vide) et `container_slots` (caissons). La règle d'une propriété exigée ne porte que sur les modules.
3. Une soute est un composant dont le module déclare `container_capacity` ; sinon `cargo_not_a_hold`.
4. Un caisson est refusé (`cargo_hold_full`) quand les caissons à bord, toutes soutes réunies, atteignent la valeur `container_slots` du vaisseau (nulle si absente).

| Aube et Navette ; préréglage standard | Aujourd'hui | Après |
| --- | --- | --- |
| masse sans carburant ni cargaison (kg) | 60 000 | 60 000 |
| poussée (N) | 1 216 440 | 1 216 440 |
| vitesse d'éjection (m/s) | 1 000 000 | 1 000 000 |
| capacité de carburant (kg) | 24 000 | 24 000 |
| caissons | 4 | 4 |

### 3.7 Faits et base de données

| Fait | Contenu |
| --- | --- |
| `vessel.class.defined` | classe, systèmes présents dans l'ordre ; pour chaque sorte offerte, sa catégorie et le nombre d'emplacements |
| `vessel.class.property.declared` (nouveau) | classe, propriété, valeur |
| `vessel.module.defined` | gagne la sorte ; la catégorie reste, déduite par le chargeur |
| `vessel.preset.defined` (nouveau) | préréglage, classe, modules et quantités par système |
| `vessel.registration.completed` | forme inchangée |

Le noyau garde la classe de chaque vaisseau. Les formats restent en version 1, sans convertisseur : aucun monde sauvegardé n'est à conserver. Les bases d'essai sont recréées.

Description, rôle, dimensions et équipage n'entrent dans aucun fait. La base reçoit les sortes, les catégories, les emplacements, les préréglages et, avec la classe, la clé de sa description, la clé de son rôle, ses trois dimensions et son équipage ; les empreintes de l'import couvrent les nouveaux fichiers.

### 3.8 Refus

| Cas | Refus | Qui |
| --- | --- | --- |
| champ manquant, inconnu ou de mauvais type ; catégorie non citée | écart au schéma ou à la table | chargeur |
| sorte, catégorie, module ou classe inconnus ; nom de fichier différent | codes actuels | chargeur |
| emplacement d'une sorte dont le système est absent | `vessel_class_system_absent` | noyau |
| préréglage dépassant les emplacements d'une sorte | `vessel_preset_slots_exceeded` | noyau |
| préréglage avec un module d'un système absent | `vessel_preset_system_absent` | noyau |
| vaisseau dépassant les emplacements d'une sorte | `vessel_slots_exceeded` | noyau |
| systèmes autres que ceux de la classe ; composant dans un autre système que celui de son module, ou dans un autre état initial | refus actuel d'écart à la recette | noyau |

## 4. Invariants

- **CP-I1** Une caractéristique d'un vaisseau vient de sa classe et de ses propres modules, jamais d'un préréglage.
- **CP-I2** Aucun préréglage admis ne dépasse les emplacements de sa classe ni n'emploie un système absent.
- **CP-I3** Aucun vaisseau admis ne dépasse les emplacements de sa classe.
- **CP-I4** Les caissons à bord ne dépassent jamais le nombre admis par le vaisseau.
- **CP-I5** Les mêmes fiches donnent les mêmes octets de FactLog.

## 5. Critères d'acceptation

### 5.1 Scénarios (nouveau fichier `prereglages.feature`)

| Id | Scénario |
| --- | --- |
| PR-S1 | La masse d'un vaisseau est la masse à vide de sa classe (15 000) plus celle de ses modules : 60 000 pour le cargo témoin. |
| PR-S2 | Deux vaisseaux d'une même classe, montés à deux et à quatre propulseurs, ont 1 216 440 et 2 432 880 de poussée. |
| PR-S3 | Cinq propulseurs pour quatre emplacements sont refusés, sur un vaisseau comme dans un préréglage. |
| PR-S4 | Sur un vaisseau à deux soutes dont la classe admet quatre caissons, le cinquième est refusé, quelle que soit la soute. |

Les vaisseaux et préréglages d'essai sont un CHOIX FICTIF. Les scénarios validés existants ne changent pas.

### 5.2 Tests

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| CP-T01 | 3.6 | L'Aube et la Navette chargées du dépôt ont les cinq valeurs du tableau. | exemple |
| CP-T02 | CP-I1 | Changer le module de propulseur d'un vaisseau change la poussée et la vitesse d'éjection sans toucher à la classe. | métamorphique |
| CP-T03 | CP-I2 | Pour un préréglage, un dépassement, un système absent et une sorte offerte sans son système sont refusés. | négatif |
| CP-T04 | 3.3 | Une fiche de classe à laquelle manque un champ ou une catégorie, ou aux nombres hors bornes, est refusée. | négatif |
| CP-T05 | CP-I3, 3.5 | Un vaisseau sous ses emplacements est admis ; un composant en trop, mal rangé ou dans un autre état est refusé. | exemple, négatif |
| CP-T06 | CP-I4 | Pour toute suite de déclarations de caissons, leur nombre à bord ne dépasse pas la limite. | propriété |
| CP-T07 | PR10 | Un module d'essai d'une sorte nouvelle, avec une propriété nouvelle, se charge sans changement de code. | exemple |
| CP-T08 | PR8 | Chaque clé de libellé citée par une fiche a sa traduction. | porte |
| CP-T09 | CP-I5 | Deux chargements donnent les mêmes octets ; fichiers et base donnent le même FactLog. | propriété, avec base |
| CP-T10 | 3.7 | Une fiche de préréglage ou une table de sortes modifiée change la comparaison des empreintes. | exemple |
| CP-T11 | 3.7, PR12 | Les informations descriptives d'une classe sont les mêmes lues de la fiche et de la base importée. | métamorphique, avec base |

## 6. Cas limites

| Cas | Attendu |
| --- | --- |
| classe sans préréglage | permis |
| préréglage sans module | permis ; une propriété que seule la classe déclare a sa valeur |
| vaisseau sans propulseur | permis ; un départ est refusé comme aujourd'hui, faute de poussée |
| classe sans emplacement | permis |
| classe à zéro caisson avec un module de soute | tout caisson est refusé (`cargo_hold_full`) |
| même module cité deux fois dans un préréglage | `world.duplicate_identifier` |

## 7. Questions ouvertes

Aucune. Points tranchés par JF le 2026-11-29 :

1. Un vaisseau liste ses propres modules dans la limite des emplacements ; le préréglage est un point de départ (PR11).
2. Les informations descriptives de la classe entrent dans la base dès maintenant (PR12).
3. Textes du cargo léger (PR13), à écrire dans `tools/system_map/translations/fr.po`.
4. Le modèle de données (MCD) est modifié en conséquence.

## 8. Sources

Aucune : valeurs de conception, non sourcées.
