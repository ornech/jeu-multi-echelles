# Composant : fiches de catalogue, « module de vaisseau » et « classe de vaisseau »

- Statut : validée par JF le 2026-11-29 (questions fermées), amendement « classe de vaisseau » compris ; étapes 1 et 2 codées. Révisée le 2026-11-29 sous la décision `docs/decisions/2026-11-29-module-et-systeme-embarque.md` : « module de vaisseau » devient « système embarqué », et « module » désigne un espace installé. Les sections 3.2 et 3.3 sont remplacées par `specs/noyau/classes-et-prereglages.md`, sections 3.2 à 3.5 ; à valider par JF.
- Date : 2026-11-29
- Porte visée : G3 (préalable à la spécification des installations de bord)
- Décisions servies : `docs/decisions/2026-11-29-fiches-de-modules.md` ; `docs/decisions/2026-11-29-classe-de-vaisseau.md` ; `docs/decisions/2026-11-29-module-et-systeme-embarque.md`
- Modifiée par : `specs/noyau/classes-et-prereglages.md` (sections 3.1 à 3.5 ; s'applique après les deux étapes de la section 3.9)
- Suppose : `specs/noyau/catalogue-du-monde.md`, `specs/noyau/controles-des-donnees-du-monde.md`, `specs/noyau/stockage-du-monde-postgresql.md`, `specs/noyau/cargaison.md`

## 1. Objet

Chaque module de vaisseau et chaque classe de vaisseau se décrit en entier dans un seul fichier suivi par git, sa **fiche**. Chacun de ces objets porte un seul nom, « module de vaisseau » et « classe de vaisseau » (l'ancien « type de vaisseau »), dans les données, le modèle de données et le code. Aucun comportement du jeu ne change : le monde chargé est le même.

Hors périmètre : installations de bord, MFD, emplacements et places (spécification suivante) ; autres tables du catalogue ; données des vaisseaux réels (systèmes et composants), hors renommage.

## 2. Exigences couvertes

| Exigence | Renvoi | Décision(s) |
| --- | --- | --- |
| aucune donnée du monde dans le code ; entrée par des faits de définition | `CLAUDE.md` | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| une fiche par objet, statut par fiche, nom unique (FM1 à FM3) | décision des fiches | idem |
| classe de vaisseau, un système par fonction (CV1, CV3) | décision de la classe | idem |
| statut obligatoire d'une valeur de catalogue | `CLAUDE.md` | `docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md` |

## 3. Entrées et sorties

| Sens | Nom | Contenu |
| --- | --- | --- |
| entrée | fiches de module | un fichier JSON par module, dans `data/catalogue/` |
| entrée | fiches de classe de vaisseau | un fichier JSON par classe, au même endroit |
| entrée | schémas de fiche | deux schémas écrits à la main, dans `schemas/` |
| sortie | tables en mémoire | les cinq tables actuelles : module, `declarer`, classe, `systeme_prevu`, `emporter` |
| sortie | refus | code, fiche, champ |

Le chargeur lit les fiches et en tire les tables. Tout ce qui suit la lecture est inchangé : contrôles, faits, signalements, tables PostgreSQL et import.

Les cinq fichiers-tables actuels disparaissent.

### 3.1 Emplacement

| Objet | Dossier | Nom du fichier |
| --- | --- | --- |
| module de vaisseau | `data/catalogue/modules/` | identifiant du module, suivi de `.json` |
| classe de vaisseau | `data/catalogue/classes-de-vaisseau/` | identifiant de la classe, suivi de `.json` |

### 3.2 Fiche de module

```json
{
  "id": "hold",
  "designation": "vessel_module.hold",
  "categorie_de_systeme": "cargo",
  "etat_initial": "operational",
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "provisoire": "calibrated_module_values",
  "remplace_par": "des modules aux caractéristiques sourcées",
  "proprietes": {
    "mass": {
      "valeur": 3500,
      "provisoire": "calibrated_module_values, container_mass_in_hold",
      "remplace_par": "des modules aux caractéristiques sourcées ; la masse de chaque caisson"
    },
    "container_slots": 4,
    "container_capacity": 10000
  }
}
```

Les textes de `remplace_par` sont abrégés dans cet exemple : la fiche reprend ceux d'aujourd'hui, sans les modifier.

### 3.3 Fiche de classe de vaisseau

```json
{
  "id": "light_freighter",
  "designation": "vessel_class.light_freighter",
  "statut": "DÉCISION DE CONCEPTION",
  "source": "aucune",
  "systemes": ["propulsion", "cargo"],
  "modules": [
    { "module": "thruster", "quantite": 2 },
    { "module": "hold", "quantite": 1 }
  ]
}
```

Extrait : le cargo léger déclare ses dix systèmes et ses douze lignes de modules.

- Un module se range dans le système de sa propre catégorie : la catégorie n'est plus écrite deux fois.
- Un système sans module est permis.
- Une classe a au plus un système par catégorie ; son identifiant est `<classe>.<catégorie>`, comme aujourd'hui.

### 3.4 Statut, source et mention provisoire

- `statut` et `source` sont obligatoires en tête de fiche.
- `provisoire` et `remplace_par` sont facultatifs en tête de fiche, et vont ensemble.
- Une valeur écrite comme un entier hérite des quatre mentions.
- Une valeur écrite comme un objet porte `valeur` et peut corriger deux paires : `statut` avec `source`, `provisoire` avec `remplace_par`. Une paire absente est héritée.
- Une correction d'une paire incomplète est refusée.
- Une ligne de `modules` se corrige de la même façon que `proprietes`.
- Aucune de ces mentions n'entre dans un fait : comme aujourd'hui.

### 3.5 Ordre

Les fiches sont lues par identifiant croissant. Les propriétés d'une fiche suivent l'ordre croissant de leur identifiant ; les systèmes et les modules d'une classe gardent l'ordre écrit. L'ordre ne dépend jamais du système de fichiers.

L'ordre des faits de définition des modules et de leurs propriétés change donc une fois, au passage aux fiches.

### 3.6 Refus

Un refus désigne la fiche et le champ, et non une ligne de table.

| Cas | Code |
| --- | --- |
| JSON illisible ou invalide | codes actuels de lecture |
| champ inconnu, manquant ou de mauvais type ; paire incomplète | code actuel d'écart au schéma |
| `statut` ou `source` absent | `world.value_without_status_or_source` |
| nom de fichier différent de l'identifiant | `world.sheet_name_mismatch` (nouveau) |
| module dont la catégorie n'est pas un système de la classe | code actuel de catégories discordantes |
| système ou module cité deux fois dans une classe | `world.duplicate_identifier` |
| un des cinq anciens fichiers-tables encore présent | code actuel de table inconnue |

Les autres contrôles (module inconnu, propriété exigée, bornes) gardent leur code.

### 3.7 Base de données

Les tables ne changent pas de forme. Les empreintes de l'import couvrent les fiches : une fiche ajoutée, retirée ou modifiée est signalée par `world_db check`.

### 3.8 Renommage

| Aujourd'hui | Après |
| --- | --- |
| table et colonnes `modele_d_equipement` | `module_de_vaisseau` |
| `composant.installer_modele` | `installer_module` |
| MCD : `MODÈLE_D_ÉQUIPEMENT`, `INSTALLER_MODÈLE` | `MODULE_DE_VAISSEAU`, `INSTALLER_MODULE` |
| fait `equipment.model.defined` | `vessel.module.defined` |
| fait `equipment.property.declared` | `vessel.module.property.declared` |
| champ `equipment_model` des faits | `vessel_module` |
| `planned_systems[].equipment` | `modules` |
| identifiants Rust `EquipmentModel…`, `PlannedEquipment` | `VesselModule…`, `PlannedModule` |
| clés de libellé `equipment.<id>` et `fact.equipment.…` | `vessel_module.<id>` et les nouveaux noms de faits |
| « modèle d'équipement » dans les `.feature` et leurs étapes | « module de vaisseau » (accord de JF du 2026-11-29, ce seul terme) |
| table `type_de_vaisseau` et colonnes qui la citent par ce nom | `classe_de_vaisseau` |
| `vaisseau.etre_de_type` | `etre_de_classe` |
| MCD : `TYPE_DE_VAISSEAU`, `ÊTRE_DE_TYPE` | `CLASSE_DE_VAISSEAU`, `ÊTRE_DE_CLASSE` |
| fait `vessel.type.defined` | `vessel.class.defined` |
| champ et identifiants `vessel_type`, `VesselType…` | `vessel_class`, `VesselClass…` |
| clés de libellé `vessel_type.<id>` | `vessel_class.<id>` |

Les nouveaux types de faits restent en version 1 et les anciens schémas sont supprimés, sans convertisseur : aucun monde sauvegardé n'est à conserver (JF, 2026-11-29). Les bases d'essai sont recréées. Le corpus `data/facts_before_rename.jsonl` et son test FC-T11 disparaissent avec lui : le modèle change de forme (`specs/noyau/classes-et-prereglages.md`, section 3.8). Les décisions datées ne sont pas réécrites. Les autres « types » (d'interface, de fait, affirmable) ne changent pas.

### 3.9 Ordre du travail

1. Fiches : le monde chargé donne les mêmes faits qu'avant, à l'ordre près.
2. Renommage : les faits sont ceux de l'étape 1, aux noms près.

Les spécifications citées en tête, `specs/noyau/catalogue-des-vaisseaux.md` et `specs/noyau/monde-de-reference.md` sont mises à jour avec le code.

## 4. Invariants

- **FC-I1** La définition d'un module ou d'une classe de vaisseau est écrite dans sa seule fiche.
- **FC-I2** Chaque valeur d'une fiche a un statut et une source, les siens ou ceux de la fiche.
- **FC-I3** Ni les fiches ni le renommage ne changent le contenu des faits, à l'ordre et aux noms près.
- **FC-I4** Les mêmes fiches donnent les mêmes octets de FactLog.
- **FC-I5** Tout changement d'une fiche est détecté par la comparaison avec la base.

## 5. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| FC-T01 | FC-I3 | Les fiches du dépôt donnent les mêmes faits que les anciennes tables, gardées comme données de test, sans tenir compte de l'ordre ni des identifiants de faits. | métamorphique |
| FC-T02 | FC-I2, 3.4 | Une valeur hérite des mentions de sa fiche, et une correction remplace la seule paire écrite. | exemple |
| FC-T03 | FC-I2 | Une fiche sans statut ou sans source est refusée. | négatif |
| FC-T04 | 3.4 | Une paire incomplète est refusée. | négatif |
| FC-T05 | 3.6 | Un nom de fichier différent de l'identifiant, un champ inconnu et une valeur non entière sont refusés. | négatif |
| FC-T06 | 3.3 | Un module hors des systèmes de la classe, un système cité deux fois et un module cité deux fois sont refusés. | négatif |
| FC-T07 | FC-I1 | Un ancien fichier-table présent est refusé. | négatif |
| FC-T08 | FC-I4, 3.5 | Deux chargements donnent les mêmes octets, quel que soit l'ordre de création des fichiers. | propriété |
| FC-T09 | FC-I5 | Une fiche modifiée, ajoutée ou retirée change la comparaison des empreintes. | exemple |
| FC-T10 | 3.7 | Le chargement depuis les fiches et depuis la base importée donne le même FactLog. | métamorphique, avec base |
| FC-T11 | FC-I3, 3.8 | Retiré le 2026-11-29 : le modèle change de forme (`specs/noyau/classes-et-prereglages.md`, section 3.8) ; aucun corpus de faits antérieur n'est conservé. | — |
| FC-T12 | 3.8 | Aucun ancien nom ne subsiste dans le code, les données, les schémas, le MCD et les scénarios. | porte |
| FC-T13 | 3.8 | Les scénarios existants passent avec le seul terme remplacé. | porte |

## 6. Cas limites

| Cas | Attendu |
| --- | --- |
| dossier de fiches vide ou absent | catalogue vide ; une création qui cite un module ou une classe est refusée, comme aujourd'hui |
| classe sans aucun module | permis |
| module qu'aucune classe n'emporte | permis |
| module sans la propriété exigée (masse) | refus actuel |
| fichier non JSON dans un dossier de fiches | ignoré, comme dans les dossiers actuels |

## 7. Questions ouvertes

Aucune. Points tranchés par JF le 2026-11-29 :

1. Le MCD est renommé (entités et associations de la section 3.8).
2. Une classe a au plus un système par fonction.
3. Aucun monde sauvegardé n'est à conserver.

## 8. Sources

Aucune : composant technique, sans règle de jeu.
