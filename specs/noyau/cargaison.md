# Composant du noyau : propriétés des modules et cargaison

- Statut : validée par JF le 2026-11-28
- Date : 2026-11-28
- Porte visée : aucune en propre ; première des trois spécifications du transport (`docs/decisions/2026-11-28-choix-du-transport.md`, acceptée)
- Complète `specs/noyau/catalogue-des-vaisseaux.md` ; valeurs : `specs/noyau/calibrage-du-cargo-temoin.md`
- Suppose : `specs/noyau/marche-de-station.md` et `specs/noyau/entites.md`
- Amendement du 2026-12-03, à la demande de JF : la convention de cargaison (propriétés d'une soute) passe dans les données (§3.2, 3.3, 3.6, CG-I8, CG-T10)
- Modifiée par `specs/noyau/credits-et-achats.md`, section 3.4 (validée par JF le 2026-11-28) : propriétaire d'un contenu et déchargement

## 1. Objet

Permettre au moteur de lire les caractéristiques d'un vaisseau à partir de ses modules, et de déplacer des marchandises entre le stock d'une station et des caissons numérotés, sans en créer ni en perdre.

Le composant ne décide rien : qui charge, quoi, quand et en combien de temps relève du service de ravitaillement.

Hors périmètre : service de ravitaillement, durée d'un chargement, mouvement d'un vaisseau, carburant, seconde station, propriétaire d'une marchandise, provenance (phase 3), vol ou saisie d'un caisson, intentions des joueurs, journal de bord, client, carte.

## 2. Exigences couvertes

| Exigence | Renvoi |
| --- | --- |
| ce qui se compte est entier ; lois de conservation testées | `specs/noyau/conservation.md`, CO-I1, CO-I2, CO-I6 |
| aucune donnée du monde dans le code | `docs/decisions/2026-11-22-aucune-donnee-du-monde-dans-le-code.md` |
| propriétés déclarées et calculées, trois agrégations | `specs/noyau/catalogue-des-vaisseaux.md`, sections 3 et 7 |
| statut obligatoire, source facultative | `docs/decisions/2026-11-25-valeurs-de-catalogue-sans-source.md` |
| caissons standardisés, numérotés, un bien chacun | `docs/decisions/2026-11-28-cadrage-du-transport.md` ; `docs/decisions/2026-11-28-choix-du-transport.md`, section 1 |
| aucune chaîne affichable dans le noyau (A12) | `docs/decisions/2026-11-20-internationalisation.md` |

## 3. Comportement

### 3.1 Données

Vue 12 du modèle de données, « cargaison » :

| Élément | Contenu |
| --- | --- |
| entité PROPRIÉTÉ | identifiant, désignation, unité, agrégation, exigée de tout module |
| association DÉCLARER (module de vaisseau 0,N ; propriété 0,N) | valeur, statut, source, provisoire, remplacé par |
| entité CAISSON | identifiant (identifiant d'entité) |
| association RANGER (caisson 1,1 ; composant 0,N) | la soute qui porte le caisson |

Le contenu d'un caisson n'est pas une donnée de départ : il naît des faits et vit dans l'état du noyau. Tout caisson commence vide. Les schémas de table, la définition SQL et les contrôles du chargeur sont déduits de la vue comme pour les autres tables.

Fichiers : `data/catalogue/propriete.json`, les fiches de module pour les valeurs déclarées (`specs/noyau/fiches-de-catalogue.md`), `data/monde-reference/caisson.json`.

### 3.2 Propriétés de départ

| Propriété | Unité | Agrégation | Exigée de tout module | Déclarée par |
| --- | --- | --- | --- | --- |
| `mass` | kg | somme | oui | chaque module |
| `thrust` | N | somme | non | `thruster` |
| `exhaust_velocity` | m/s | minimum | non | `thruster` |
| `fuel_capacity` | kg | somme | non | `fuel_tank` |
| `container_slots` | caisson | somme | non | `hold` |
| `container_capacity` (retirée le 2026-12-11 : capacité du format standard, `specs/noyau/conteneurs.md`) | kg | minimum | non | `hold` |

Les valeurs sont celles du calibrage, avec leur statut DÉCISION DE CONCEPTION, provisoires.

La convention de cargaison (`data/catalogue/convention_de_cargaison.json`, DÉCISION DE CONCEPTION, entité CONVENTION_DE_CARGAISON de la vue 12) nomme les deux propriétés qui bornent une soute : le nombre de caissons d'une classe (`container_slots`) et, jusqu'au 2026-12-11, la capacité d'un caisson (`container_capacity`) ; cette capacité est désormais celle du format standard de conteneur (`specs/noyau/conteneurs.md`, R3–R4). Les fiches de classe déclarent leur nombre de caissons sous la propriété qu'elle nomme. Le noyau refuse une convention qui cite une propriété non définie.

Données ajoutées avec elles : le module de vaisseau `fuel_tank` (système de propulsion), sa ligne dans les modules emportés par `light_freighter`, un composant de ce module dans la propulsion de l'Aube, et quatre caissons dans sa soute.

### 3.3 Propriété d'un vaisseau

La valeur d'une propriété pour un vaisseau est calculée à la demande sur les composants installés dans ses systèmes : l'agrégation de la propriété, appliquée aux valeurs que déclarent leurs modules. Elle n'est jamais enregistrée.

| Code de refus | Cas |
| --- | --- |
| `property_unknown` | propriété non définie |
| `property_unknown_vessel` | vaisseau non immatriculé |
| `vessel_property_absent` | aucun composant du vaisseau ne la déclare |
| `vessel_property_incomplete` | propriété exigée de tout module, absente d'un composant |
| `depassement` | somme hors de la capacité d'un entier |

Simplification provisoire : l'état d'un composant est ignoré ; un composant hors service compte comme les autres. Remplacée par les effets des pannes et des avaries.

### 3.4 Faits

Genre `world`, émetteur : moteur du monde, version 1, champs entiers à plat comme les faits du marché.

| Type | Champs | Effet |
| --- | --- | --- |
| `catalog.property.defined` (définition) | propriété, désignation, unité, agrégation, exigée | définit une propriété |
| `cargo.convention.defined` (définition) | propriété du nombre de caissons, propriété de capacité, motif de création | nomme les propriétés d'une soute ; après les propriétés |
| `vessel.module.property.declared` (définition) | module, propriété, valeur | donne une valeur à un module |
| `cargo.container.declared` | caisson, soute | crée un caisson vide dans une soute |
| `cargo.container.loaded` | caisson, station, bien, quantité | retire la quantité du stock de la station et la met dans le caisson |
| `cargo.container.unloaded` | caisson, station, bien, quantité | vide le caisson dans le stock de la station |

Les deux faits de définition ont la forme propre des autres définitions du catalogue : ils portent du texte.

Les trois faits de cargaison sont, à ce stade, injectés par l'état initial, un scénario ou un test. Leur producteur en jeu est spécifié avec le service de ravitaillement.

### 3.5 Contrôles

Un fait refusé ne change ni l'état ni le FactLog.

| Code de refus | Fait | Cas |
| --- | --- | --- |
| `property_exists` | définition | propriété déjà définie |
| `property_unknown` | déclaration | propriété non définie |
| `property_unknown_model` | déclaration | module non défini |
| `property_value_exists` | déclaration | ce module déclare déjà cette propriété |
| `property_bad_value` | déclaration | valeur nulle ou négative |
| `cargo_container_exists` | caisson | identifiant déjà pris par une entité |
| `cargo_unknown_hold` | caisson | composant non créé |
| `cargo_convention_exists`, `property_unknown` | convention | seconde convention ; propriété non définie |
| `cargo_not_a_hold` | caisson | pas de convention de cargaison, ou le module du composant ne déclare pas la capacité qu'elle nomme |
| `cargo_hold_full` | caisson | la soute porte déjà autant de caissons que son module en admet |
| `cargo_unknown_container` | chargement, déchargement | caisson non déclaré |
| `cargo_not_docked` | chargement, déchargement | le vaisseau de la soute n'est pas amarré à la station |
| `market_unknown_line` | chargement, déchargement | la station n'a pas de ligne de marché pour ce bien |
| `cargo_container_not_empty` | chargement | le caisson contient déjà quelque chose |
| `cargo_bad_quantity` | chargement | quantité nulle, négative ou supérieure à la capacité |
| `cargo_unit_mismatch` | chargement | l'unité du bien diffère de celle de la capacité |
| `cargo_stock_insufficient` | chargement | quantité supérieure au stock de la station |
| `cargo_content_mismatch` | déchargement | caisson vide, ou bien ou quantité différents du contenu |
| `depassement` | déchargement | stock hors de la capacité d'un entier |

Le composant ne protège pas la réserve voulue d'une station : c'est une règle de conduite, qui appartient au service de ravitaillement.

### 3.6 Effet sur le marché

Un chargement ou un déchargement change le stock de la ligne à l'instant du fait. L'échéance suivante part de ce nouveau stock ; la règle de prix n'est pas modifiée. Un transfert n'a pas de motif de création ni de destruction : le stock des stations et le contenu des caissons forment ensemble la quantité conservée.

## 4. Simplifications

| Simplification (provisoire) | Remplacée par |
| --- | --- |
| un caisson se mesure en masse, sans volume | le volume des biens et des soutes |
| un caisson est toujours dans une soute | le dépôt, le vol et la saisie de caissons |
| un caisson et son contenu n'ont pas de propriétaire | la propriété des marchandises et les échanges payés |
| un transfert est instantané pour le composant | les durées à quai, posées par le service de ravitaillement |

La masse propre d'un caisson et l'état des composants sont traités au calibrage et en section 3.3.

## 5. Invariants

- **CG-I1** Pour chaque bien, la somme des stocks des stations et des contenus des caissons ne varie que par les motifs de création et de destruction du marché.
- **CG-I2** Remplacé par CT-I2 de `specs/noyau/conteneurs.md` (2026-12-11) : un conteneur porte des lignes dont la somme ne dépasse pas la capacité du format standard.
- **CG-I3** Une soute ne porte jamais plus de caissons que son module en admet.
- **CG-I4** Une propriété calculée n'est ni un fait ni une partie de l'état.
- **CG-I5** Mêmes faits, mêmes contenus et mêmes valeurs calculées, au rejeu complet comme depuis un instantané.
- **CG-I6** Un fait refusé laisse l'état et le FactLog inchangés.
- **CG-I7** Un monde sans caisson ni propriété garde les empreintes de référence figées.
- **CG-I8** Aucune propriété, aucun module et aucune valeur n'est nommé dans le code du noyau, pas même les deux propriétés de soute : la convention de cargaison les donne.

Sans convention de cargaison, tout caisson est refusé (`cargo_not_a_hold`). Le vol a sa propre convention, qui reprend notamment la propriété de capacité (`specs/noyau/vol-et-carburant.md`, FL-I7).

## 6. Critères d'acceptation

| Id | Exigence | Test (une phrase) | Nature |
| --- | --- | --- | --- |
| CG-T01 | 3.3 | Les six propriétés de l'Aube valent les résultats du calibrage, calculés depuis les données du monde de référence. | acceptation |
| CG-T02 | 3.3, CG-I4 | Un composant de plus ou de moins change la somme sans autre écriture, et aucun fait ni octet d'état ne porte le total. | métamorphique |
| CG-T03 | 3.3 | Chaque code de refus de la section 3.3 est obtenu. | négatif |
| CG-T04 | CG-I1 | Sur des suites tirées au hasard de chargements, déchargements et échéances, le bilan de chaque bien est nul après chaque fait. | propriété |
| CG-T05 | CG-I2, CG-I3 | Sur les mêmes suites, aucun caisson ni aucune soute ne sort de ses bornes. | propriété |
| CG-T06 | CG-I6, 3.5 | Pour chaque code de la section 3.5, le fait est refusé avec ce code, et l'état et le FactLog sont inchangés. | négatif |
| CG-T07 | CG-I5 | Rejeu complet et rejeu depuis un instantané donnent les mêmes contenus et le même fait suivant. | métamorphique |
| CG-T08 | 3.6 | L'échéance qui suit un chargement part du stock diminué. | acceptation |
| CG-T09 | CG-I7 | Les empreintes de référence existantes sont inchangées. | porte |
| CG-T10 | CG-I8 | La garde des identifiants de catalogue ne trouve aucun identifiant de propriété ni de module dans le noyau, pas même les deux propriétés de soute. | négatif |
| CG-T11 | 3.1 | Le chargeur refuse une propriété ou une valeur sans statut, une valeur décimale, un module sans propriété exigée, une agrégation inconnue et un caisson hors d'une soute. | négatif |
| CG-T12 | 3.2 | Le monde de référence contient le réservoir de l'Aube et ses quatre caissons vides. | acceptation |

## 7. Scénarios d'acceptation

À écrire en Gherkin après validation de cette spécification.

| Id | Règle |
| --- | --- |
| CG-S1 | les caractéristiques d'un vaisseau sont celles de ses modules |
| CG-S2 | charger puis décharger déplace la marchandise sans en créer ni en perdre |
| CG-S3 | un chargement impossible est refusé : vaisseau non amarré, caisson plein, quantité trop grande, stock insuffisant |
| CG-S4 | une soute ne reçoit pas plus de caissons qu'elle n'en admet |

## 8. Termes à ajouter au glossaire avec le code

| Français | Anglais proposé |
| --- | --- |
| caisson | `CargoContainer` |
| soute | `CargoHold` |
| réservoir de carburant | `FuelTank` |
| vitesse d'éjection | `exhaust velocity` |
| poussée | `thrust` |
| propriété déclarée | `DeclaredProperty` |
| agrégation | `Aggregation` |

## 9. Sources

Aucune : composant technique, sans règle de jeu.
