# Composant : États, marines et attitudes de départ

- Statut : validée par JF le 2026-12-02 (« Je valide », format TOML compris) ; modifiée par `docs/decisions/2026-12-03-lieux-et-classes-du-depart.md` (2026-12-03)
- Date : 2026-12-02
- Porte visée : G3
- Origine : choix de JF du 2026-12-02 (300 000 habitants, 2 351 organisations, 8 États, 4 marines, libellés de l'échelle d'attitude, attitudes de départ, « pour test ») ; `docs/decisions/2026-11-25-statuts-propriete-consequences.md` (proposée), section « Spectre social »
- Statut des valeurs : toutes **CHOIX FICTIF** ; elles ne se lisent pas comme règle de jeu

## 1. Objet

Fixer, comme données de départ, les 8 États, leurs marines et les attitudes initiales entre organisations ; prévoir un chemin unique pour les corriger (par exemple un droit de douane). Aucun code, aucune valeur du monde dans le noyau : tout entre dans le journal (FactLog) par des faits. Format retenu par JF : fichiers TOML versionnés, traduits en faits par le chargeur.

## 2. Les 8 États

| Lieu | État | Habitants sous son autorité | Marine |
| --- | --- | --- | --- |
| Lune | République de Tycho | 50 000 | Garde de Tycho |
| Lune | Union de Mare Serenitatis | 35 000 | Flotte sérénienne |
| Lune | Autorité de Shackleton | 20 000 | Garde de Shackleton |
| Mars | Fédération de Tharsis | 55 000 | Marine tharsienne |
| Mars | Commune de Hellas | 35 000 | Garde d'Hellas |
| Orbite terrestre | Consortium de Kourou | 25 000 | Garde orbitale de Kourou |
| Orbite terrestre | Ligue de Lagrange | 15 000 | Flotte de Lagrange |
| Ceinture | Protectorat de Cérès | 12 000 | Garde de Cérès |

Les 28 000 autres habitants de la ceinture n'ont pas d'État. Les marines de Tycho, Mare Serenitatis, Tharsis et Hellas ont 1 500 membres et 6 vaisseaux chacune. Celles des quatre petits États, ajoutées par JF le 2026-12-24, ont 3 % des habitants de leur État : Kourou 750 membres et 4 vaisseaux, Shackleton 600 et 3, Lagrange 450 et 2, Cérès 360 et 2 (35 vaisseaux au total ; `docs/decisions/2026-12-24-une-marine-par-etat.md`). Chaque État a une administration principale ; 4 administrations régionales s'ajoutent, rattachées aux deux plus grands États de la Lune et de Mars. Les autres organisations sont rattachées à l'État de leur siège ; pirates et syndicats criminels n'en ont aucun.

### Capitales et sièges

JF a validé le 2026-12-02 les capitales suivantes, **CHOIX FICTIFS**, sans source :

| État | Capitale | Position nominale |
| --- | --- | --- |
| République de Tycho | Colonie de Tycho, Lune | 43,3° S, 11,2° O |
| Union de Mare Serenitatis | Colonie de Serenitatis, Lune | 28° N, 17° E |
| Autorité de Shackleton | Colonie de Shackleton, Lune | 89,5° S, 0° |
| Fédération de Tharsis | Ville de Tharsis, Mars | 5° S, 110° O |
| Commune de Hellas | Ville de Hellas, Mars | 42° S, 70° E |
| Consortium de Kourou | Station en orbite terrestre, nom à définir | géostationnaire, 53° O |
| Ligue de Lagrange | Station orbitale terrestre, nom à définir | géostationnaire, 10° E |
| Protectorat de Cérès | Colonie de Cérès | 10° N, 0° |

JF a validé ces positions nominales le 2026-12-02 ; les coordonnées au sol sont des **CHOIX FICTIFS**, dont le terrain reste à vérifier. Le nom de la Ligue ne place pas sa capitale sur un point de Lagrange.

Une capitale d'État se distingue du siège d'une organisation. Les organisations indépendantes ou pirates peuvent avoir leur siège dans un établissement ou à bord d'un vaisseau. La répartition initiale des flottes doit les placer près de leur siège, sans faire d'une localisation approximative une position détaillée.

Les capitales et les sièges individuels ne sont pas encore créés dans les données du monde de départ ni raccordés au noyau ; les populations des capitales au sol et les rattachements précis restent à définir sans ajouter d'habitants au total existant. Des colonies sur Phobos et Déimos sont envisageables, mais aucune n'est définie ici. La Terre n'entre pas dans les 300 000 habitants déjà prévus hors Terre.

### Stations orbitales supplémentaires

JF a validé le 2026-12-02 le principe de stations supplémentaires, **CHOIX FICTIFS**, sans source :

- autour de la Lune et de Mars : stations de transport et de maintenance ;
- près de Phobos et de Déimos : relais logistiques ;
- dans la ceinture : stations commerciales.

La répartition suivante et les capacités de docks ont été validées par JF le 2026-12-02 :

| Zone | Répartition | Habitants |
| --- | --- | ---: |
| Orbite terrestre | Deux capitales de 24 000 et 14 000 habitants ; quatre stations de 500 | 40 000 |
| Lune | Quatre stations de 500 ; une de 250 | 2 250 |
| Mars | Quatre stations de 500 ; une de 250 | 2 250 |
| Phobos et Déimos | Deux relais de 250 près de chaque lune | 1 000 |
| Ceinture | Quatre stations commerciales de 500 ; quatre de 250 | 3 000 |

Deux petites stations accompagnent chacune des capitales orbitales de Kourou et de Lagrange, dont les populations avec leurs stations sont respectivement de 25 000 et 15 000. Les habitants des relais près de Phobos et Déimos sont comptés dans l'enveloppe martienne. Les 48 500 résidents ci-dessus sont compris dans les 300 000 habitants déjà prévus hors Terre. Les 25 000 personnes à bord des vaisseaux restent comptées séparément, même à quai ; aucune population n'est ajoutée.

Chaque établissement numérote ses docks : 40 et 30 pour les grandes stations, 6 par station de 500 habitants, 3 par station ou relais de 250 et 12 pour chacune des six capitales au sol. Au départ, 117 des 268 docks sont prévus occupés ; les vaisseaux sont placés près de leur propriétaire. Leurs identités et affectations précises restent à établir.

Le choix de JF concernant les plus gros vaisseaux est consigné dans `docs/decisions/2026-12-02-grands-vaisseaux-sans-amarrage.md` (proposée) ; son application reste à définir.

Selon le choix de JF du 2026-12-02, les stations sont placées sur des points de Lagrange ou sur des orbites géostationnaires simulées ; il a aussi validé les positions décalées ci-dessous. Les paramètres orbitaux complémentaires et les simplifications restent à définir ; aucune faisabilité n'est présumée pour un astre particulier.

JF a validé le 2026-12-02 les positions nominales suivantes, **CHOIX FICTIFS** :

| Zone | Positions |
| --- | --- |
| Orbite terrestre | Les deux capitales sont géostationnaires aux longitudes ci-dessus ; les deux petites stations de Kourou sont à 54° O et 52° O, celles de Lagrange à 9° E et 11° E. |
| Lune | Trois stations autour de Terre–Lune L1 et deux autour de Terre–Lune L2. Trois des cinq sont décalées de 100 km hors du plan orbital ; ces positions ne sont pas exactement aux points de Lagrange et nécessitent un maintien actif. |
| Mars | Cinq stations aréostationnaires, à 120° O, 110° O, 100° O, 60° E et 70° E. |
| Phobos et Déimos | Un relais à chacun des points Mars–Phobos L1 et L2 et Mars–Déimos L1 et L2. |
| Ceinture | Deux stations près de chacun de Cérès, Vesta, Pallas et Hygie : une à L1 et une à L2 du système Soleil–astre. |

Les points L1 et L2 sont instables [@nasa-lagrange-points] ; les trajectoires, la faisabilité détaillée et les besoins de maintien restent à calculer. Les paramètres complémentaires, notamment les positions respectives des stations lunaires décalées et l'affectation précise des populations aux positions de chaque zone, restent à définir. Les noms et les rattachements précis restent aussi à définir. Ces positions, stations et docks ne sont pas encore simulés ni créés dans les données du monde de départ ou raccordés au noyau. Les mines sont laissées de côté pour ce cadrage, sans modification de leurs données existantes.

JF a validé le 2026-12-02 l'utilisation initiale de ces positions nominales sans simulation orbitale. Cette simplification est provisoire : à la mise en données, le champ `provisoire` devra indiquer qu'elle sera remplacée par le calcul des mouvements orbitaux et du maintien en position. Elle ne démontre pas la faisabilité des positions retenues.

## 3. Échelle d'attitude

Validée par JF le 2026-12-02 : alliance, amitié, neutralité, méfiance, rivalité, hostilité, conflit ouvert. Une attitude est asymétrique (A envers B n'impose pas B envers A), ne change que par des faits datés et n'est jamais un coefficient du moteur.

## 4. Attitudes de départ

Aucun conflit ouvert au départ.

| De | Envers | Attitude |
| --- | --- | --- |
| Tycho | Mare Serenitatis | rivalité |
| Mare Serenitatis | Tycho | rivalité |
| Shackleton | Tycho, Mare Serenitatis | neutralité |
| Tharsis | Hellas | rivalité |
| Hellas | Tharsis | méfiance |
| Kourou | Lagrange | neutralité |
| Lagrange | Kourou | neutralité |
| Chaque État de la Lune | chaque État de Mars, et inversement | neutralité |
| Cérès | bandes pirates | méfiance |
| Bandes pirates | marines | hostilité |
| Chaque marine | son État | alliance |
| Chaque marine | autres États | neutralité |

## 5. Comment le moteur le sait

- Au départ : un fait de création d'attitude par ligne du tableau.
- En cours de jeu : un fait d'événement perçu (blocus, saisie, douane, attaque) déplace l'attitude ; le moteur du monde le calcule d'après la règle sourcée, jamais le canal.
- Le conflit ouvert est un fait d'état daté ; les décisions des PNJ le lisent, le moteur n'arbitre rien.

## 6. Chemin de correction

Tout changement de valeur (droit de douane, attitude, rattachement) est un fait de modification daté, avec auteur et motif, validé par le noyau comme un fait de création, jamais une écriture directe en base. Un fait contraire l'annule ; le journal rejoué redonne l'état à chaque tick. L'outil est une interface graphique (spécification à écrire) ; elle n'écrit jamais en base et n'émet que ces faits. Les noms de faits seront ajoutés au glossaire avant le code.

## 7. Règles d'engagement

Validées par JF le 2026-12-02. Une règle d'engagement (RE) est une donnée d'une organisation ou d'un État, jamais un code du moteur : elle dit ce que ses exécutants font face à une organisation cible. Les PNJ la lisent comme règle de décision (A13) ; le moteur ne tire pas.

Une RE est une ligne : organisation, cible, condition, posture, seuil de gravité.
- **Cible** : une organisation précise, ou une attitude (« toute organisation en hostilité »).
- **Condition** : lieu (dans ses eaux, en espace libre, à quai), événement (approche, refus de contrôle, tir reçu) ou attitude minimale.
- **Posture** : ignorer, surveiller, intercepter, contrôler, sommer, riposter, ouvrir le feu.
- **Seuil** : gravité minimale d'un événement perçu pour que la posture s'applique.

Cohérence :
- une posture ne dépasse pas ce que l'attitude permet : « ouvrir le feu » exige au moins l'hostilité, sauf riposte à un tir reçu ;
- une RE sans cible précise vaut pour toute attitude ;
- ajouter, modifier ou retirer une RE est un fait de modification, annulable par un fait contraire ;
- un exécutant peut désobéir (`docs/decisions/2026-11-27-graines-ordres-obeissance-et-blocus.md`) ; le fait en garde la trace.

Valeurs de départ : des RE par défaut par famille (marine, pirate, marchand, État, mercenaire), sans RE nominative. Les RE nominatives viennent de l'outil. Valeurs : CHOIX FICTIF, à fixer dans les fichiers de départ.

Édition dans l'outil : la RE d'une organisation se règle dans une matrice postures × attitudes, une case colorée par RE. Un clic pose, change ou retire une posture, et le seuil se règle au curseur. L'aperçu montre l'effet avant application, une RE incohérente est refusée avec sa raison, et chaque action émet un seul fait de modification.

## 8. Questions ouvertes

1. Articulation des fichiers TOML avec les tables JSON de `data/monde-reference/` (spécification du chargeur à écrire).
2. Statut de la décision du 2026-11-25 (proposée) : cette spécification en dépend pour l'échelle d'attitude.
3. Noms de faits et termes à ajouter au glossaire (règle d'engagement, posture).
