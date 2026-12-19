# Composant du noyau : inventaire personnel, jalons 1 à 3

- Statut : J1 implémenté et conditionnellement validé ; J2 validé conditionnellement et vérifié avant J3 ; J3 implémenté et validé par JF (2026-12-17)
- Date : 2026-12-17
- Porte visée : dérogation cabine privée déjà acceptée ; jalons futurs à confirmer dans `docs/feuille-de-route.md`
- Références : `specs/noyau/cabine-privee-du-commandant.md`, `specs/noyau/sante-des-equipiers-et-uniformes.md`, `docs/architecture.md` sections 4, 5 et 9
- Arbitrages reçus : chaque type d'objet est distinct de ses instances ; chaque pile a une identité ; propriété distincte de localisation ; unicité de localisation, atomicité des transferts et conservation des quantités ; noyau autoritaire ; intentions, faits et projections ; actions temporisées intégrables plus tard ; aucune correspondance automatique capacité/composant ; capacité réputée implémentée seulement si utilisable sur un objet personnel et couverte par des tests.

## 1. Objet

Définir un socle d'inventaire personnel qui représente les types, les instances, leur propriétaire et leur localisation sans confondre ces notions. Le réaliser par incréments vérifiables : d'abord le contrat et les données, puis le transfert persistant entre l'inventaire porté et le placard de cabine, enfin l'équipement et le déséquipement de l'uniforme comme première capacité appliquée à une instance personnelle.

Ce composant ne définit pas encore les autres capacités du référentiel fonctionnel, l'acquisition, l'échange entre personnages, le dépôt au sol, les conteneurs imbriqués ni les actions temporisées.

## 2. Contrat commun

### 2.1 Type et instance

- Un **type** est une définition de catalogue : identité stable, désignation localisée par la couche d'affichage, capacités déclarées et paramètres requis par ces capacités.
- Une **instance** est un objet particulier de ce type. Elle possède un identifiant stable et unique, un propriétaire éventuel et exactement une localisation physique à un instant donné.
- Une **pile** est une instance de type empilable portant une quantité entière strictement positive et une identité propre. Fractionner ou fusionner des quantités devra préserver la somme ; ces actions ne sont pas incluses dans les jalons 1 à 3.
- La propriété et la localisation sont des dimensions distinctes. Changer de localisation ne change pas le propriétaire. Un transfert de propriété ne peut être déduit d'un déplacement physique.

### 2.2 Actions et autorité

- Le client demande une action par une intention ; le noyau vérifie les préconditions et décide d'accepter ou de rejeter.
- Une action acceptée produit un fait décrivant le changement. Les projections reconstruisent l'état depuis les faits et les instantanés ; le client affiche la projection et ne décide pas de l'état.
- Un refus ne modifie aucun état. Les transferts changent la localisation de la source vers la destination de façon atomique.
- Une action temporisée devra pouvoir être raccordée au même contrat (demande, acceptation/état en cours, achèvement ou interruption, faits et projection). Aucun état d'action temporisée ni ordonnanceur n'est inclus dans ces jalons.

### 2.3 Disponibilité d'une capacité

Une capacité n'est implémentée que si une instance personnelle correspondante peut être utilisée par une action de joueur, avec préconditions validées côté noyau, effet observable et état restauré après rejeu, et si des tests positifs et négatifs la couvrent. La seule présence d'un type, d'une intention apparentée dans un autre système ou d'une représentation graphique ne suffit pas.

## 3. Jalons

### J1 — Contrat et modèle des objets personnels

**But.** Établir le vocabulaire et les invariants de données qui rendent possible l'inventaire sans choisir un composant logiciel par capacité.

**Inclus.** Définitions de type distinctes des instances ; identifiant d'instance ; propriétaire distinct de localisation ; identité/quantité des piles ; localisation unique ; provenance d'état par faits/projections ; définition explicite des opérations hors périmètre. Aucun transfert, usage, création en jeu, vente ou stockage client autoritaire n'est livré à ce jalon.

**Critères d'acceptation et tests associés.**

| ID | Critère vérifiable | Test associé |
| --- | --- | --- |
| INV-J1-01 | Deux instances du même type ont des identités distinctes et peuvent avoir des propriétaires ou localisations distincts. | Test unitaire de projection : deux créations d'instances d'un type ne se confondent pas. |
| INV-J1-02 | Chaque instance, y compris une pile, a une identité propre distincte de l'identifiant de son type ; une instance conserve son nombre entier d'unités. | Tests unitaires de séparation type/instance, d'identité distincte entre piles du même type et de sérialisation canonique de leur quantité. Les règles de positivité, fractionnement, fusion et conservation des quantités relèvent du jalon Stackable. |
| INV-J1-03 | Une instance a au plus un propriétaire et exactement une localisation physique dans tout état valide. | Tests de propriétés sur projection/rejeu, dont faits contradictoires ou incomplets rejetés selon le contrat retenu. |
| INV-J1-04 | Propriété et localisation peuvent varier indépendamment dans le modèle sans que le changement de l'une modifie l'autre. | Test de projection comparant les champs avant/après un fait de localisation et un fait de propriété distincts ; ce jalon ne fournit pas encore d'intention de jeu pour ces changements. |
| INV-J1-05 | Les définitions de types et l'état initial des instances sont distingués ; aucune capacité n'est déduite seulement d'un nom ou d'un identifiant de type. | Test de chargement des définitions et d'état initial : référence de type inconnue refusée, type valide partagé par plusieurs instances. |
| INV-J1-06 | Reporté au jalon Stackable : conservation arithmétique des quantités lors du fractionnement ou de la fusion d'une pile. | Aucun test de comportement Stackable dans J1 ; J1 vérifie seulement que chaque pile est une instance identifiable et que sa quantité est représentée. |
| INV-J1-07 | Durant la transition, les uniformes de l'ancien système ne sont pas aussi déclarés dans l'inventaire personnel ; il n'existe pas deux sources pour la même possession. | Test d'intégration : l'uniforme initial est visible via `uniform_inventory`, tandis que le modèle `PersonalItems` ne contient aucune instance miroir. |

**Porte J1.** Les termes type, instance, pile, propriété, localisation, capacité, action, précondition, effet, refus et persistance sont sans ambiguïté ; chaque invariant a un test. Aucun test ne prétend qu'un objet est déjà transférable ou utilisable.

**État zéro et rejeu.** Les types entrent au catalogue par des faits de définition. Les instances de départ sont importées sans fait de création ; elles appartiennent à l'état initial authentifié et à l'instantané du tick 0. La reconstruction repart de cet instantané puis rejoue les faits postérieurs : le FactLog seul ne recrée pas l'état zéro. Les tests comparent les projections avant et après restauration, avec rejeu d'un fait ultérieur.

**Migration Uniforms — stratégie sans double source de vérité.** J1 ne duplique pas les uniformes : `Uniforms` reste leur source jusqu'à J3. Les objets initiaux sont importés depuis l'état zéro ; les faits `character.uniform.taken` v1 produisent une instance personnelle dont l'identité déterministe est dérivée du personnage `victim`, et `character.outfit.changed` migre vers cette instance. `uniform_available` vérifie cette instance migrée ; la projection `Uniforms` est retirée. `uniform_inventory` et `worn_uniform` dérivent les vues du modèle personnel et de l'affiliation initiale.

La migration historique est stable : l'identifiant synthétique réserve un espace distinct des identifiants ordinaires ; l'identifiant d'organisation reste l'affiliation du type migré, jamais l'identifiant de l'instance. Le rejeu du fait historique reconstruit donc la même instance sans association volatile.

### J2 — Transfert persistant entre inventaire porté et placard

**But.** Réaliser le premier parcours de validation, pour les instances personnelles et le placard de la cabine du capitaine.

**Actions demandées.** Le capitaine demande de ranger une instance portée dans le placard ou de reprendre une instance de ce placard vers l'inventaire porté. Le client transmet l'identifiant d'instance et la destination ; il ne transmet pas un nouvel état autoritaire.

**Préconditions.** Session et personnage concordants ; personnage commandant le vaisseau concerné ; personnage dans sa cabine privée ; instance existante, possédée par ce personnage et située à la source ; transfert entre les deux localisations autorisées ; capacité du placard respectée.

**Exécution et effet.** Le noyau vérifie toutes les préconditions avant mutation. Une acceptation déplace atomiquement l'instance vers l'autre localisation sans changer son identité, son type, sa quantité ni son propriétaire. Un rejet laisse intégralement l'état antérieur inchangé. Le placard accepte au plus huit instances, conformément à la décision cabine existante ; une pile compte comme une instance, quelle que soit sa quantité.

**Persistance.** L'acceptation est représentée par un fait versionné inclus dans les instantanés/projections persistés. Rejeu, restauration depuis instantané et reconnexion donnent la même localisation, propriété, identité et quantité.

**Critères d'acceptation et tests associés.**

| ID | Critère vérifiable | Test associé |
| --- | --- | --- |
| INV-J2-01 | Une instance portée par le capitaine est rangée dans le placard par une intention acceptée. | Scénario `Le capitaine range un objet qu'il porte` et tests noyau `pi_j2_t01`, `pi_j2_t04`. |
| INV-J2-02 | Une instance dans le placard est reprise dans l'inventaire porté par une intention acceptée. | Scénario `Le capitaine reprend un objet rangé` ; transfert aller-retour couvert par la projection du noyau. |
| INV-J2-03 | Un dépôt au-delà de huit instances est rejeté sans déplacement ; la huitième est acceptée. | `pi_j2_t03_the_eighth_item_is_accepted_and_the_ninth_is_refused` vérifie 7→8 et 8→9, état et tête de FactLog au refus. |
| INV-J2-04 | Une instance inexistante, non possédée, localisée ailleurs, déjà déplacée ou sollicitée par un personnage non autorisé ne peut être transférée. | Scénarios cabine + `pi_j2_t01` (source obsolète) et `pi_j2_t02` (propriété, autorisation, capacité, instance inconnue) ; les refus gardent projection et FactLog inchangés. |
| INV-J2-05 | Deux demandes concurrentes de transfert de la même instance ne peuvent produire ni duplication ni deux localisations. | `pi_j2_t01` sérialise deux demandes : la première est acceptée, la seconde est obsolète et refusée ; le FactLog ne contient qu'une transition. |
| INV-J2-06 | Un transfert conserve identité, propriétaire, type et quantité ; aucune perte ni duplication n'apparaît dans les projections. | `pi_j2_t04_transfer_conserves_multiple_instance_identities_and_quantities` compare trois instances et le total des quantités avant/après. |
| INV-J2-07 | Le transfert accepté survit à la restauration depuis instantané, au rejeu du FactLog et à la reconnexion. | `pi_j2_t01` couvre snapshot/replay ; `personal_item_transfer_survives_server_store_reopen_and_fact_replay` couvre la persistance serveur ; tests génériques `s11b` couvrent renvoi après reconnexion. |
| INV-J2-08 | La vue graphique affiche la projection reçue, soumet une intention, puis reflète acceptation/refus ; elle ne déplace pas l'état avant confirmation moteur. | `test_personal_storage.gd` vérifie glisser-déposer, état inchangé avant réponse, refus sans changement, puis projection acceptée et absence de défilement. |
| INV-J2-09 | Une intention acceptée renvoyée avec le même identifiant et le même contenu ne produit pas un second transfert ; un identifiant réutilisé avec un contenu différent est refusé. Une intention dont les préconditions sont devenues obsolètes est réévaluée contre l'état courant et refusée sans mutation. | Tests serveur d'idempotence/détection d'identifiant réutilisé ; tests noyau où l'objet a changé de localisation ou de propriétaire entre la préparation client et la soumission. |
| INV-J2-10 | Une instance équipée ne peut être rangée ; la demande est refusée sans changer sa localisation ni son état équipé. | Test d'acceptation au jalon J3, après introduction de l'état équipé, complétant le transfert J2. |

**Porte J2.** Tous les scénarios fonctionnels de transfert sont exécutables et verts ; mutations de chaque garde-fou rendent leur scénario correspondant rouge selon le workflow Gherkin accepté. La cabine existante reste sans PNJ et réservée au capitaine.

### J3 — Équipement et déséquipement de l'uniforme personnel

**But.** Valider une première capacité sur une instance personnelle : une instance d'uniforme possédée et portée peut être équipée, déséquipée ou remplacée par une autre tenue.

**Action demandée.** Le joueur demande d'équiper une instance d'uniforme par son identifiant ; il demande ensuite de la déséquiper ou d'en équiper une autre. L'interface propose l'action avec son état et ses préconditions.

**Préconditions.** Session concordante ; instance existante de type compatible avec Equipable ; propriété du joueur ; instance dans l'inventaire porté ; tenue équipable. L'état équipé est distinct de la propriété et de la localisation physique. Une seule tenue est active à la fois.

**Exécution, effet et persistance.** Le noyau valide la demande, émet des faits d'équipement/déséquipement et met à jour la projection. Le résultat est restauré après rejeu et instantané. Le comportement ne modifie pas l'affiliation réelle du personnage ; l'effet visuel est une projection cliente. Les réactions sociales ou de faction à la tenue sont hors périmètre de J3.

**Critères d'acceptation et tests associés.**

| ID | Critère vérifiable | Test associé |
| --- | --- | --- |
| INV-J3-01 | Le joueur équipe un uniforme personnel admissible par une intention acceptée ; projection moteur et tenue affichée concordent. | Scénario Gherkin `Le capitaine équipe puis déséquipe son uniforme`, `pi_j3_t01`, et `test_personal_storage.gd` vérifie l'action d'interface depuis la projection reçue. |
| INV-J3-02 | Le joueur déséquipe l'uniforme ; l'instance reste possédée et localisée dans l'inventaire porté. | Même scénario Gherkin et `pi_j3_t01`, avec identité et localisation après déséquipement. |
| INV-J3-03 | Une instance absente, rangée, non possédée ou d'un type non équipable est refusée sans changement d'état. | `pi_j3_t03` et `pi_j3_t04` vérifient autorisation, existence, propriété, localisation, capacité et état/FactLog inchangés. |
| INV-J3-04 | L'équipement est rétabli correctement après snapshot/replay/reconnexion et ne change pas l'affiliation réelle. | `personal_item_equipment_survives_server_store_reopen_and_fact_replay` et `pi_j3_t02` vérifient rejeu, tenue projetée et affiliation initiale distincte. |
| INV-J3-05 | La capacité Equipable n'est déclarée utilisable que pour une instance personnelle testée de bout en bout ; le chemin uniforme existant hors inventaire n'est pas suffisant. | Scénario Gherkin, test noyau d'intention, test de persistance serveur et test Godot de l'action d'interface. |
| INV-J3-06 | Remplacer l'uniforme équipé par un autre change la tenue en une seule transition ; aucun état observable ne laisse les deux actifs ou aucun actif après acceptation. | `pi_j3_t01` vérifie le fait unique `previous/current`, l'état courant et le rejeu ; la mutation supprimant le précédent a été tuée par ce test. |
| INV-J3-07 | Une intention d'équipement dupliquée ou obsolète est idempotente ou refusée selon son statut : même identifiant/contenu accepté ne crée pas un second effet ; identifiant réutilisé avec contenu différent est refusé ; uniforme désormais rangé, perdu ou non possédé est refusé sans mutation. | `pi_j3_t01` vérifie les statuts `Same`/`Different` ; `pi_j3_t04` couvre les préconditions obsolètes ; le chemin serveur commun de statut est couvert par `crates/server/tests/intents.rs`. |
| INV-J3-08 | Ranger un uniforme équipé est refusé ; après déséquipement accepté, le même transfert peut réussir. | `pi_j3_t01` vérifie refus sans mutation, déséquipement, puis transfert réussi. |
| INV-J3-09 | Équiper un autre uniforme remplace atomiquement le précédent et ne crée jamais deux tenues actives. | `pi_j3_t01` vérifie le fait de remplacement unique, le précédent et le courant, puis la reconstruction par rejeu. |
| INV-J3-10 | La migration de `Uniforms` vers les instances personnelles conserve tenue, possession et disponibilité à partir de l'état zéro et des faits historiques, avec une seule source canonique. | `pi_j3_t02` rejoue `character.uniform.taken` v1 et `character.outfit.changed` v1, puis vérifie instance, localisation, propriétaire, tenue et affiliation initiale. |

**Porte J3.** Les intentions équipent/déséquipent une instance du modèle personnel, leurs refus préservent l'état, et la tenue se restaure sans confondre apparence, propriété, localisation ou affiliation.

## 4. Dépendances et hors périmètre

- J1 précède J2 et J3. J2 précède J3 pour que l'équipement partage les mêmes règles de possession, de localisation et de disponibilité.
- Fait le 2026-12-19 : les uniformes passent par les mêmes demandes que tout objet (`personal_item.transfer`, `personal_item.equip`) ; les anciennes demandes propres aux uniformes sont retirées.
- La façade serveur et la projection client doivent transporter l'identité des instances et leur état sans faire confiance au client.
- Les trois jalons n'implémentent ni acquisition, vente, échange de propriété, perte, vol, destruction, dépôt au sol, conteneurs personnels, consommation, activation, usage ciblé, munition, combat par arme, ni exécution temporisée.

## 5. Arbitrages et tests de mutation reçus

- **Localisations J1/J2 :** inventaire porté et placard uniquement ; le modèle pourra accueillir d'autres localisations plus tard.
- **Instances initiales :** elles font partie de l'état zéro du monde ; les créations ultérieures par acquisition sont hors périmètre des trois jalons.
- **Uniforme équipé :** l'instance reste localisée dans l'inventaire porté ; l'équipement est un état distinct et elle demeure disponible comme objet porté.
- **Remplacement de tenue :** équiper un autre uniforme déséquipe atomiquement l'uniforme précédent.
- **Parcours de validation initial (choix 5D du formulaire d'audit) :** transfert persistant entre l'inventaire personnel et le placard de la cabine.
- **Mutation des tests (choix B du formulaire de clarification) :** exigée pour les jalons 2 et 3 ; J1 est couvert par tests unitaires et propriétés.

La conservation arithmétique des quantités lors d'opérations de pile est retirée de J1 et affectée au futur jalon Stackable. J1 ne fait que distinguer les identités de pile et représenter leurs quantités.

Les mutations sont exigées pour J2 et J3 ; J1 est couvert par tests unitaires et propriétés. Elles ciblent ces invariants dans les jalons concernés :

- unicité de localisation d'un objet ;
- vérification de la propriété et des autorisations ;
- conservation des quantités ;
- atomicité des transferts ;
- absence de modification d'état après un refus ;
- respect des préconditions d'une action ;
- cohérence entre l'état courant et l'état reconstruit par rejeu des faits.

Le compte rendu associera chaque mutation à son scénario, constatera l'échec attendu puis le retour au vert après annulation. J2 couvre la conservation des quantités ; J3 cible propriété, disponibilité, préconditions, refus et rejeu.

## 6. Statut

Le périmètre et l'architecture sont validés par JF. J1 est implémenté et conditionnellement validé. Le test serveur défaillant de J2 passe au point antérieur à J2 ; l'échec courant vient des changements du port préexistants. Point de restauration avant J3 : `37dbf99ddd94580ac30edd514f3d03ef0ad0138b` (`restore/j2-before-j3`). J3 est implémenté et soumis à validation. Deux mutations manuelles ont été tuées : garde `Equipable` (`pi_j3_t04`) et omission de l'uniforme précédent (`pi_j3_t01`). `cargo-mutants` n'est pas installé.
