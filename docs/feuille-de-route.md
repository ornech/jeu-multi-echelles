# Feuille de route — jeu de stratégie multi-échelles

Mise à jour : 2026-12-17

Phase en cours : **3 bis. Commerce** (ajoutée le 2026-12-10, phase 3 suspendue) · Porte G2 franchie le 2026-11-27 (`docs/decisions/2026-11-27-franchissement-porte-g2.md`) · Porte G1 franchie le 2026-11-25 (`docs/decisions/2026-11-25-franchissement-porte-g1.md`)

Dérogations de phase ouvertes : voir la section « Dérogations de phase ouvertes » ci-dessous.

Le projet avance en sept phases, numérotées de 0 à 6. Chacune se termine par une porte dont les critères sont des tests : on passe à la phase suivante quand la porte est franchie, pas à une date.

Les références A1 à A10 et B1 à B6 renvoient aux exigences de calcul de `docs/architecture.md`.

## Vue d'ensemble

```mermaid
flowchart LR
    P0["0. Fondations"] --> G0{{"G0"}}
    G0 --> P1["1. Noyau minimal"] --> G1{{"G1"}}
    G1 --> P2["2. Première règle sourcée"] --> G2{{"G2"}}
    G2 --> P3["3. Croyances, provenance, actions"] --> P3b["3 bis. Commerce"] --> G3{{"G3"}}
    G3 --> P4["4. Tactique et synchronisation"] --> G4{{"G4"}}
    G4 --> P5["5. Tranche verticale jouable"] --> G5{{"G5"}}
    G5 --> P6["6. Extension"]
```

## Principes

- **Les décisions impossibles à corriger plus tard d'abord.** Le noyau déterministe, le journal de faits et les invariants précèdent tout contenu de jeu.
- **Chaque phase se termine par quelque chose de démontrable** : un test qui passe, une simulation qui tourne, un scénario rejoué.
- **Les huit cas d'usage (C1, C2, C4, C5, C6, C7, C8 et C11) sont les jalons fonctionnels.** Ils deviennent jouables l'un après l'autre, d'abord sans interface. La revue du 2026-11-30 a supprimé C3, C9, C10 et C12 et réduit C5, C6 et C11 (`docs/decisions/2026-11-30-revue-des-cas-usage.md`).
- **Pas de dates tant que la vélocité n'est pas mesurée.** Le rythme réel (temps disponible, efficacité de l'agent IA) se mesure sur la phase 1 ; les estimations des phases suivantes viendront après.
- **Si une phase s'étire, on réduit son périmètre, jamais les critères de sa porte.**
- **Le jeu massif et les mécanismes de catégorie B viennent en dernier.** L'architecture leur réserve la place dès le départ.

## Écart à la méthode constaté le 2026-11-23 (audit)

Du 2026-11-22 au 2026-11-23, du travail des phases 2 et 5 a été fait avant la porte G1, alors que les étapes 5 à 15 ci-dessous sont ouvertes. Décision de JF (2026-11-23) : ce travail est **acquis mais gelé** ; on n'ajoute rien dessus avant G1. Le monde jouet de l'étape 11 le réutilise ou le remplace.

| Travail fait hors ordre | Phase de rattachement | Ce qu'il manque faute de l'étape en amont |
| --- | --- | --- |
| Mine : production de minerai brut (`crates/kernel/src/mine.rs`) | 2 | Panne saisie à la main (`break_down`), faute de hasard à compteur (étape 6) ; scénario 4 en `@wip` |
| Serveur et client du squelette (TLS, authentification, protocole) | 5 | Le temps vient de l'horloge serveur (`tick_at`), faute de boucle de ticks logiques (étape 8) ; origine du temps non persistée (dette ci-dessus) |
| Journal de bord, chargeur de monde, catalogue | 1 et 2 | Chaînage SHA-256 JI-I2 fait (2026-11-23, en-tête provisoire `UNSEEDED`, enveloppe réduite) ; pas d'instantané ni de rejeu (étape 10) |
| Décisions « mécanisme de graines » et « statuts d'organisations » (acceptées, provisoires) | 6 et sujet « Organisations » | Gel de G1 levé par étapes (2026-11-25) ; `specs/graines/graines.feature` n'est pas branché au harnais ; conflit de terme réglé le 2026-11-25 (`2026-11-25-racine-de-hasard.md`, proposée) |

**Gel** : G1 franchie le 2026-11-25. Le dégel se fait **par étapes** (réponse de JF, `docs/decisions/2026-11-25-franchissement-porte-g1.md`, section 7) : graines, préhistoire, statuts d'organisations, seconde organisation, extension du client, nouvelles règles de jeu. L'étape « extension du client » est dégelée par `2026-11-26-client-godot.md`, dans les limites de sa dérogation (C3). L'étape « préhistoire » est dégelée, sans graine, par `2026-11-28-prehistoire-sans-graines.md`. Ordre et déclencheur des autres étapes : à fixer par JF.

**Travaux du dégel du squelette** (déclencheur : étape de dégel concernée) :

- Nommage des affirmations : préfixe `claim.` et fait comparé en donnée, avec contrôles du chargeur (`docs/decisions/2026-11-24-nommage-des-affirmations.md`, proposée).
- Graines : `specs/graines/graines.feature` à terminer puis à brancher au harnais (conflit de terme réglé : `2026-11-25-racine-de-hasard.md`).
- Préhistoire et organisations (statuts, seconde organisation).

## Écart à la méthode constaté le 2026-12-03 (monde de départ)

Du 2026-12-02 au 2026-12-03, le monde de départ (`data/monde-depart/`, crate `starting_world`), le catalogue des douze classes, les PNJ et la création sans amarrage ont avancé en parallèle, hors de l'étape en cours. Constats de l'analyse du 2026-12-03 :

- `specs/noyau/chargeur-du-monde-de-depart.md` est proposée alors que la crate `starting_world` est écrite ;
- le chargeur émet des types de faits sans schéma dans `schemas/facts/` ; aucun composant hors des tests ne l'utilise ;
- les vaisseaux du monde de départ n'ont pas de classe ; les personnages ne sont pas créés ;
- `docs/decisions/2026-12-03-etat-initial-et-equipages.md` (proposée) remet en cause la création par faits pendant la mise en œuvre de l'immatriculation v2.

**Gel** : la crate `starting_world` et ses scénarios (`monde_de_depart.feature` et `affectation_initiale_pnj.feature`, remplacés le 2026-12-03 par `genese_du_monde.feature`, validé par JF le 2026-12-03 ; `creation_sans_amarrage.feature` est retiré le 2026-12-03 par `docs/decisions/2026-12-03-attente-et-docks.md`) étaient **acquis mais gelés** jusqu'à la validation de la spécification de la genèse ; gel levé le 2026-12-03 par cette validation. Les deux scénarios restent `@wip` et seront réécrits sur les garanties GE-T01 à GE-T09.

Choix de JF du 2026-12-03 : état zéro du monde importé sans fait de création, import par `crates/world`, équipages seuls individualisés au premier palier, monde de départ remplaçant progressivement le monde de référence, préhistoire par graines seulement quand la création du monde fonctionne (`docs/decisions/2026-12-03-etat-zero-du-monde.md`, acceptée, points 7 et 8 confirmés le 2026-12-03) ; mise en place des quatre garde-fous de l'étape 6.

Plan de remise en cohérence, dans l'ordre :

1. Stabiliser : vérification au vert, fichiers liés indexés ensemble, commits séparés (fait le 2026-12-03).
2. Trancher : acceptation des décisions proposées dont dépend le travail (état initial et équipages, population et attitudes, statuts et propriété, grands vaisseaux) ; place du monde de départ dans la phase 3.
3. Spécifier, du haut vers le bas (`specs/noyau/genese-du-monde-de-depart.md` validée par JF le 2026-12-03 ; création sans amarrage abandonnée et conflits d'amarrage réglés par `docs/decisions/2026-12-03-attente-et-docks.md` ; lieux, équipages et classes fixés par `docs/decisions/2026-12-03-lieux-et-classes-du-depart.md` ; scénarios `genese_du_monde.feature` validés par JF le 2026-12-03 ; serveur sur le monde de départ spécifié, scénarios validés et codé le 2026-12-03 (`specs/noyau/serveur-sur-le-monde-de-depart.md`, `comptes_du_monde_de_depart.feature`) ; migration réduite au ravitaillement Kourou ↔ Tycho à la demande de JF du 2026-12-04, spécifiée, scénarios validés et codée le 2026-12-04 (`specs/noyau/ravitaillement-du-monde-de-depart.md`, `ravitaillement_du_monde_de_depart.feature`) ; les autres stations et services du monde de référence restent hors du monde de départ) : naissance du monde (état initial, conservation, rejeu à l'identique), chargeur révisé, PNJ (section 5), sort de la création sans amarrage, migration du monde de référence ; scénarios en dernier.
4. Données : le monde de départ cite les classes et préréglages du catalogue ; contrôles croisés dans le chargeur.
5. Code, par incréments vérifiés : lieux et organisations, vaisseaux avec classe et équipage, personnages ; mesure du volume au premier raccordement (faits du 2026-12-03 au 2026-12-04 ; mesure du 2026-12-04, en release, test `ge_t02` de `crates/world/tests/zero_state.rs` : genèse complète, de la lecture des fichiers au point de contrôle du tick 0, en 0,55 s, pic mémoire du processus 177 Mo, pour 50 établissements, 2 351 organisations, 2 391 vaisseaux et 25 000 personnages).

**Remise en cohérence terminée le 2026-12-04** (vérification complète au vert ; RM-T02 et RM-T03 sont couverts par l'exemple « le cargo de Kourou », que le compteur d'exigences ne voit pas sous l'intitulé « RM-T01 à RM-T04 »). L'étape suivante est ouverte.
6. Garde-fous : vérification complète avec récapitulatif, types de faits émis pourvus d'un schéma, aucun fichier indexé ne cite un fichier non suivi, crate rattachée à une spécification validée (faits le 2026-12-03 : `tools/verifier.sh`, `crates/world/tests/fact_schemas.rs`, `tools/garde_fichiers_suivis.py`, `tools/check_docs.py`).

## Étape suivante : le monde vivant, vu par le joueur (JF, 2026-12-03)

Ouverte le 2026-12-04, la remise en cohérence du monde de départ étant terminée. Objectif démontrable : un joueur à quai voit un autre vaisseau quitter le dock, sans rien demander. Constat du 2026-12-03 : le serveur n'appelle jamais `Kernel::advance_to`, le joueur ne peut consulter que sa position, son journal de bord et son propre vaisseau, et le protocole ne connaît que la requête suivie de sa réponse. Ces briques sont aussi le socle de toute bulle (phase 4) : avance du monde par le serveur et envoi sans requête.

Briques, une spécification chacune, dans l'ordre :

1. **Avance du monde par le serveur** (`specs/noyau/avance-du-monde.md`, validée par JF le 2026-12-04 ; code fait le 2026-12-04, AV-T01 à T08) : une tâche appelle `advance_to` à chaque tick de région, et toute intention est précédée d'un `advance_to` à son tick, sous le verrou unique du monde. Garantie à tester : avancer d'un seul saut jusqu'au tick T ou par sauts quelconques donne les mêmes faits. Rattrapage d'un long retard par tranches, sans bloquer les sessions. Le redémarrage exige l'origine du temps du monde persistée (sujet « Origine du temps du monde », ci-dessous).
2. **Perception** (à la demande de JF du 2026-12-04, `docs/decisions/2026-12-04-perception-par-la-capitainerie.md`, proposée : seul l'écran de trafic de la capitainerie montre le trafic ; précédée de trois modules, une spécification chacun, dans l'ordre : transpondeur coupé et rallumé par l'équipage, plans intérieurs des stations avec leur capitainerie, déplacement d'un personnage dans une station ; l'objectif démontrable devient « un joueur dans la capitainerie voit un vaisseau quitter le dock ») : fonction déterministe du noyau qui, d'un fait et de l'état à son tick, dit ce qu'un personnage en perçoit. L'observation n'est pas le fait : ni identifiant de fait, ni champ que la règle de perception n'expose. Garanties à tester : un personnage absent ne reçoit rien ; aucune observation ne porte un champ non autorisé ; le rejeu redonne les mêmes observations. Ouvre le sujet « Occupants d'un lieu » (ci-dessous).
3. **Vue du dock** : requête « vaisseaux amarrés à mon lieu », calculée sur l'état, filtrée par la même règle de perception, avec son schéma de vue.
4. **Envoi par le serveur** : état complet puis changements numérotés sans trou. La vue indique la position de l'historique qu'elle couvre ; un trou, une reconnexion ou un historique supprimé font redemander l'état complet ; un doublon est ignoré. La tâche du monde n'attend jamais un client : file bornée par session, flux coupé et rechargement demandé en cas de débordement.
Pour reprendre le `/goal` de JF du 2026-12-03 (radar MFD du cockpit), ordre fixé le 2026-12-04 (`docs/decisions/2026-12-04-radar-de-bord.md`, proposée) : présence et déplacement d'un personnage dans les pièces de son vaisseau (`specs/noyau/presence-a-bord.md`, validée par JF le 2026-12-04 ; code fait, PA-T01 à PA-T10) ; radar de bord (perception des voisins à 30 000 km, vue depuis la passerelle) et envoi au client (`specs/noyau/radar-de-bord.md`, validée par JF le 2026-12-04 ; code fait, RD-T01 à RD-T08) ; radar MFD dans le client (`specs/noyau/radar-mfd.md`, validée par JF le 2026-12-04 ; code fait, RF-T01 à RF-T09) ; vue rapprochée par modèle 3D, reportée par JF (RM3). Puis, à la demande de JF du 2026-12-04, quatre briques dans l'ordre : bord du vaisseau (`specs/noyau/bord-du-vaisseau.md`, validée par JF le 2026-12-04 ; code fait, BV-T01 à BV-T10 : vue de dessus de `tools/deck` dès la connexion, écrans de la passerelle ; vue à sprites supprimée et `specs/noyau/interieur-du-vaisseau.md` retirée sur ordre de JF), électricité, soute, salle des machines. Le 2026-12-04, à la demande de JF, avant l'électricité : vie de l'équipage (`docs/decisions/2026-12-05-vie-de-l-equipage.md`, proposée), en quatre modules dans l'ordre : routine (`specs/noyau/routine-de-l-equipage.md` ; code fait le 2026-12-05, RU-T01 à RU-T12), ordres (`specs/noyau/ordres-a-l-equipage.md` ; code fait le 2026-12-05, OQ-T01 à OQ-T10), paroles (`specs/noyau/paroles-de-l-equipage.md`), marche dans le client (`specs/noyau/marche-de-l-equipage.md`) ; spécifications validées par JF le 2026-12-05. L'écran de trafic de la capitainerie, le transpondeur, les plans des stations et la vue du dock viennent ensuite.

5. **Affichage dans le client Godot** : état complet puis changements appliqués sans déduction ; animation du départ propre au client. Test par rejeu d'une suite de messages enregistrée (doublons, trou puis rechargement, reconnexion).

Test de bout en bout : avec une horloge factice, un vaisseau du service de ravitaillement part au tick prévu ; le personnage à quai reçoit une seule observation ; un personnage ailleurs ne reçoit rien.

Après cette étape (`docs/decisions/2026-12-03-bases-au-sol-points-ouverts.md`, proposée) : base en latitude et longitude et positions en 3D, évitement des astres, orbite, descente et montée par navettes, affichage de ces phases ; une spécification chacun.

Réponses de JF du 2026-12-03 aux questions des briques 1 et 2 (`docs/decisions/2026-12-03-perception-et-radar.md`, acceptée) : le temps du monde s'arrête avec le serveur ; un départ est perçu au dock et par écran ou radar de trafic ; un vaisseau à transpondeur actif apparaît comme un plot avec classe et immatriculation, sinon comme un plot seul ; les observations sont envoyées sur le moment, non conservées. Brique 5, à la demande de JF du 2026-12-03 : radar MFD 2D du cockpit (plots, vecteurs vitesse, étiquettes, interpolation sans saut de plus de 10 m, moins de 16 ms par image avec 20 voisins et plus) et vue rapprochée par modèle 3D de chaque classe, vérifié à ±5 % des dimensions du catalogue.

## Changement de paradigme accepté (JF, 2026-12-09)

Le monde est simulé à l'échelle macroscopique : état T0 et boucles de rétroaction, observatoire comme instrument principal (`docs/decisions/2026-12-09-paradigme-macroscopique.md`, acceptée). Première boucle : industrie → économie → commerce → transport → industrie. Chaîne des contrats autonomes rétablie le 2026-12-09 (publication, acceptation, transport, livraison) ; les contrats en attente reflètent le manque de transporteurs à quai du monde de départ. Reproductibilité de la boucle garantie par `crates/server/tests/economic_loop.rs`.

## Phase 3 bis — Commerce (JF, 2026-12-10)

Ajoutée par JF (`docs/decisions/2026-12-10-jalon-commerce.md`, A1). La phase 3 (cohortes, départ pour privation) est suspendue dans l'état décrit ci-dessous.

- **Objectif** : le parcours commercial du référentiel « Jalon Commerce » : comptoir, terminal, contrats fractionnables, conteneurs, manutention, livraison, Datapad.
- **Ordre** : socle monétaire (paiement conservatif, compte unique), puis B3, B1 et B2, B4, B5, B7, B6 et B8, puis B9 (état local du client, `docs/decisions/2026-12-12-bloc-b9-etat-local-du-client.md`, proposée) ; une spécification validée par bloc avant son code.
- **Porte** : les scénarios hors `@wip` des neuf blocs passent, avec la loi de conservation de la monnaie et les tests de reproductibilité.

## Étape en cours

- Phase : 3 bis, Commerce (phase 3 suspendue ; G2 franchie le 2026-11-27)
- Étape : cohortes (`specs/noyau/cohortes.md`) puis départ pour privation (`specs/regles/depart-pour-privation.md`) : spécifications validées par JF le 2026-11-27 ; code des cohortes fait le 2026-11-27 (CH-T01 à T08, scénarios CH-S1 à S4, marqués validés par JF) ; code du départ pour privation fait le 2026-11-27 (DP-T01 à T05, scénarios DP-S1 à S5, marqués validés par JF) ; démographie (`specs/regles/demographie.md`) : spécification et scénarios validés par JF, code fait le 2026-11-27 (DM-T01 à T09, scénarios DM-S1 à S4, marqués validés par JF) ; modules suivants, dans l'ordre (choix de JF du 2026-11-27) : état courant en mémoire (`specs/noyau/etat-en-memoire.md`, validée par JF ; code fait le 2026-11-27, EM-T01 à T10 ; corrections du §3.4 à confirmer par JF), suppression des anciens faits (`specs/noyau/suppression-des-faits.md`, validée par JF ; `docs/decisions/2026-11-27-faits-conserves-et-acces-du-joueur.md`, acceptée ; code fait le 2026-11-28, SF-T01 à T13), séries des règles, ajoutées à la demande de JF (`specs/noyau/series-des-regles.md`, validée par JF ; `docs/decisions/2026-11-28-series-des-regles.md`, acceptée ; code fait le 2026-11-28, SE-T01 à T12 ; refus d'une règle réclamant un passé détruit et résumé des suppressions ajoutés le même jour à la demande de JF, SE-T13 et SF-T14, `docs/decisions/2026-11-28-passe-detruit.md`, acceptée), puis positions orbitales (`specs/noyau/positions-orbitales.md`, validée par JF le 2026-11-28 ; code fait le 2026-11-28, PO-T01 à T13, scénarios PO-S1 à S5, marqués validés par JF), puis calibrage du cargo témoin (`specs/noyau/calibrage-du-cargo-temoin.md`, valeurs choisies par JF le 2026-11-28, au catalogue depuis la cargaison), puis transport de marchandises par vaisseaux (`docs/decisions/2026-11-28-choix-du-transport.md`, acceptée) : propriétés des modules et cargaison (`specs/noyau/cargaison.md`, validée par JF le 2026-11-28 ; code fait le 2026-11-28, CG-T01 à T12, scénarios CG-S1 à S4, marqués validés par JF), crédits et achats entre stations (`specs/noyau/credits-et-achats.md`, validée par JF le 2026-11-28 ; `docs/decisions/2026-11-28-achats-en-credits.md`, acceptée ; code fait le 2026-11-28, CA-T01 à T12, scénarios CA-S1 à S4, marqués validés par JF), vol et carburant (`specs/noyau/vol-et-carburant.md`, validée par JF le 2026-11-28 ; `docs/decisions/2026-11-28-vol-carburant-et-panne.md` et `docs/decisions/2026-11-28-arrivee-et-amarrage.md`, acceptées ; code fait le 2026-11-28, FL-T01 à T15, scénarios FL-S1 à S6, marqués validés par JF), service de ravitaillement et seconde station, puis navigation avec rendez-vous et secours payant (ordre issu des choix de JF du 2026-11-28, `docs/decisions/2026-11-28-cadrage-du-transport.md`, acceptée), préalable à l'application du minimum vital (`docs/decisions/2026-11-27-minimum-vital-des-stations.md`, proposée) ; le contrôle de station et la machine à états d'approche (`docs/decisions/2026-11-28-approche-et-controle-de-station.md`, proposée) viendront après la navigation, dans leur propre spécification. Carte, lot 2 (`specs/noyau/carte-stations-et-vaisseaux.md`, validée par JF le 2026-11-28) : stations et vaisseaux à quai affichés, code fait le 2026-11-28 (CSV-T01 à T05) ; ensuite, à la demande de JF du 2026-11-28 et avant le service de ravitaillement : vaisseaux en mouvement et suivi des événements. Demandé aussi par JF le 2026-11-28, avec cette étape : tailles réelles des astres, des vaisseaux (et des stations) sur la carte, le marqueur de taille constante restant tant que la taille réelle à l'écran est plus petite que lui ; dimensions des vaisseaux et des stations à décider par JF (aucune donnée ne les définit), décidées le 2026-11-30 (300 m pour le relais, par archétype de lieu ; celles des vaisseaux sont déjà au catalogue) et faites le même jour (`specs/noyau/carte-tailles-reelles.md`, validée par Claude sur délégation de JF ; TR-T01 à T10). Préhistoire (`docs/decisions/2026-11-28-prehistoire-sans-graines.md`, acceptée), avant le service de ravitaillement : brique 1, histoire du monde et carte (`specs/noyau/prehistoire-histoire-et-carte.md`, validée par JF le 2026-11-28 ; code fait le 2026-11-28, PH-T01 à T14) ; à la demande de JF, tableau de bord d'une station et d'un vaisseau (`specs/noyau/carte-tableau-de-bord.md`, validée par JF le 2026-11-28 ; code fait le 2026-11-28, TB-T01 à T09) ; brique 2, une colonie agricole sur Mars à la place du Comptoir de Stickney, la Navette et le service de ravitaillement (`docs/decisions/2026-11-28-colonie-agricole-et-metaux.md`, acceptée ; `specs/noyau/colonie-et-navette.md`, `specs/noyau/service-de-ravitaillement.md`, `specs/regles/depart-de-ravitaillement.md` et `specs/regles/quantite-d-un-caisson.md`, validées par JF le 2026-11-28 ; code fait le 2026-11-28, CN-T01 à T06, scénarios RS-S1 à S6, marqués validés par JF), puis, menées ensemble à la demande de JF du 2026-11-28, la trajectoire à bascule libre (`specs/noyau/trajectoire-a-bascule-libre.md`, validée par JF le 2026-11-28 ; `docs/decisions/2026-11-28-trajectoire-a-bascule-libre.md`, acceptée ; code fait le 2026-11-29, BL-T01 à T07) et les vaisseaux en mouvement sur la carte (`specs/noyau/carte-vaisseaux-en-mouvement.md`, validée par JF le 2026-11-28 ; code fait le 2026-11-29, VM-T01 à T11) ; les tailles réelles des vaisseaux et des stations, reportées à plus tard le 2026-11-28, sont faites le 2026-11-30 (`specs/noyau/carte-tailles-reelles.md`). Le secours, élargi à tout appel de détresse (`docs/decisions/2026-11-29-appels-de-detresse.md`, acceptée), se fait en trois modules : appels de détresse (`specs/noyau/appels-de-detresse.md`, validée par Claude sur délégation de JF le 2026-11-29 ; code fait le 2026-11-29, DS-T01 à T10, scénarios DS-S1 à S3, marqués validés par JF), puis coupure de propulsion et rendez-vous (`specs/noyau/rendez-vous.md`, validée par Claude sur délégation de JF le 2026-11-29 ; `docs/decisions/2026-11-29-secours-payant.md`, acceptée ; code fait le 2026-11-29, RV-T01 à T08, scénarios RV-S1 à S3, marqués validés par JF), puis secours payant (`docs/decisions/2026-11-29-deroulement-du-secours.md`, acceptée), lui-même en trois modules : reprise de vol, transfert de carburant et remorquage (`specs/noyau/reprise-et-remorquage.md`, validée par Claude sur délégation de JF le 2026-11-29 ; code fait le 2026-11-29, RT-T01 à T07, scénarios RT-S1 à S3, marqués validés par JF), puis comptes des propriétaires et dettes (`specs/noyau/comptes-des-proprietaires.md`, validée par Claude sur délégation de JF le 2026-11-29 ; code fait le 2026-11-29, PD-T01 à T07, scénarios PD-S1 et S2, marqués validés par JF), puis service de dépannage (`specs/noyau/service-de-depannage.md`, validée par Claude sur délégation de JF le 2026-11-29 ; code fait le 2026-11-29, DE-T01 à T11, scénarios DE-S1 à S5, marqués validés par JF) ; classes, préréglages et emplacements (`specs/noyau/classes-et-prereglages.md`, validée par JF le 2026-11-29 ; `docs/decisions/2026-11-29-module-et-systeme-embarque.md` et `docs/decisions/2026-11-29-prereglages-et-emplacements.md`, acceptées ; code fait le 2026-11-29, CP-T01 à T12, scénarios PR-S1 à S4, marqués validés par JF). Le tableau ci-dessous donne l'état des étapes de la phase 1 et de l'outillage ; points restés ouverts : `docs/decisions/2026-11-27-franchissement-porte-g2.md`, section 6. Le 2026-11-30, à la demande de JF, le plan de dessus remplace la fiche à l'écran du vaisseau (`docs/decisions/2026-11-30-plan-du-vaisseau-a-l-ecran.md`) : la révision de `specs/noyau/vue-du-vaisseau.md` (champs `screens` et `plan`), celle de `specs/noyau/classes-et-prereglages.md` (plan de la classe) et `specs/noyau/interieur-du-vaisseau.md` sont écrites, à valider par JF. Le 2026-11-30 aussi, à la demande de JF, rotation et textures des astres sur la carte (`docs/decisions/2026-11-30-bases-au-sol-3d-et-textures.md`, acceptée ; `specs/noyau/carte-textures.md`, validée par JF ; code fait le même jour, TX-T01 à T11), les cartes réelles se limitant d'abord aux huit planètes ; les bases au sol et les positions du noyau en 3D auront leurs spécifications.

### Points à contrôler

Limites connues et acceptées, à vérifier jusqu'à leur règlement.

| Point | Quand contrôler | Réglé par |
| --- | --- | --- |
| Une règle dynamique peut écrire une valeur de série dans un fait qu'une règle de décision d'acteur lit : l'interdiction faite aux acteurs de lire une série (SE-I8) est alors contournée (JF, 2026-11-28 ; `docs/decisions/2026-11-28-series-des-regles.md`, section 3). Aucune règle de `regles/` ne déclare de série à cette date | à chaque règle qui déclare une série ; à la spécification de ce qu'un acteur peut savoir (phase 3) | le modèle des connaissances, à spécifier |
| Fréquence du passé détruit : une règle a-t-elle réclamé des faits que la conservation avait pu supprimer ? (JF, 2026-11-28 ; `docs/decisions/2026-11-28-passe-detruit.md`, acceptée). Aucun cas à cette date | à chaque refus `serie_passe_detruit` et à chaque règle qui déclare une série | une stratégie, à définir au premier cas réel |
| Matière de la réserve de l'astéroïde : aucune donnée ne la définit ; les scénarios de la mine disent « minerai brut », la source du rendement parle de régolithe ; l'astéroïde n'est lié à aucun corps des données astronomiques (relevé par JF, 2026-11-28) | quand la mine rejoint l'économie : avant que son stock soit transporté ou vendu | un bien déclaré en données, à choisir par JF |

### De la décision au code

| Ordre | Étape | Fichier | État |
| --- | --- | --- | --- |
| 1 | Méthode juste à temps | docs/decisions/2026-11-22-methode-juste-a-temps.md |  |
| 2 | Langage du noyau | docs/decisions/2026-11-21-langage-du-noyau.md |  |
| 3 | Conventions Rust | docs/decisions/2026-11-21-conventions-rust.md |  |
| 4 | Noyau no_std | docs/decisions/2026-11-21-noyau-no-std.md |  |
| 5 | Hasard à compteur : plan de code validé par JF (tests reportés au monde jouet : HC-T09) | - | fait 2026-11-23 (plan validé par JF) |
| 6 | Hasard à compteur : code, tests, puis correction de la spécification | specs/noyau/hasard-a-compteur.md | code fait 2026-11-23 (3c4c2ab) ; HC-T03, T05, T06, T10 testés le 2026-11-23 (seuils à confirmer par JF, Q3) ; restent HC-T15 (TestU01, outil externe à choisir) ; spécification corrigée le 2026-11-24 (colonne État, rapports ouverts) |
| 7 | Temps logique et ticks : plan de code validé par JF (tests reportés au monde jouet : TL-T09) | - | fait 2026-11-23 (plan validé par JF ; régimes temporels, lookahead et `region.checkpointed` reportés) |
| 8 | Temps logique et ticks : code, tests, puis correction de la spécification | specs/noyau/temps-logique-et-ticks.md | code fait 2026-11-23 (horloges, conversion k, serveur raccordé) ; restent TL-T02 (aucune horloge dans le noyau : garanti par construction), TL-T03a/b et TL-I2 en code (Q10), TL-T04 à T08 et T12 (régimes, lookahead, Q4/Q8), TL-T09 (monde jouet) ; régimes (TL-T04, T12) et TL-T09 faits depuis ; spécification corrigée et découpée le 2026-11-24 (2 100 mots environ ; l'identifiant de bulle est dans `specs/noyau/identifiant-de-bulle.md`) ; restent TL-T07, T08 et l'attribution des bulles (Q10, à valider par JF) |
| 9 | FactLog et instantanés : plan de code validé par JF (tests reportés au monde jouet : JI-T04) | - | chaîne d'empreintes faite 2026-11-23 (JSON canonique, SHA-256, JI-T01, T02, T03 partiel, T14, plafond d'ordre à 8 chiffres) |
| 10 | FactLog et instantanés : code, tests, puis correction de la spécification | specs/noyau/journal-et-instantanes.md | code fait 2026-11-23 : instantanés, rejeu, `region.checkpointed`, FactLog générique ; JI-T04 testé sur le monde jouet (une racine de hasard à ce stade) ; spécification corrigée le 2026-11-24 (colonne État, rapports ouverts : JI-T08 à T10, T12, T13, T19) |
| 11 | Monde jouet minimal de bout en bout : spécification (3 000 mots au plus) puis code ; reçoit HC-T09, TL-T09, JI-T04, CO-T13 | `specs/noyau/monde-jouet.md` | spécification validée (2026-11-23) ; crate provisoire `crates/toy-world` fait (lot 3) : HC-T09, TL-T09, JI-T04, CO-T13 testés ; garde `tools/garde_monde_jouet.sh` branchée dans `verifier.sh` (lot 4, fait) ; report sur 20 racines de hasard vérifié (lot 5, fait) ; confirmations de JF du 2026-11-23 (nom du crate, schémas `toy.*`) ; étape terminée |
| 12 | Conservation : plan, code et tests, avant l'étape 15 (critère G1, CO-T11 ; test reporté au monde jouet : CO-T13) | specs/noyau/conservation.md | code fait 2026-11-23 (`Ledger`, motifs, unités) ; CO-T12 et CO-T13 testés sur le monde jouet ; CO-T17 confirmé par JF le 2026-11-23 ; périmètre G1 : CO-I1, I2, I6, I7. Report à la phase 3 (porte G3), confirmé par JF le 2026-11-23 : CO-I3 à I5, I8 à I10, CO-T02 à T06, T09, T14 à T16, T19, T20 (provenance, obligations, affichage décimal), faute de règle économique définie ; voir `specs/noyau/conservation.md`, section 10 |
| 13 | Entités (identifiants) : spécifiées au moment où le monde jouet les exige | specs/noyau/entites.md | spécification découpée le 2026-11-23 (2 612 mots, `entites.md` : identifiants, blocs, cycle de vie, échéances) ; propriété et transferts dans `entites-propriete.md` (gelé jusqu'à G1) ; Q6 (faits de création et de disparition) et Q10 (glossaire) validées par JF le 2026-11-23, termes ajoutés au glossaire ; `entites.md` et plan de code validés par JF le 2026-11-23 ; lot 1 (allocation des identifiants : EN-T01, T03 à T06, T27, T29, T31) fait  ; lot 2 (cycle de vie, pierres tombales, maximum par région : EN-T02, T07, T22, indicateur T28) fait  ; lot 3 (tables de composants, échéances, ensemble actif : EN-T08, T15 à T19, T22, T24) fait ; lot 4 (faits `entity.created`, `entity.destroyed`, `region.id_block_assigned`, schémas, `EntityState`, instantané : EN-T09, T10, T20, T21, T23, T25, T30) fait ; lot 5 (clôture, 2026-11-23) : chaque exigence EN-T a son test, sauf EN-T28 (coût mémoire réel des pierres tombales, mesuré au banc G1, étape 15 ; indicateur de taille testé) ; étape terminée sauf points ouverts : lien entre `ReasonId` et l'identifiant textuel du registre (EN-I10), `components` des faits de création non lus par l'état, purge des tables de composants externes à la disparition |
| 14 | Structure du dépôt : spécifiée au moment où le code l'exige | specs/noyau/structure-du-depot.md, specs/noyau/outillage-du-depot.md | découpée le 2026-11-23 (1 920 et 2 137 mots), sans changement d'exigence ; outillage validé par JF le 2026-11-25 (chaîne 1.100.0, cible `thumbv7em-none-eabi`, Linux seul : SD-T08 reporté) ; plan de code validé le 2026-11-25 ; lots 1 à 6 sur 6 faits (cible SD-T17 déclarée dans la chaîne d'outils et la CI) (le dépôt était déjà conforme à `cargo fmt` : pas de commit de mise en forme) (chaîne exacte, CI alignée, SD-T07, lints du workspace, SD-T01, T06, T12, débordements contrôlés SD-T03, T04, produit u128 SD-T02, format SD-T12 négatif ; test d'allocations CD-T07 déplacé dans `g1_bench`, qui garde `unsafe` par exception documentée ; la cible `thumbv7em-none-eabi` est ajoutée au lot 6) |
| 15 | Banc d'essai G1, puis porte G1 | specs/noyau/banc-g1.md | spécification, `.feature` et plan de code validés par JF le 2026-11-23 ; crate `g1_bench` codée (règles 1 à 5, 14 scénarios, mutations vérifiées) ; contrôles de dépôt BG-T01a à d (`tools/garde_banc.sh`, sur le lot à commiter) et BG-T02 dans `tools/verifier.sh` ; état du dépôt consigné par le rapport (BG-I6, BG-T13) ; chargement ancré (M4) et vérification du préfixe par région (M11) mesurés ; rapport produit sur arbre propre (commit `ba1b47e`, exécution du 2026-11-23 : `docs/rapport-banc-g1-2026-11-23.md`, mesures d'application refaites) ; reste : JF fixe les cibles de la porte G1 (BG-I5 : le banc ne conclut pas), précision de la cible « rejeu depuis instantané d'un mois » ; garanties de durée et de portabilité (conservation de 10 ans sur 20 racines de hasard bloquante, empreinte de référence figée, CI Rust) : spécification `specs/noyau/garanties-de-duree-g1.md` validée par JF le 2026-11-24, tests écrits et verts (conservation de 10 ans sur 20 graines lancée par `tools/verifier.sh`, empreintes de référence figées, flux de travail `.github/workflows/rust.yml`) ; flux de travail exécuté sur GitHub le 2026-11-24 (révision `b75d716`) : vert en debug et en release, empreintes de référence retrouvées (GD-I3 et GD-I4 constatés) ; l'ARM est reporté ; **terminée : porte G1 franchie le 2026-11-25** (`docs/decisions/2026-11-25-franchissement-porte-g1.md`) ; rejeu d'un mois jugé sur estimation (35 à 60 s), mesure réelle reportée à la persistance |
| 16 | En parallèle : prototype papier de la boucle de jeu et des objectifs du joueur (docs/prototype-papier.md), avant tout nouveau détail sur le robot | docs/prototype-papier.md | rédigé, proposé le 2026-11-25 (`docs/prototype-papier.md`, annexe `docs/prototype-papier-cartes.md`) ; décisions proposées associées : `docs/decisions/2026-11-25-point-de-depart-capitaine.md`, `docs/decisions/2026-11-25-acceleration-des-vaisseaux.md` |

### Sujets planifiés (décidés par JF le 2026-11-22, non spécifiés)

Chaque sujet ne s'ouvre que quand son déclencheur est atteint ; aucune spécification ni aucun code avant. Les choix déjà pris restent dans leurs décisions et ne sont pas répétés ici.

| Sujet | À traiter | Reste à décider | Décision liée |
| --- | --- | --- | --- |
| Frontière client | Avant les règles de lecture du journal (règles 4 à 6 de `journal_de_bord.feature`) | Le client n'envoie que des intentions et des requêtes, ne reçoit que la perception de son personnage et traduit lui-même les identifiants de message : à inscrire comme règles vérifiables | `2026-11-20-frontiere-client.md` (principe, A15) |
| Technologie du client | Phase 5 (2D ou 3D, place éventuelle du noyau embarqué) ; moteur décidé : Godot, GDScript | 2D en couches ou 3D orthographique ; place éventuelle du noyau embarqué ; pour l'intérieur d'un vaisseau, vue de dessus selon le prototype Godot, pièces rondes permises et circulation adaptée (`2026-12-02-prototype-visuel-godot.md`) | `2026-11-26-client-godot.md` |
| Persistance | Quand la tranche verticale doit survivre à un redémarrage du serveur | Stockage du journal de faits, instantanés, vues de lecture | `2026-11-20-format-des-faits.md` ; persistance minimale : déclencheur avancé par `2026-11-26-carte-3d-et-priorites.md` |
| Origine du temps du monde (dette) | Réglée par PR1 (`docs/decisions/2026-12-03-perception-et-radar.md`) et `specs/noyau/avance-du-monde.md`, section 3.5 : aucune origine à persister ; reste Q1 de cette spécification, à la persistance du FactLog du monde de départ | L'horloge monotone du serveur repart à 0 à chaque redémarrage, donc le tick aussi : il faudra une origine du temps du monde persistée (JF, 2026-11-22) | `specs/noyau/temps-logique-et-ticks.md` |
| Organisations | Phase de conception dédiée, avant tout code touchant une seconde organisation | (a) modèle minimal : équipage, statuts, désignation, avec les règles de `succession.feature` ; (b) peuplement initial du monde : générateur, données sourcées ; (c) dynamique : modèles de décision par type, niveau de détail selon la présence des joueurs | `2026-11-20-gouvernance-statuts.md`, `2026-11-20-postes-competences-organisations.md` |
| Vue MCD cargaison | Première règle de commerce ou manifeste, selon ce qui vient en premier ; à ouvrir avec le transport (caissons standardisés choisis le 2026-11-28) | Vue du MCD pour la cargaison : soute, espaces cargo disponibles, caissons, volume transportable. Méthode : série de questions fermées à JF, comme pour le MCD de la tranche verticale. Tant qu'elle n'est pas faite, la catégorie d'entrée `cargo` ne liste aucun type affirmable (`value.transferred` est un transfert d'argent, pas un mouvement de cargaison) | `docs/decisions/` : décision sur les catégories d'entrée du journal (à lier lors de l'ouverture du sujet) |
| Détail d'un lieu | Après le squelette, au premier besoin du client au-delà du nom | Une requête unique « détail du lieu » : type, établissement, quartier, lieu englobant, état du lieu-vaisseau | `specs/noyau/squelette-protocole.md` §6 des vues |
| Occupants d'un lieu | Après une règle de perception sourcée ; ouvert par la brique 2 de l'étape suivante (« Le monde vivant, vu par le joueur ») | Qui voit qui dans un lieu ; aucun occupant n'est exposé avant | `2026-11-20-frontiere-client.md` (A15) |
| Client du squelette : erreurs de connexion (dette) | Au vrai client (phase 5) | Erreurs de connexion traduites, sans texte brut de rustls (ex. « invalid peer certificate: UnknownIssuer ») ; le détail technique seulement avec `--verbose` (JF, 2026-11-22) | `specs/noyau/client-commandes.md` |
| Client du squelette : aide et arguments (dette) | Au vrai client (phase 5) | Aide et erreurs d'arguments traduites, sans texte anglais de clap (JF, 2026-11-22) | `specs/noyau/client-commandes.md` |
| Client du squelette : dossier par défaut (dette) | Au vrai client (phase 5) | Dossier par défaut pour la clé et le certificat (0700 pour le dossier, 0600 pour les fichiers) (JF, 2026-11-22) | `specs/noyau/squelette-protocole.md` §8 |
| Paramètre `base` | À l'ouverture du sujet | Question ouverte : `base` (départ et arrivée) devient-il une entité lieu ? | `specs/noyau/catalogue-du-monde.md` |
| Positions orbitales et navigation (JF, 2026-11-27) | Au premier besoin d'une position par le moteur, et au plus tard avec le module de navigation ; déclencheur atteint le 2026-11-28 : durée des trajets du transport | (a) calcul déterministe des positions ; (b) format des orbites transmises au noyau par des faits de définition ; (c) portée des objets mobiles, modèle de propagation, densité des rencontres, transfert entre régions, éphémérides (questions du cas C12 supprimé, texte dans l'historique Git) | `2026-11-27-positions-au-temps-zero.md` |
| Application par la force : à contrôler (JF, 2026-11-27) | À la première règle d'interdiction, de contrebande, de douane perçue ou de patrouille, et au plus tard avec C7 (porte G3) | Règle à contrôler : un décret ne bloque rien à lui seul ; seule une force présente arrête des marchandises, au risque de ceux qui tentent de passer ; chacun décide selon ce qu'il croit de cette force. Restent à préciser : ce qui compte comme force, l'effet d'un texte sans force (obéissance volontaire, bluff), repérage et issue d'une tentative, remplacement de la part contournée fixe (DD-M3) | aucune : pas encore décidée |
| Démographie : sources (JF, 2026-11-27) | Avant de compter la règle pour une porte | Lire les textes de `sobotka2011recession` et `preston2001demography`, relever les pages, confirmer le rattrapage après la crise ; la règle reste SOURCE À VÉRIFIER jusque-là (`specs/regles/demographie.md`) ; surmortalité à zéro jusqu'à la règle d'émeute | `2026-11-27-demographie-remplace-la-migration.md` |
| Remigration (JF, 2026-11-27) | Avec les décisions des organisations | L'organisation dirigeante fait venir massivement des habitants pour remettre une station en route ; restent à préciser : qui décide, à quel coût, d'où viennent les arrivants | `2026-11-27-demographie-remplace-la-migration.md` |
| Conduite générale d'une station (JF, 2026-11-28) | Quand les productions fixes ne suffisent plus : surplus ou pénurie durables observés sur les courbes, ou troisième lieu | Garder sa réserve, produire pour son besoin et les commandes payables, compter les commandes et le coût de production dans le prix, affecter la capacité au bien le plus rentable, avoir des recettes : coût de production, commandes, règle de production, recettes, connaissances des prix distants | aucune : pas encore décidée |
| Troisième lieu : Comptoir de Stickney (JF, 2026-11-28) | Quand un porteur doit servir plus de deux lieux | Rôle de la station sur Phobos, qui ne cultive rien ; choix d'une route par le porteur | `2026-11-28-colonie-agricole-et-metaux.md` |
| Revue des cas d'usage (JF, 2026-11-27) | Faite le 2026-11-30 : `docs/decisions/2026-11-30-revue-des-cas-usage.md` | Restent ouverts : un cas de remplacement pour le monde autonome (C10 supprimé), un pour les flottes (C9 supprimé), et la réécriture des textes réduits de C5, C6 et C11 à l'approche de leur porte | `2026-11-30-revue-des-cas-usage.md` |
| Tâches des membres d'équipage (JF, 2026-11-30) | Plus tard ; déclencheur à fixer. La maquette `tools/deck/` montre un second membre d'équipage qui suit une ronde écrite dans la maquette (marcher, manger, dormir) : ce n'est pas une règle | Quelles tâches ; qui les attribue et comment elles se délèguent ; comment le moteur produit les actions d'un équipier ; partage des lieux et des équipements avec le joueur | `2026-11-20-delegation-ordres.md` |

### Client Godot : sujets écartés du premier incrément des panneaux (JF, 2026-11-27)

Le premier incrément (`specs/noyau/client-panneaux.md`) montre les deux vues existantes dans une seule zone d'écran, à partir de fichiers d'exemple. La dérogation de `2026-11-26-client-godot.md` (C3) n'autorise ni nouvelle vue, ni intention, ni changement de protocole : un sujet marqué « nouvelle décision » en exige une de JF. Aucune spécification ni aucun code avant le déclencheur.

| Sujet | À traiter | Reste à décider | Décision nécessaire |
| --- | --- | --- | --- |
| Connexion au serveur | Fait le 2026-11-29 : `specs/noyau/client-connexion.md`, agent de vues (`specs/noyau/client-commandes.md`) et `2026-11-29-connexion-du-client-godot.md` ; vue du vaisseau faite le 2026-11-29 (`specs/noyau/vue-du-vaisseau.md`, `2026-11-29-vue-du-vaisseau.md`) | Restent : actualisation automatique et agent durable (CG4), installation de l'agent, autres vues | couverte par C3 |
| Panneau des marchés et cours des prix, filtrables | Quand une règle dit qui connaît quel prix (A15) | Vue servie par le serveur et son schéma ; filtre par station (aucun marchand n'existe dans le marché) ; ancienneté et fiabilité affichées | nouvelle décision |
| Carte du monde connu | Au premier besoin, après les croyances (phase 3) | Ce que le personnage connaît des lieux et des positions ; distincte de la carte du système, outil qui montre les données de référence | nouvelle décision |
| MFD d'un vaisseau | L'écran DATA est fait le 2026-11-29 (`2026-11-29-vue-du-vaisseau.md`, acceptée) | Vues des postes, alarmes, calques (`2026-11-20-interface-visualisation.md`, §2 et §5) ; accès aux écrans fixé par `2026-11-29-mfd-et-installations-de-bord.md` ; reste l'état perçu des composants pour NAV, PROP et COMM | `2026-11-29-vue-du-vaisseau.md` (acceptée) |
| Vue de dessus de l'intérieur d'un vaisseau | Décision visuelle acceptée le 2026-12-02 (`2026-12-02-prototype-visuel-godot.md`) ; pièces rondes permises, première envisagée : salle commune pour repas et repos ; les axes de circulation doivent tenir compte de leur géométrie. La spécification des classes, actuellement rectangulaire, doit être révisée et validée avant le code | Restent : géométrie et accès des pièces rondes, axes de circulation, fabrication des sprites et fiche de provenance, ponts multiples, contenu des autres écrans | `2026-12-02-prototype-visuel-godot.md` (acceptée) |
| Panneau ouvert depuis un objet du monde | Avec le décor | La liste des actions possibles vient du serveur et n'existe pas (`2026-11-20-frontiere-client.md`, §1) | nouvelle décision |
| Actions depuis un panneau (intentions) | Après la connexion | Quelles intentions, dans quel ordre | nouvelle décision |
| Navigation entre panneaux, plusieurs zones à la fois, filtres | Au troisième panneau | Disposition, choix du panneau par le joueur, filtre demandé au serveur ou appliqué aux données reçues | à préciser à l'ouverture |
| Version d'une vue | À la première version 2 d'une vue | Le message de vue ne porte pas de version (question Q1 de la spécification) | changement de protocole |

Le choix entre 2D en couches et 3D orthographique reste à la ligne « Technologie du client » ci-dessus.

## Dérogations de phase ouvertes

Liste unique (`docs/decisions/2026-12-17-derogations-de-phase.md`). Une ligne suffit pour en ajouter, sauf si une règle du jeu, une valeur du monde ou une décision acceptée change.

| Travail anticipé | Phase ou porte concernée | Référence |
|---|---|---|
| Vues du client Godot, puis connexion au serveur | hors G2 | `2026-11-26-client-godot.md` |
| Carte du système, stations et vaisseaux sur la carte, persistance minimale du FactLog | hors G2 | `2026-11-26-carte-3d-et-priorites.md` |
| Outil de dessin des plans des ports, sans raccordement au jeu | phase en cours (3 bis) | `2026-12-14-derogation-outil-plans-des-lieux.md` |
| Visite à pied d'un port dans le client, sans personnages ni serveur (vue retirée le 2026-12-14 à la demande de JF) | phase en cours (3 bis) | `2026-12-14-derogation-visite-d-un-port.md` |
| Cabine privée du commandant (module `specs/noyau/cabine-privee-du-commandant.md`) | phase en cours (3 bis) | `2026-12-16-exception-cabine-privee.md` |
| Portée des vaisseaux : recalibrage de la propulsion, puis étude des sauts | phase en cours (3 bis) | `2026-12-17-portee-et-sauts.md` |
| Petites quêtes en mini-scénarios : colis personnel, récompense en objet | phase en cours (3 bis) | `2026-12-18-petites-quetes-en-gabarits.md` |
| Cantines : dispositions du mobilier et repas des passants, présentation locale validée par JF le 2026-12-21 | phase en cours (3 bis) | `specs/noyau/cantines-et-repas-des-passants.md` |

### Navigation et pilotage — réorientation du 2026-12-29

J1 (référentiels), J5.1 (captures), J5.1 bis (profils effectivement appliqués) et J5.2 (calibrateur autonome) ont été acceptés par JF ; J2 et J3 restent partiellement validés. J5.3 dispose d'exports d'indicateurs dans le calibrateur, sans validation d'un registre exhaustif. J5.4 dispose du visualiseur et de tests ciblés, mais reste en validation graphique et fonctionnelle. Ces états distinguent les validations de JF de la présence du code.

La première boucle de correction du départ Baïkonour → Kourou reste ouverte dans le worktree isolé. Les anciens sous-jalons J5.4 bis.3b.2 à 3b.6 et les seules fonctions indispensables de J5.4 bis.4 à bis.6 sont fusionnés dans cette boucle : calcul physique par le noyau, rejeu des règles de pilotage Godot, modification locale des consignes, comparaison avec la référence et vérification sur capture réelle. Le contrat 3b.1 (`artifacts/j5.4bis.3b/contrat-rejeu.md`) reste une référence technique. Les premiers essais en calibrateur permettent de régler hauteur et durée de dégagement, sustentation, déclenchement et vitesse de rotation ; ils ne constituent pas encore une correction intégrée au jeu ni une validation de sécurité du quai. Un cap initial à plus de 90° de la verticale locale rend incompatible une montée strictement verticale et l'exigence de vitesse longitudinale jamais négative avant réalignement : cette contrainte physique doit être arbitrée sur le cas réel avant l'intégration. J2 bis, J3 complémentaire, J4, J5.5 et J6 restent suspendus. Le noyau reste l'unique autorité physique ; les captures historiques, les retournements et les profils de production sont conservés.

P0 — passage à ×1 et découplage temporel (clôturé le 2026-12-31 avec réserves). Le facteur ×1 est désormais la référence temporelle du projet ; les ticks métier restent de 60 s simulées et les projections réseau sont observées à environ 2,5 s réelles. Les échéances automatiques de vol, amarrage, saut, alarme de freinage manuel et évitement de surface sont traitées par l'ordonnanceur précis du noyau. Tests ciblés : `departure_order` 39/39, `hand_flight` 5/5, `ground` 6/6, serveur `advance` 11 réussis et 1 test chronométré ignoré. Une reprise sur copie de la sauvegarde a conservé l'ordre du FactLog et l'unicité des faits, sans recul de tick observé. L'essai en jeu observe des réponses de vues en environ 16–150 ms, des publications autour de 2,5 s et un passage `flight=true` → `false` sans changement de tick ; les traces ne donnent pas l'échéance physique attendue, donc ne mesurent pas son erreur exacte. Le contrôle Godot complet a échoué sur `test_invited_connection` (certificat d'invitation écrit différent de la valeur attendue) ; cette anomalie est isolée comme tâche de non-régression et n'est pas attribuée à ×1. Les autres échecs du contrôle intermédiaire restent à qualifier. P0 est clôturé avec ces réserves ; les vérifications listées restent des tâches de non-régression. La calibration est réouverte uniquement par le jalon J1 ci-dessous, après réception des consignes de calibration.

J1 — Décollage XYZ (Lot A en expérimentation dans le calibrateur, intégration production non engagée). Les consignes de calibration ont été reçues. Le prototype noyau en mode diagnostic réalise D1 (30 m en 11 s, vitesse verticale ≤5 m/s, accélération nette ≤1 m/s², position relative au quai fixe), D2 (rotation au plus court autour de la verticale, bornée à 30°/s et 15°/s², sans translation), puis une première phase D3 de 2 s bornée à 2 m/s² avant le transit du spline XYZ. L’attitude est un quaternion de guidage cinématique borné calculé par le noyau, restitué séparément de la caméra ; ce n’est pas encore un modèle de couple/inertie ni un état de vol de production. Vérifications ciblées : 6 tests `native_3d` et le scénario calibrateur Godot passent ; Baïkonour–Kourou, Baïkonour–Malindi et Shackleton–Malapert aboutissent aux quais avec erreur numérique nulle dans les coordonnées exportées. Durées XYZ mesurées à ×1 : 12 104,468 s, 9 090,114 s et 2 214,736 s respectivement ; ces durées ne sont pas les objectifs de transit du Lot B. Réserve : l’enveloppe 3D des appareils de quai, la masse, la poussée et la gravité dans le bilan propulsif ne sont pas modélisées par ce prototype ; l’absence de collision avec les installations n’est donc pas démontrée. Le Lot A reste ouvert jusqu’à l’essai visuel et à la validation de JF. Aucun profil de production ni comportement du jeu n’est modifié ; J2 bis, J3 complémentaire, J4, J5.5 et J6 restent suspendus.

J1 — Lot D (prototype D4 et structure D5–D8, validation fonctionnelle par JF en attente). Le noyau conserve D1–D3 à leur cadence 100 ms et valide les profils Lot D à 10 ms après leur transition. Les cinq scénarios × cinq contours × trois plafonds de jerk sont exportés : 125 lignes, 112 acceptées et 13 refusées explicitement. Les maxima D4 tangentiels, normaux, nets et de jerk sont conservés séparément des maxima du vol entier. Les profils acceptés respectent leurs plafonds, mais la stratégie actuelle est trop conservatrice : maxima D4 observés ≤0,763 m/s² au total et ≤0,676/0,507 m/s² tangentiels/normaux, très loin des limites 49,05/24,525/24,525 m/s² ; les médianes de durée passent de 406 s (Lot C) à 3 157–9 205 s (Lot D). Jerk 2,5 m/s³ : 13/25 acceptées ; 5 m/s³ : 24/25 ; 10 m/s³ : 25/25. Les CSV, JSON, graphiques et refus sont dans `artifacts/j1-lot-d-kinematics/`. Les valeurs terminales ont été choisies ensuite (voir D5–D8 ci-dessous). Lot D demeure expérimental et ne change ni les profils de production ni le jeu ; arbitrage de calibration et validation visuelle requis avant toute intégration.

J1 — Lot D ter (D4 réécrit, validé par JF le 2027-01-01 ; la limite de jerk de 2,5 m/s³ vaut pour D4 seul, pas pour D1–D3). La loi de vitesse de D4 est désormais paramétrée globalement sur tout le trajet (jerk vectoriel, accélération 49,05 m/s², aucun plafond de vitesse) à la place des plafonds locaux. Les 75 configurations Lot D ter (cinq liaisons × cinq contours × jerks 2,5/5/10 m/s³) sont acceptées, calcul médian ≈ 50 ms, maximum 137 ms. Cérès→Ahuna C15 : 386/347/324 s ; Baïkonour→Kourou C15 : 1 380/1 359/1 353 s. Vitesses au sol jusqu’à 19 km/s à contour élevé sur Terre, conséquence de l’absence de plafond. Matrice et graphiques : `artifacts/j1-lot-d-ter/`. Reste expérimental : aucune intégration en production avant validation.

J1 — D5–D8 (arrivée au quai, prototype calculé par le noyau ; essai visuel et validation de JF en attente). Valeurs choisies par JF le 2027-01-02 : trois derniers kilomètres en 30 s, arrêt 3 m au-dessus du quai pendant 2 s, tolérances de contact 0,5 m, 0,1 m/s et 1°. D4 ne s'arrête plus : D5 mène en mouvement à 3 km du point d'arrêt, D6 freine en ligne droite (entrée vers 205 m/s au sol, environ 7,4 m/s²), D7 stabilise, D8 descend à la verticale en 3,5 s sous la limite d'accélération de D1. Choix techniques de Claude, à confirmer à l'essai : jerk de 2,5 m/s³ étendu à D5 et D6, pente d'arrivée égale au double de la pente moyenne depuis le contour, appareil remis à plat au début de D6. Les 25 configurations (cinq liaisons × cinq contours) sont acceptées, D1–D3 inchangés. Résultats : `artifacts/j1-lot-d5-d8/`.

Référence historique de la route 2D rétablie le 2027-01-02 : dernière approche de 3 km à 2,8 m/s, comme sur `main` (la branche l'avait portée à 1 km et 3,8 m/s sans décision). Les lignes de référence de J2 et J3 ont été régénérées ; les profils expérimentaux J3 sont inchangés. J5.1 bis et l'audit de trajectoire du 2026-12-28 ont été produits avec les valeurs non décidées et ne sont pas régénérables (générateur absent du dépôt). Les lots C à D ter utilisent le calculateur natif et ne sont pas affectés. Arbitrage de JF du 2027-01-02 : un fait de vol déclenché entre deux ticks porte la minute suivante (`specs/noyau/avance-du-monde.md`, §3.6) ; les tests et les scénarios validés gardent leurs valeurs d'origine. L'alarme de freinage reste au tick de région (`specs/noyau/pilotage-auto-manuel.md`, §4.4).

Tâches de non-régression P0 : (1) faire passer la suite Godot complète, en traitant séparément `test_invited_connection` et son certificat ; (2) qualifier les échecs restants du contrôle intermédiaire pour déterminer lesquels relèvent de ×1 ; (3) lors du prochain essai court en jeu, instrumenter l’échéance prévue afin de comparer son heure au changement de statut de vol ; (4) répéter la reprise sur copie avec une échéance manuelle et une échéance d’évitement effectivement imminentes. La sauvegarde originale n’est pas utilisée pour ces essais.

La chaîne de travail retenue est : comportement observé → anomalie datée → décision responsable → règle et fonction → comportement attendu → essai local réversible → rejeu comparatif → règle générale → modification du composant responsable → régressions. Aucun réglage empirique des constantes ne tient lieu d'analyse causale.

## Phases

### Phase 0 — Fondations

- **Objectif** : tout décider avant de coder.
- **Livrables** : dépôt structuré ; dossier d'architecture ; cadre choisi ; format des faits v1 ; C1 à C5 spécifiés.
- **Porte G0 : franchie le 2026-11-21.**
  - le cadre est choisi et enregistré dans `docs/decisions/` ; preuve : `docs/decisions/2026-11-20-cadre-etendue-epoque.md` ;
  - le format v1 des faits est validé ; preuve : `docs/decisions/2026-11-20-format-des-faits.md` ;
  - les cinq cas d'usage (C1 à C5) sont écrits dans `specs/cas-usage/` ; preuve : C1 à C5 validés, commit `f551400`.

### Phase 1 — Noyau minimal

- **Objectif** : un squelette qui marche (hasard, temps, FactLog, monde jouet minimal, de bout en bout), sans interface, puis la porte G1 ; méthode : `docs/decisions/2026-11-22-methode-juste-a-temps.md`.
- **Livrables** : boucle de ticks logiques ; hasard à compteur ; entités = identifiants ; journal de faits et instantanés ; régimes temporels ; règles « jouets » sans prétention de réalisme.
- **Exigences couvertes** : A1, A2, A4, A6, A7, A12 (noyau : aucune chaîne affichable).
- **Porte G1** (franchie le 2026-11-25 ; preuve et état de chaque critère : `docs/decisions/2026-11-25-franchissement-porte-g1.md`, section 2) :
  - même racine de hasard = même FactLog ;
  - le rejeu depuis un instantané donne le même état que le rejeu complet ;
  - les invariants de conservation tiennent sur une longue exécution : 10 ans du monde sur 20 racines de hasard, avec une version d'un an du monde en intégration continue ;
  - le banc d'essai de charge atteint les cibles suivantes : 100 000 entités ; rejeu complet au moins aussi rapide que la génération ; rejeu depuis un instantané d'un mois du monde en une minute au plus.
  - Révision unique faite le 2026-11-25 : « 10 ans du monde en une heure au plus » retiré (remplacé par la décision D3, préhistoire en un à deux jours) ; machine de référence : portable de JF (Intel Core i5-11400H, 12 fils, 31 Go, Ubuntu 22.04.5).
  - Réponses de JF du 2026-11-24 : la conservation de 10 ans sur 20 racines de hasard est **bloquante** pour G1 ; l'évolution de format (convertisseur v1 vers v2 des faits, `docs/decisions/2026-11-20-format-des-faits.md` §4) est **reportée à G2** et n'est pas exigée pour G1 . Le coût du stockage durable (écriture du FactLog dans une base, goulot d'étranglement possible) avait d'abord été **renvoyé à la phase 2** (réponse de JF du 2026-11-24, commit `032263a`) ; **cette décision est inversée le même jour** par la demande de JF « support du FactLog dans PostgreSQL » : le banc G1 mesure ce coût (mesure M12, `specs/noyau/banc-g1-stockage.md`, à valider) sur un schéma provisoire réservé au banc ; le schéma définitif n'est pas décidé et sera tranché après les mesures (`docs/decisions/2026-11-24-support-du-journal-postgresql.md`, proposée). Le coût du stockage durable n'est donc plus un livrable de la phase 2.
  - Reports consignés le 2026-11-25 : HC-T15 (batterie TestU01) à la phase 2, à traiter tôt, avant la première règle qui tire au hasard ; TL-T07, T08, TL-T03a/b et Q10 à la phase 4 ; points ouverts de l'étape 13 à la phase 2, au premier code qui les exige ; M13 : déclencheur le code du FactLog durable ; mesure réelle du rejeu d'un mois à la persistance ; seuils des tests du hasard (Q3) confirmés par JF.

### Phase 2 — Première règle sourcée

- **Objectif** : prouver la chaîne source → règle → validation.
- **Livrables** : marché d'une station (prix, stocks) ; cohortes statistiques ; une règle économique sourcée ; lots Monte-Carlo ; outil d'observation (journaux lisibles, courbes) . (Le coût du stockage durable est mesuré par M12 ; le schéma définitif reste à décider par JF.)
- **Exigences couvertes** : A3, A5, A7.
- **Porte G2** (franchie le 2026-11-27 ; preuve, réserves et restes : `docs/decisions/2026-11-27-franchissement-porte-g2.md`) :
  - la règle reproduit au moins deux motifs à reproduire, extraits d'au moins un cas historique sourcé (scénarios ; `docs/decisions/2026-11-22-constitution-et-frontiere-des-regles.md`, motifs comptés par cas) ;
  - le rapport de `verificateur-sources` est joint au compte rendu à titre d'information ; il ne conditionne pas la porte (`docs/decisions/2026-11-26-sources-aide-non-bloquante.md`). Écart consigné : rapport non produit à G2 (JF, 2026-11-27).
- **Reportés après G2** (JF, 2026-11-27, `docs/decisions/2026-11-27-reports-avant-porte-g2.md`) : cohortes (A3, A5) et lots Monte-Carlo (A7) en phase 3 ; convertisseur de format des faits à la première version 2 d'un fait ; HC-T15 avant la première règle qui tire au hasard.

### Phase 3 — Croyances, provenance, actions

- **Objectif** : rendre possibles l'enquête, le secret et le blanchiment.
- **Livrables** : graphes d'assertions par organisation ; propagation de l'information ; provenance des valeurs (y compris les mécanismes de conservation reportés de la phase 1 : affaires, arrondi, regroupement, étiquettes, obligations, affichage décimal ; ils exigent d'abord une règle économique sourcée) ; les dix primitives d'action ; générateur de fiches de lieux et schéma des fiches ; cohortes statistiques et lots Monte-Carlo (reportés de la phase 2).
- **Exigences couvertes** : A3, A5, A7 (reportées de la phase 2), A8, A9, A10, A11, A13, A14.
- **Porte G3** : C2 (argent du braquage), C5 (mission confiée à l'équipage, fixture ramenée à une station), C6 (réduit à la décision de partir) et C7 (embargo) passent comme scénarios rejoués en lot, sans interface.

### Phase 4 — Tactique et synchronisation

- **Objectif** : coupler le temps du monde et le temps tactique.
- **Livrables** : bulles tactiques ; propriété des entités ; lookahead ; intégration des faits de fin de bulle.
- **Porte G4** :
  - C1 (raid sur l'avant-poste) passe ;
  - une bulle ne modifie jamais une entité qu'elle ne possède pas ;
  - le rejeu reste déterministe.

### Phase 5 — Tranche verticale jouable

- **Objectif** : jouer, à plusieurs.
- **Livrables** : serveur faisant autorité ; client minimal sous Godot 4 (GDScript), rendu 2D ou 3D orthographique choisi par prototypes ; perception des conséquences (rumeurs, nouvelles) ; un vaisseau, une station, deux factions.
- **Exigences couvertes** : A12 (client) ; B4 si les performances l'exigent.
- **Porte G5** :
  - C1, C2, C4 (enquêter sur son propre raid) et C5 sont jouables de bout en bout par quelques joueurs ;
  - C8 et C11 (réduit au transfert du journal de bord) sont jouables de bout en bout ;
  - les retours d'une session de test sont consignés.

### Phase 6 — Extension

- **Objectif** : grandir sans tout refaire.
- **Livrables** : modèles de substitution ; budget de calcul ; zone d'intérêt ; découpage en régions ; arbitre des actions non couvertes ; nouveaux contenus.
- **Exigences couvertes** : B1 à B6.
- **Porte** : à définir après G5.

## Phase 0 — tâches en cours

### Faites ou établies par une décision acceptée

- [x] Structurer le dépôt pour l'agent (`CLAUDE.md`, `.claude/`, dossiers)
- [x] Rédiger le dossier d'architecture
- [x] Mettre à jour `docs/architecture.md` (référence unique)
- [x] Choisir le cadre (`docs/decisions/2026-11-20-cadre-etendue-epoque.md`)
- [x] Définir le format v1 des faits du canal (`docs/decisions/2026-11-20-format-des-faits.md`)
- [x] Trancher la règle de propagation de la provenance (`docs/decisions/2026-11-20-arbitrages-cas-usage.md`, `docs/decisions/2026-11-20-provenance-etiquetage.md`)
- [x] Trancher le rapport temps du monde / temps réel (`docs/decisions/2026-11-20-valeur-de-k.md`)

- [x] Faire écrire par l'agent les cas d'usage dans `specs/cas-usage/` (C1 à C5 validés, commit `f551400` ; C6 à C11 retenus comme cas de conception)
- [x] Fixer la durée de la « longue exécution » et les cibles du banc d'essai : remplacé par les hypothèses de travail de la porte G1

### Reportées après la porte G0

- [x] Première décision de la phase 1, à prendre avant le premier code : trancher le langage du noyau (statut : acceptée, Rust ; `docs/decisions/2026-11-21-langage-du-noyau.md`)
- [ ] Avant le début de la phase 2 : vérifier les sources « à vérifier » dont dépend la phase 2

## Risques et parades

| Risque                                 | Signe d'alerte                                                      | Parade                                                                                             |
| -------------------------------------- | ------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Ampleur hors de portée                 | une phase s'étire sans franchir sa porte                            | réduire le périmètre de la phase, jamais les critères de la porte                                  |
| Dérive de l'agent IA                   | code sans spécification, règle sans source, raccourcis non demandés | plan validé avant code ; sous-agent vérificateur de sources ; hooks bloquants quand le code arrive |
| Sources introuvables ou inexploitables | aucun cas historique ne permet de valider une règle                 | choisir une autre source ou simplifier la règle, et le documenter dans `docs/decisions/`           |
| Non-déterminisme                       | deux exécutions de même racine de hasard divergent                            | test de reproductibilité obligatoire dès la phase 1                                                |
| Démotivation faute de visuel           | phases 1 à 4 sans interface de jeu                                  | outil d'observation dès la phase 2 (courbes, journal lisible) ; vues Godot anticipées sous dérogation |
| Couplage entre échelles incohérent     | résultats agrégés et détaillés qui se contredisent                  | invariants de conservation ; modèles de substitution calibrés sur le moteur détaillé (B1)          |
