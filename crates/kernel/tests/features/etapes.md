# Jeu d'étapes des `.feature` (A, B, C appliquées à la règle 1 de `journal_de_bord` ; F1 à F3 pour les règles 2 et 2 bis ; D, E non appliquées)

Origine : section 4 de `specs/noyau/mcd-tranche-verticale.md` (impacts du MCD validé). Convention d'écriture : `docs/decisions/2026-11-22-workflow-gherkin.md`, section 9. Ce fichier est le seul endroit où le jeu d'étapes est décrit.

La reformulation « dont "R1" est le robot » est refusée : ambiguë, et elle impose tout le décor à chaque règle. Convention retenue : `docs/decisions/2026-11-22-workflow-gherkin.md`, section 9. Chaque étape est un `Étant donné` qui ne pose que des faits du monde ; une règle ne combine que celles dont elle a besoin.

| Étape | Faits qui la réalisent |
| --- | --- |
| A. `le vaisseau "Aube"` | `vessel.registration.completed` (cite le lieu du vaisseau, créé avant) |
| B. `le journal de "Alma", dont l'original est dans "Aube"` | `logbook.rights.granted` (droits à Alma), `logbook.original.placed` (original dans Aube) |
| C. `le robot "R1", qui sert le journal de "Alma"` | `robot.logbook.linked` (fidélité déduite, aucun fait de fidélité) |
| D. commandement : `"Alma" est capitaine de "Aube"`, `"Gabriel" est membre de l'équipage`, `"Gabriel" est désigné successeur par les statuts` | faits de commandement, d'équipage et de statuts : non nommés à ce jour, à proposer au codage |
| E. propriété : `"Alma" possède 500 crédits` | fait de crédit existant |
| F. présence : `"Alma" se trouve dans "Aube"`, `"Gabriel" se trouve à "B1"` | `character.creation.completed` au lieu du vaisseau (dans) ou de B1 (à) ; aucun fait de déplacement n'existe dans le noyau |

## Étapes appliquées (règle 1 de `journal_de_bord`) : faits créés en coulisse

Les étapes A, B, C sont définies dans `crates/kernel/tests/acceptance.rs`. Chacune enregistre, en plus des faits du tableau, des faits que le scénario ne nomme pas. Tous portent le motif de création `reference_world` et le tick 100. Un lieu ou un personnage déjà créé n'est pas recréé.

| Étape | Faits créés en coulisse | Motif |
| --- | --- | --- |
| A. `le vaisseau "Aube"` | `place.creation.completed` du lieu de base « B1 » et du lieu « Aube (lieu) », s'ils n'existent pas | l'immatriculation exige un lieu d'amarrage existant (`moored_at`) et cite un lieu existant, non constitué par un autre vaisseau (`place`) |
| | `character.creation.completed` de « propriétaire de Aube », à B1 | l'immatriculation exige un propriétaire existant ; le scénario n'en nomme aucun, donc un personnage anonyme |
| | dans `vessel.registration.completed` : les systèmes et composants de la recette de la première classe de vaisseau, l'identité permanente `PI-<id>`, le pavillon `reference_flag` | le validateur exige que les systèmes suivent la recette de la classe ; identité et pavillon sont des champs obligatoires du fait, sans valeur de scénario |
| B. `le journal de "Alma", dont l'original est dans "Aube"` | `place.creation.completed` de B1, s'il n'existe pas | le personnage est créé à un lieu existant |
| | `character.creation.completed` de « Alma », à B1, s'il n'existe pas | le titulaire des droits doit exister avant le journal |
| C. `le robot "R1", qui sert le journal de "Alma"` | dans `robot.creation.completed` : la prise d'interface « R1 (prise) », de type `vessel`, et le lieu du robot, qui est le lieu du vaisseau où est l'original | la création d'un robot crée aussi sa prise d'interface (identifiant distinct exigé) ; le robot est placé là où il sert |

## Faits de définition créés en coulisse

Les `Étant donné` ne nomment aucune définition. Avant le premier fait de création d'un scénario, la première étape exécutée (`ensure_catalog` dans `crates/kernel/tests/acceptance.rs`) enregistre, une seule fois, les faits de définition du catalogue de test `crates/kernel/tests/data/catalogue-test.json`, lus avec `std` par `crates/kernel/tests/common/mod.rs` : motifs de création (le motif `bootstrap` d'abord), types d'interface, catégories d'entrée et types affirmables, modules de vaisseau, classe de vaisseau, modèle de robot, version du modèle avec son protocole. L'étape C cite la version de ce catalogue dans `robot.creation.completed` (`model_version`). Aucune valeur du catalogue n'est un littéral du Rust des tests de recette ; les `.feature` sont inchangés.

L'ordre des faits est celui exigé par le validateur : lieux, personnage, vaisseau (qui cite son lieu), journal, robot.

Dépendances : B suppose A (l'original est placé dans un vaisseau immatriculé) ; C suppose B (le robot sert un journal existant).

Étapes utilisées, règle par règle :

| Fichier, règle | Étapes |
| --- | --- |
| `journal_de_bord`, entrées du robot (JB, OC 5) | A, B, C |
| `journal_de_bord`, entrée de personnage, affirmation structurée (règle 2) | A, F1, B |
| `journal_de_bord`, écriture réservée au détenteur à portée d'interface (règle 2 bis) | A, F1, B (détenteur dans le vaisseau) ; A, F2, B (autre dans le vaisseau) ; A, F3, B (autre ou détenteur à la base) |
| `journal_de_bord`, entrée non modifiable, seulement annotable (OC 8) | A, B ; le scénario « le robot ne peut pas modifier » ajoute C |
| `lecture_et_position`, lecture du journal et position (OC 1) | A, B, F ; le détenteur ailleurs que dans le vaisseau : B et le lieu de création du personnage (F) |
| `journal_de_bord`, copie datée du robot (OC 2, SC 9) | A, B, C ; le captif sans son robot : présence ailleurs (F) |
| `journal_de_bord`, ravisseurs et copie (SC 7, 8, 9) | A, B, C et la captivité (fait à nommer) |
| `succession`, mort et désignation par les statuts (SC 1) | A, B, C, D |
| `succession`, abandon sans acceptation (SC 2, 6) | A, B, C, D |
| `succession`, seul le journal est transmis (PU 4, 5) | A, B, C, D, E ; le dernier exemple (détenir le journal sans autorité) : B et les statuts (D) seulement |
| `personnage`, un seul personnage (PU 1, 2) | premier exemple : A, B, C, D ; second exemple : le contrôle du joueur seulement |
| `memoire_robot`, mémoire d'un robot détruit (PU 7, SC 11) | A, B, C, E ; entrées et nouveau robot : étapes propres à la règle |

## Étapes de présence pour les règles 2 et 2 bis

Le noyau n'a pas de fait de déplacement (`character.place.entered/left`, proposés par le MCD, non codés). Tant que ces faits n'existent pas, « se trouve dans » et « se trouve à » sont réalisés par le lieu de création du personnage, que `location_of` lit.

| Étape | Faits créés | Remarque |
| --- | --- | --- |
| F1. `"Alma" se trouve dans "Aube"` | `character.creation.completed` de « Alma » au lieu du vaisseau | doit précéder B : B ne recrée pas un personnage existant |
| F2. `"Gabriel" se trouve dans "Aube"` | `character.creation.completed` de « Gabriel » au lieu du vaisseau | Gabriel ne détient aucun droit |
| F3. `"Alma" se trouve à "B1"`, `"Gabriel" se trouve à "B1"` | `character.creation.completed` du personnage au lieu de base « B1 » (créé en coulisse s'il n'existe pas) | fait positif : un lieu de base, jamais une négation ; il n'existe plus de notion « à bord » : un personnage se trouve toujours dans un lieu, qui peut être un vaisseau (en vol ou à quai) |

Interface du vaisseau reliée au journal : aucun fait d'interface n'est créé pour un vaisseau. Elle est déduite : les interfaces d'un vaisseau sont celles de son lieu (MCD-16), et l'étape B (`logbook.creation.completed`) place l'original dans ce vaisseau. L'étape B suffit donc à relier le journal à l'interface du vaisseau ; le lieu du vaisseau est celui d'une interface reliée au journal. Écart à signaler à JF : un fait créant explicitement cette interface reste à spécifier s'il le souhaite.

Ordre : A, F, B (personnages avant le journal).

Quand : `"Alma" ajoute à son journal une entrée …` émet l'intention `logbook.entry.add` (`specs/noyau/intention-ajout-entree.md`). Alors : `l'entrée affirme le type "…"` lit le champ `claim.type` ; `aucun fait "…" n'est enregistré` lit le journal de faits.

Les étapes de commandement (D) et de captivité n'ont pas de fait ni de nom arrêté : elles se proposent règle par règle, au codage.

## Étapes du chargement ancré (`chargement_ancre.feature`)

Les étapes sont dans `crates/kernel/tests/anchored/mod.rs` et n'appellent que l'API publique du noyau. Le journal est construit par ajouts simples : un fait par tick, le point de contrôle à l'indice du nombre de faits du préfixe. Une altération remplace un fait par celui d'un journal parallèle identique jusqu'à lui (même prédécesseur, autre contenu), via `facts_mut` sous la fonctionnalité `test-support`. Les nombres de faits acceptent les espaces de milliers (« 5 000 »). Le test de propriété sur N racines de hasard reste dans `snapshot.rs` (CA-T01 à CA-T11).

## Étapes des règles (`definition_des_regles.feature`, `droits_de_douane.feature`, `licences.feature`)

Les étapes sont dans `crates/kernel/tests/rules/mod.rs`.

- **Règles d'essai** (`definition_des_regles.feature`) : chaque `Étant donné` décrit une règle ou un type de fait d'essai, gardé en brouillon. « Le moteur charge les règles » écrit le texte TOML de chaque brouillon, le lit avec le chargeur de règles, puis enregistre le tout par `Kernel::record_rules`. Un type d'essai `test.event.occurred` (champ `amount`) sert de déclencheur à défaut d'un autre, et chaque brouillon reçoit son type de sortie. « Le chargement est refusé » couvre le refus du chargeur comme celui de l'admission ; la même phrase sert au chargement d'un instantané.
- **Rejeu** : le monde avance aux ticks 0, 50, 99, 100, 150 et 200. Les faits sont recopiés dans un second FactLog, où l'instantané du tick 150 ajoute son point de contrôle.
- **Règles de `regles/`** : le fichier de règle et les schémas `schemas/facts/` des types qu'il cite sont lus par le chargeur. Tout fait lu par un `Alors` est vérifié contre son schéma.
- **Faits sources** : ils sont injectés par `Kernel::inject_source_fact` (fonctionnalité `test-support`), avec l'émetteur que leur schéma autorise. Un fait de flux doit produire un droit puis une masse contournée.
- **Valeurs** : les noms des scénarios (produit, origine, autorité) sont traduits en codes entiers par une table propre au test. La part contournée et les tarifs cités sont comparés au paramètre de la règle, dont l'unité est vérifiée ; un tarif est décrété par un fait `tariff.decreed`.
- **Licences** : le statut déclaré refuse le sucre d'origine étrangère et accorde le coton de même origine, pour qu'un refus vienne du statut et non d'une absence de licence.

## Étapes du marché de station (`marche_de_station.feature`)

Définies dans `crates/kernel/tests/market_steps/mod.rs`. La première ligne de marché décrite enregistre les types de `schemas/facts/`, les règles de `regles/` et les motifs du marché ; la station est unique, une période dure une semaine et la première échéance tombe à la fin de la première période.

| Étape | Faits créés ou lecture |
| --- | --- |
| `des lignes de marché ayant ces données communes` (table) | aucun : les données sont reprises par chaque ligne décrite ensuite |
| `une ligne de B au prix de P, de sensibilité de prix S, qui produit Q par période` | `market.line.declared` au tick 0 |
| `la production de B rétablie à Q après N périodes` | `market.production.set` au tick de la N-ième échéance, écrit pendant l'avance du temps, après cette échéance |
| `le temps du monde avance de N périodes` | avance du temps jusqu'à la N-ième échéance ; aucun échec de règle ni refus n'est admis |
| `le prix affiché du B est P`, `le stock de B est Q` | état de la ligne, obtenu par rejeu complet |
| `la demande de B de la période est D` | dernier `market.flows.applied` du bien |

## Étapes des positions orbitales (`positions_orbitales.feature`)

Définies dans `crates/kernel/tests/orbit_steps/mod.rs`. Les motifs de création sont ceux du catalogue d'essai ; chaque fait enregistré est vérifié contre son schéma.

| Étape | Faits créés ou lecture |
| --- | --- |
| `ces corps célestes` (table) | un `space.body.defined` par ligne ; sans corps central, c'est un corps central ; la désignation reprend l'identifiant |
| `une station S rattachée à C` | `place.creation.completed` si « S » n'existe pas encore, puis `place.body.declared` |
| `une station S sans rattachement` | `place.creation.completed` seul |
| `la distance de A à B est demandée au temps T` | requête `distance_between` ; un nom jamais décrit est un lieu inconnu |
| `un trajet de A à B est estimé, départ au temps T, à G mm/s²` | requête `travel_estimate` |
| `la demande n'enregistre aucun fait` | longueur du journal de faits, comparée à celle d'avant la requête |

## Étapes de la cargaison (`cargaison.feature`)

Définies dans `crates/kernel/tests/cargo_steps/mod.rs`. Les motifs de création sont ceux du catalogue d'essai ; un module de vaisseau du catalogue d'essai garde sa définition, les autres sont définis par l'étape ; chaque fait enregistré est vérifié contre son schéma. Un vaisseau a une classe à son nom, un système par catégorie de ses modules et un propriétaire anonyme. Une ligne de sucre n'a ni production ni échéance atteinte.

| Étape | Faits créés ou lecture |
| --- | --- |
| `ces propriétés de modules` (table) | un `catalog.property.defined` par ligne |
| `ces modules de vaisseau avec leurs valeurs` (table) | `vessel.system.defined` ou `vessel.module.defined` si le modèle manque, avec les valeurs de la table |
| `un vaisseau V amarré à S avec ces modules` (table) | `vessel.class.defined`, `place.creation.completed`, `vessel.registration.completed` |
| `à S un stock de sucre de Q` | `ledger.reason.defined`, `market.good.defined` et types de faits à la première ligne, puis `market.line.declared` |
| `un caisson C vide dans la soute de V`, `N caissons vides …` | `cargo.container.declared`, accepté |
| `un caisson C dans la soute de V, chargé de Q de sucre à S` | déclaration puis `cargo.container.loaded`, acceptés |
| `un caisson C est déclaré dans la soute de V` / `dans le module M de V` / `dans la soute numéro N de V` | `cargo.container.declared`, accepté ou refusé |
| `le chargement` / `le déchargement … est enregistré` | `cargo.container.loaded` / `cargo.container.unloaded`, accepté ou refusé |
| `la propriété P de V est demandée` | requête `vessel_property` |
| `le stock de sucre à S est Q` | état de la ligne, obtenu par rejeu complet |
| `le caisson C contient Q de sucre` / `est vide` | requête `cargo_container` |
| `la quantité totale de sucre est Q` | stocks des stations plus contenus des caissons |
| `la soute de V porte N caissons` | requête `containers_in` |
| `le mouvement de cargaison est refusé avec le motif M` | refus du dernier fait soumis ; longueur du journal de faits inchangée |

## Étapes des préréglages (`prereglages.feature`)

Définies dans `crates/kernel/tests/preset_steps/mod.rs`, avec les étapes de la cargaison. Une classe d'essai a une seule catégorie, `test_fitting`, et une station « B1 » reçoit ses vaisseaux ; chaque fait enregistré est vérifié contre son schéma. Un vaisseau a une classe à son nom, un système par catégorie de ses modules et un propriétaire anonyme.

| Étape | Faits créés ou lecture |
| --- | --- |
| `une classe C de masse à vide M avec P places de module et ces emplacements` (table) | `vessel.class.defined` (un emplacement par sorte, en `test_fitting`) et `vessel.class.property.declared` de `crew_max` |
| `la classe C admet N caissons` | `vessel.class.property.declared` de `container_slots` |
| `un préréglage P de la classe C avec ces systèmes` (table), `ce préréglage emporte ces modules` (table) | rien : le préréglage est retenu, la table des modules suit celle des systèmes |
| `le préréglage P est admis` | `vessel.preset.defined`, accepté |
| `le préréglage P est défini` | `vessel.preset.defined`, accepté ou refusé |
| `le préréglage est refusé avec le motif M` | refus du dernier préréglage ; longueur du journal de faits inchangée |
| `un vaisseau V de la classe C amarré à S avec ces modules` (table) | `place.creation.completed` du lieu du vaisseau, puis `vessel.registration.completed`, accepté |
| `un vaisseau V est immatriculé dans la classe C à S avec ces modules` (table) | idem, accepté ou refusé |
| `le vaisseau est refusé avec le motif M` | refus de la dernière immatriculation ; longueur du journal de faits inchangée |

## Étapes des achats en crédits (`achats_en_credits.feature`)

Définies dans `crates/kernel/tests/credit_steps/mod.rs`, avec les étapes de la cargaison. Les montants s'écrivent en crédits, au millième au plus (« 15,3 ») ; chaque fait enregistré est vérifié contre son schéma.

| Étape | Faits créés ou lecture |
| --- | --- |
| `à S un stock de sucre de Q affiché à P crédits` | comme le stock de sucre, avec ce prix affiché |
| `la caisse de S ouverte avec M crédits` | à la première caisse, motif comptable et unité `credit`, types de faits ; puis `credit.account.opened`, accepté |
| `l'achat par A de Q de sucre à V dans C au prix de P crédits est enregistré` | `cargo.container.purchased`, accepté (étant donné) ou accepté ou refusé (quand) |
| `la quantité de sucre que A peut payer à V est demandée` | requête `affordable_quantity` |
| `la quantité payable est Q` | réponse de la requête |
| `le contenu du caisson C appartient à S` | requête `cargo_container` |
| `la caisse de S contient M crédits` | requête `credit_balance` |
| `le total des crédits est M` | somme des soldes des caisses ouvertes par le scénario |
| `l'achat est refusé avec le motif M` | refus du dernier fait soumis ; longueur du journal de faits inchangée |

## Étapes du vol et carburant (`vol_et_carburant.feature`)

Définies dans `crates/kernel/tests/flight_steps/mod.rs`, avec les étapes de la cargaison, des positions orbitales et des achats. Les scénarios de cette fonctionnalité partent du temps 0 (`crates/kernel/tests/acceptance.rs`) ; chaque fait enregistré est vérifié contre son schéma, y compris ceux écrits par le moteur.

| Étape | Faits créés ou lecture |
| --- | --- |
| `la limite de vol de A mm/s²` | motifs `fuel.initial`, `fuel.refuel`, `fuel.burn`, unité `fuel`, convention de vol, types de faits, puis `flight.limit.defined` |
| `le réservoir de V rempli de Q kg` | `vessel.tank.filled`, accepté |
| `la destination S est programmée pour V à A mm/s²` | `vessel.destination.programmed`, accepté (étant donné) ou accepté ou refusé (quand) |
| `le plein de Q kg de V à S est enregistré` | `vessel.refuel.completed`, accepté (étant donné) ou accepté ou refusé (quand) |
| `N caissons de la soute de V, chargés chacun de Q de sucre à S` | pour chacun, `cargo.container.declared` puis `cargo.container.loaded`, acceptés |
| `le monde avancé jusqu'au tick N` / `le monde avance jusqu'au tick N` | avance du temps : échéances des stations et faits de fin de vol |
| `le carburant à bord de V est demandé au temps T`, `le carburant demandé est Q kg` | requête `fuel_on_board` |
| `la position de V est demandée au temps T`, `la position est …`, `au temps T, la position de V est …` | requête `vessel_position` |
| `le réservoir de V contient Q kg` | requête `fuel_on_board` à l'heure du tick courant |
| `le carburant à bord et le carburant détruit de V totalisent Q kg` | réservoir plus le brûlé du fait d'arrivée |
| `l'arrivée` / `l'amarrage` / `la panne sèche … est enregistré au tick N` | unique fait de ce type pour le vaisseau |
| `la position à la panne est …`, `la vitesse à la panne est …` | champs de l'unique `vessel.flight.exhausted` |
| `V est en vol de A vers B` / `à quai à S` / `à la dérive` | requête `vessel_state` |
| `la destination programmée de V est S` | requête `programmed_destination` |
| `la programmation` / `le plein est refusé avec le motif M` | refus du dernier fait soumis ; longueur du journal de faits inchangée |

## Étapes des appels de détresse (`appels_de_detresse.feature`)

Définies dans `crates/kernel/tests/distress_steps/mod.rs`, avec les étapes du vol et carburant. La fonctionnalité part du temps 0 ; chaque fait enregistré est vérifié contre son schéma.

| Étape | Faits créés ou lecture |
| --- | --- |
| `ces natures de détresse` | types de faits, puis un `distress.nature.defined` par ligne |
| `l'appel de détresse N de V déclaré` / `est déclaré` | `vessel.distress.declared`, accepté (étant donné) ou accepté ou refusé (quand) |
| `l'appel de V est levé` | `vessel.distress.cancelled`, accepté ou refusé |
| `les appels en cours sont` / `aucun appel n'est en cours` | requête `distress_calls` |
| `l'appel de V a pour cause sa panne sèche` | cause de l'unique `vessel.distress.declared` |
| `l'appel est refusé` / `la levée est refusée avec le motif M` | refus du dernier fait soumis ; longueur du journal de faits inchangée |

## Étapes du rendez-vous (`rendez_vous.feature`)

Définies dans `crates/kernel/tests/rendezvous_steps/mod.rs`, avec les étapes du vol et carburant. La fonctionnalité part du temps 0.

| Étape | Faits créés ou lecture |
| --- | --- |
| `la propulsion de V coupée` / `est coupée` | `vessel.engine.cut`, accepté (étant donné) ou accepté ou refusé (quand) |
| `le rendez-vous de V avec C à A mm/s² programmé` / `est programmé` | `vessel.rendezvous.programmed`, accepté ou accepté ou refusé |
| `V est à couple de C` | requête `vessel_state` |
| `la fin du rendez-vous de V avec C est enregistrée au tick T` | l'unique `vessel.rendezvous.completed` de V |
| `la coupure est refusée` / `le rendez-vous est refusé avec le motif M` | refus du dernier fait soumis ; longueur du journal de faits inchangée |

## Étapes de la reprise et du remorquage (`reprise_et_remorquage.feature`)

Définies dans `crates/kernel/tests/resumption_steps/mod.rs`, avec les étapes du vol, du carburant et du rendez-vous. La fonctionnalité part du temps 0.

| Étape | Faits créés ou lecture |
| --- | --- |
| `la reprise de vol de V vers S à A mm/s² programmée` / `est programmée` | `vessel.resumption.programmed`, accepté ou accepté ou refusé |
| `Q kg de carburant transférés de D à R` / `sont transférés` | `vessel.fuel.transferred`, accepté ou accepté ou refusé |
| `le remorquage de C par R vers S à A mm/s² programmé` / `est programmé` | `vessel.tow.programmed`, accepté ou accepté ou refusé |
| `V vole vers S` | requête `vessel_state`, quelle que soit l'origine |
| `V est remorqué par R` | requête `vessel_state` |
| `la reprise est refusée` / `le transfert` / `le remorquage est refusé avec le motif M` | refus du dernier fait soumis ; longueur du journal de faits inchangée |

## Étapes des factures et des dettes (`factures_et_dettes.feature`)

Définies dans `crates/kernel/tests/bill_steps/mod.rs`, avec les étapes des achats. La station, son stock et « se trouve à » viennent des étapes existantes.

| Étape | Faits créés ou lecture |
| --- | --- |
| `l'organisation O` | `organization.declared` |
| `la caisse du propriétaire P ouverte avec M crédits` | `credit.owner_account.opened`, accepté |
| `la facture de M crédits adressée par C à D enregistrée` / `est enregistrée` | `credit.bill.issued`, accepté ou accepté ou refusé |
| `D n'a aucune dette` | requête `debts`, après un dernier fait accepté |
| `les dettes de D sont` | requête `debts` : créancier et montant, dans l'ordre |
| `la facture est refusée avec le motif M` | refus du dernier fait soumis ; longueur du journal de faits inchangée |

## Étapes du dépannage (`depannage.feature`)

Définies dans `crates/kernel/tests/rescue_steps/mod.rs`, avec les étapes du vol, du carburant, du rendez-vous, de la détresse et des factures. La fonctionnalité part du temps 0.

| Étape | Faits créés ou lecture |
| --- | --- |
| `ces réponses aux natures de détresse` | types de faits du dépannage ; `rescue.response.defined` par ligne |
| `le service de dépannage de V à S à A mm/s², à P crédits par kilogramme avec une marge de M pour mille` | `rescue.service.declared`, accepté |
| `la mission de dépannage de D vers C commence au tick T` | l'unique `rescue.mission.started` de D vers C |
| `aucune mission de dépannage n'a commencé` | aucun `rescue.mission.started`, après un dernier fait accepté |

## Étapes de la quête du colis personnel (`quete-du-colis-personnel.feature`)

Définies dans `crates/kernel/tests/quests.rs`, harnais propre. Le monde de test est importé en état zéro (deux stations, leurs cohortes, un vaisseau amarré à chacune, le personnage et un tireur) ; la racine de hasard est cherchée pour que la première publication tombe à Cérès et non à Vesta.

| Étape | Faits créés ou lecture |
| --- | --- |
| `un gabarit de quête "G" avec un délai de livraison de N jours`, `une validité de demande de N jours`, `une récompense possible "O"` | définitions `QuestTemplateDefined` et `PersonalItemTypeDefined` (colis, récompense) |
| `le monde publie une demande "G" à "S"` | avance jusqu'au premier `quest.request.published` |
| `le personnage dans le hall de "S"` | changement de pièce si besoin, puis présence au hall public |
| `le personnage accepte la demande`, `le personnage remet le colis` | intentions `QuestAccept`, `QuestDeliver` |
| `le destinataire mort` | tir mortel du tireur sur le destinataire matérialisé |
| `N jours passent sans acceptation`, `N jours passent sans remise` | avance du monde ; lecture de `quest.request.expired` ou `quest.request.failed` |

## Étapes de la survie du personnage joué (`faim_et_sommeil_du_personnage.feature`)

Définies dans `crates/kernel/tests/needs_steps/mod.rs`. Le personnage est l'occupant d'un vaisseau à quai, avec 3 points de vie.

| Étape | Faits créés ou lecture |
| --- | --- |
| `un personnage joué, éveillé et rassasié` | seuils des fixtures, contrôle du personnage, intention `Rest` (éveillé) |
| `il a perdu N points de vie` | fait `character.projectile.hit` |
| `il mange à bord`, `il boit un café à bord` | intention `MealEaten` |
| `il s'endort`, `il se réveille`, `le joueur s'absente` | intention `Rest` |
| `il se relève` | intention `Recover` |
| `sa faim est X et sa fatigue est Y`, `il est reposé` | lecture de `needs_of` |

## Étapes du pilotage AUTO et MANUEL (`pilotage_auto_manuel.feature`)

Définies dans `crates/kernel/tests/thrust_steps/mod.rs`, avec les étapes du vol et carburant. Les ordres passent par l'intention `vessel.thrust` du personnage aux commandes.

| Étape | Faits créés ou lecture |
| --- | --- |
| `le vaisseau V en vol de A vers B, en AUTO, avec le personnage P aux commandes` | départ programmé, contrôle du personnage, poste de pilotage |
| `le préavis d'alarme de freinage de N secondes` | `preavis_de_freinage` de la limite de vol |
| `P demande une consigne de N vers l'avant` / `vers l'arrière` | intention `vessel.thrust`, avec consigne et sens |
| `P demande le retour en AUTO` | intention `vessel.thrust` vide |
| `V est en MANUEL`, `V est en AUTO` | lecture du vol en cours |
| `le fait "thrust_changed" de V porte…` | dernier `vessel.thrust.changed` : mode, cause, consigne |
| `le fait "braking_alarm"`, `le fait "braking_missed"` | `vessel.braking.alarm`, `vessel.braking.missed`, écrits par le temps |
| `le rejeu complet des faits donne le même état` | empreinte de l'état après rejeu |
