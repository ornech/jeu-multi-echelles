# C10 — Crise sans joueur

- Statut : retenu comme cas de conception (à valider à l'approche de sa porte)
- Date : 2026-11-20
- Porte proposée (non inscrite dans la feuille de route) : G3 (cohortes statistiques de la phase 2, régime d'amplification, graphes d'assertions et décisions des PNJ de la phase 3) ; voir Q1
- Exigences éprouvées : A1, A2, A3, A4, A5, A6, A7, A8, A11, A12, A13 ; interface réservée B5 (analyse de sensibilité) pour le calibrage
- Mécanismes éprouvés : monde autonome (aucun joueur), régime d'amplification, seuils de mobilisation, pénurie d'une ressource vitale, calibrage
- Cas historique de validation : une émeute née de la pénurie d'une ressource vitale, **source à trouver** (aucune clé de `docs/sources.bib` ne la désigne ; les motifs à reproduire restent à extraire)
- Cas liés : C3 (seuils et amplification), C7 (la pénurie peut venir d'un embargo), C8 (légitimité et statuts). Aucune dépendance d'exécution : C10 part de sa propre fixture.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer », un paramètre de conception « à fixer par JF ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés viennent de l'architecture et des décisions, qui les marquent « à vérifier », et n'ont pas été contrôlés sur les ouvrages. Termes conformes à `docs/glossaire.md` : « cohorte » : `Cohort` ; « matérialisation » : `Materialization` ; « régime temporel » : `TemporalRegime` ; « dissipation / accumulation / amplification » : `Decay` / `Accumulation` / `Amplification`. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`.

## 1. Résumé

Une pénurie d'eau frappe une station où aucun joueur n'est présent : les cohortes d'habitants, l'autorité de la station et ses forces de sécurité réagissent seules, et la crise peut dégénérer en émeute par un régime d'amplification. Le cas est simulé en lot, sans interface ; il éprouve l'autonomie du monde, l'économie de calcul à l'échelle des cohortes et le calibrage.

## 2. Situation de départ

### Lieu

Station S, zone couverte, une seule région. Aucune entité contrôlée par un joueur n'existe dans la région ; aucune session de joueur n'est connectée. La station voisine N1, à un délai de transport et de communication paramétré, peut envoyer des secours.

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| Q1 … Qm | Cohortes d'habitants par quartier (m : paramètre de conception) ; effectifs entiers ; distribution de seuils de ralliement ; justice perçue et peur propres |
| O | Fraction organisatrice, au sein de chaque cohorte : capacité d'appel à l'action collective |
| AUT | Autorité de la station, organisation à statuts ; dirigée par un PNJ L qui décide d'après ses croyances, ses normes et ses statuts |
| FS | Forces de sécurité, cohorte placée sous AUT |
| MK | Marché de l'eau : prix officiel et marché noir (cohortes de commerçants) |
| N1 | Station voisine, pourvoyeuse possible de secours |

### État du monde au départ

- Système d'eau : un stock W (volume entier, en unité mineure de volume), un flux de recyclage, un flux d'importation, une consommation par cohorte. Le flux d'importation est interrompu à l'instant t0 pour une durée de choc D (paramètre ; cause non spécifiée). Ce choc est un fait `admin`, signé par l'identité du banc d'essai (champ `admin_identity` de l'enveloppe) et écrit au démarrage de l'exécution (décision `2026-11-20-faits-systeme-et-securite.md`) ; seul le nom du type de fait reste à définir. En exploitation, un tel choc viendrait d'une règle sourcée : fait `world` émis par le moteur du monde.
- Les cohortes et AUT ont des croyances sur le stock, le prix et l'état de l'autorité, avec leurs délais.
- La légitimité de AUT est une variable de départ ; les normes de AUT et de L (rationner, réprimer, négocier) sont des données (A13).
- La population totale, le stock initial, les flux et les seuils sont des paramètres de fixture, à sourcer.

### Ce que chacun sait

| Acteur | Sait | Ignore |
| --- | --- | --- |
| Cohortes | Leur consommation, le prix, ce que l'autorité annonce, les rumeurs | Le stock réel et la durée du choc |
| AUT et L | Les relevés du système d'eau, avec leur délai ; l'état d'esprit perçu des cohortes | Les seuils réels, la présence d'organisateurs |
| FS | Ses consignes | L'intention de AUT au-delà de l'ordre |
| N1 | Ce que S lui transmet | L'état réel de S |

## 3. Déroulement nominal

1. **E1 — Choc.** Le flux d'importation est nul à partir de t0 ; le stock W baisse (accumulation modifiée par les flux).
2. **E2 — Information.** AUT apprend la baisse par ses relevés, avec un délai d'analyse (paramètre à sourcer) ; les cohortes l'apprennent par le prix, les annonces et la rumeur. Le prix monte au marché noir.
3. **E3 — Réponse de l'autorité.** L décide d'après ses croyances et ses statuts : ne rien faire, annoncer un rationnement, plafonner les prix, libérer une réserve, demander l'aide de N1 (message avec délai), ou réprimer (ordre à FS). Chaque choix est une intention de PNJ validée.
4. **E4 — Perception de la justice.** Le rationnement, ses règles et leur application produisent, chez chaque cohorte, une justice perçue (distributive, procédurale) et de la colère, en dissipation vers un niveau de base ; les événements déplacent ce niveau.
5. **E5 — Mobilisation.** Les fractions organisatrices appellent à l'action collective ; les membres rejoignent selon leur seuil. Près du seuil d'amplification, la variable est suivie activement.
6. **E6 — Émeute.** Au-delà d'un seuil de participation, l'émeute s'auto-renforce : pillage, dommages aux installations (accumulation), blessés et morts par cohorte (tirages de cohorte), intervention de FS.
7. **E7 — Désescalade ou escalade.** Concessions, libération de réserve, arrivée d'une aide, usure des participants ramènent le calme ; la répression ou une nouvelle pénurie aggravent. L'issue est le résultat de la simulation.
8. **E8 — Suites.** Dommages et pertes s'accumulent ; une partie de la population part (cohorte qui s'embarque) ; la légitimité de AUT change ; L peut être remplacé selon les statuts ou par la force.
9. **E9 — Fin de la fixture.** Le cas s'arrête à un état stable (ordre rétabli, effondrement de l'autorité ou nouveau régime) ou à la durée maximale (paramètre de conception à fixer par JF).

## 4. Variantes et échecs

- **V1 — Choc bref.** L'importation reprend avant le franchissement du seuil : pas d'émeute ; effets résiduels de rumeur (C10-T08).
- **V2 — Concession précoce.** AUT libère la réserve et rationne équitablement : la justice perçue limite la mobilisation (C10-T09).
- **V3 — Répression précoce.** AUT réprime : l'effet dépend des normes, de la légitimité et des seuils ; il peut éteindre ou aggraver (C10-T11).
- **V4 — Organisateur charismatique.** Une fraction organisatrice plus grande ou plus proche des seuils bas : cascade ; sans elle, pas de cascade (C10-T09).
- **V5 — Fausse rumeur de pénurie.** Le stock réel est suffisant ; la rumeur déclenche des achats de précaution et une montée des prix par les seules croyances (C10-T10).
- **V6 — Secours tardifs.** N1 envoie de l'eau ; elle arrive après le délai de transport ; trop tard ou à temps selon la dynamique (C10-T15).
- **V7 — Quartiers inégaux.** Deux cohortes aux seuils et aux traitements différents : la crise éclate dans l'une et contamine l'autre par la rumeur (C10-T09).
- **V8 — Un joueur arrive en pleine crise.** Des individus sont matérialisés près de lui ; les distributions d'issues du monde observé et du monde non observé ne diffèrent pas, hors ses actions (C10-T19).
- **V9 — Dommage aux installations d'eau.** Une installation détruite pendant l'émeute aggrave la pénurie : boucle de rétroaction (C10-T06).
- **V10 — Pénurie longue.** Au-delà d'une durée, l'exode devient la réponse dominante (C10-T06).

## 5. Faits produits

Aucun acteur n'émet de fait ; les PNJ émettent des intentions validées par le validateur d'intentions. Aucun fait ne naît d'une intention de joueur. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 choc de la fixture (interruption du flux d'importation) | type à définir (le nom seul reste à définir) | à définir | admin | administration (composant `admin`) ; l'identité du banc d'essai est portée par le champ `admin_identity` de l'enveloppe (forme de la signature : phase 3), fait écrit au démarrage de l'exécution |
| E1, E2, E7 flux d'eau et de commerce des cohortes | `resource.flow_recorded` | à définir | world | moteur du monde |
| E2 perception de la baisse | `assertion.learned` (observateurs : organisations, cohortes ; canaux : relevés, prix, rumeur) | existant | perception | moteur du monde |
| E3 décision de l'autorité | `decree.issued` (règle de rationnement, plafond de prix) ; `order.issued` (ordre à FS) | à définir | world | validateur d'intentions (intention de PNJ de L) |
| E3 annonces, demande d'aide | `message.sent` ; `signal.emitted` | à définir | world | validateur d'intentions (intention de PNJ) |
| E3 libération de réserve | `resource.flow_recorded` | à définir | world | validateur d'intentions ou moteur du monde |
| E5 organisateurs | `group.created` ; `message.sent` | à définir | world | validateur d'intentions (intention de PNJ) |
| E5, E6, V10 mouvement de cohortes | `cohort.event_occurred` (participation, pillage, blessés, morts, départs) | à définir | world | moteur du monde |
| E5, E6 franchissement de seuil | `regime.threshold_crossed` | à définir | world | moteur du monde |
| E6 dommages aux installations | `component.failed` | à définir | world | moteur du monde |
| E6 répression | `coercion.applied` ; `sanction.applied` | à définir | world | validateur d'intentions (intention de PNJ de FS) |
| E7 aide de N1 | `entity.moved` ; `goods.transferred` ou `resource.flow_recorded` | à définir | world | validateur d'intentions ; moteur du monde |
| E8 remplacement du dirigeant | `post.assigned` | à définir | world | moteur du monde (selon les statuts) |
| E4, E7 perception de la justice, de la colère | `assertion.learned` (observateurs : cohortes) | existant | perception | moteur du monde |

Tous les faits portent exécutant, ordonnateur (nul quand aucun ordre n'intervient), `causation_id` et `correlation_id` (l'affaire « crise de l'eau »). Le fait `admin` du choc est signé et audité ; une correction passerait par un fait de compensation. Les messages sont stockés en identifiants et paramètres typés (A12).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| AUT et L | Stock, flux, état d'esprit des cohortes, dommages | Relevés, rapports | Délai d'analyse (paramètre à sourcer) | Organisation |
| Cohortes d'habitants | Prix, rationnement, annonces, rumeurs, violences | Marché, annonces, rumeur | Délai social (paramètre à sourcer) | Cohorte, avec part de la cohorte informée ; seulement au-delà du seuil de notoriété |
| FS | Ordres, situation de rue | Ordres, observation | Quasi instantané dans la zone | Cohorte placée sous AUT |
| N1 | Demande d'aide, état de S | Message | Délai de la lumière | Organisation |

Aucun personnage joué, aucun PNJ proche d'un joueur : aucun fait de perception individuelle n'est produit (Q3 pour le cas d'un PNJ exécutant un ordre d'un PNJ).

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Aucun individu matérialisé (V8 excepté) | — |
| Équipage | Non concerné | — |
| Station | Stock d'eau, prix, ordre public, dommages, pertes humaines, exode | Stock et dommages : accumulation ; colère et rumeur : dissipation ; émeute : amplification |
| Faction | Légitimité et pouvoir de l'autorité, remplacement du dirigeant | Statuts ; soutiens |
| Géopolitique | Aide ou refus d'une station voisine ; réputation de l'autorité | — |

## 8. Décisions intéressantes du joueur

Ce cas n'a pas de joueur : ses décisions sont celles de PNJ dirigeants, que le moteur doit produire à partir de leurs croyances, de leurs normes et de leurs statuts. Si un joueur arrivait (V8), il hériterait de la situation sans la contrôler.

| Décision modélisée | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| L : rationner, plafonner, libérer la réserve ou réprimer | Apaiser maintenant contre épuiser la réserve ; coût de la répression | Stock réel, durée du choc, seuils des cohortes | Légitimité, dommages, mort |
| L : demander l'aide de N1 | Dépendance contre délai | Réponse et délai de N1 | Dette politique |
| Cohorte : rejoindre ou non l'action collective | Coût individuel contre bénéfice | Participation des autres | Pertes, accumulation de colère |
| Fraction organisatrice : appeler ou attendre | Moment contre risque de répression | État d'esprit perçu | Capacité d'appel future |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Seuils de comportement collectif | E5, E6 | `granovetter1978threshold` (a-verifier ; application aux émeutes à confirmer par JF) |
| Violence collective dans un modèle à agents | E6 | `epstein2002modeling` (a-verifier ; pertinence à confirmer par JF) |
| Action collective et incitations | E5 | `olson1965logic` (a-verifier ; rôle proposé, à confirmer par JF) |
| Mobilisation des ressources, rôle des organisateurs | E5, V4 | `mccarthy1977resource` (a-verifier ; rôle proposé, à confirmer par JF) |
| Stocks, flux, rétroactions, amplification | E1, E6, V9 | `sterman2000business` (a-verifier) |
| Gestion d'une ressource commune | E3, rationnement ; l'eau est une infrastructure critique gouvernée par une organisation à statuts (décision `2026-11-20-etablissements.md`, §3) | `ostrom1990governing` (a-verifier ; pertinence à confirmer par JF) |
| Pouvoir d'un dirigeant : soutiens, concessions | E3, E8 | `bueno2003logic` (a-verifier) |
| Légitimité | E8 | `weber1922wirtschaft` (a-verifier) |
| Justice perçue | E4 | `colquitt2001dimensionality` (a-verifier) |
| Logique de la violence contre les civils | Répression | `kalyvas2006logic` (a-verifier ; pertinence à confirmer par JF) |
| Tirages binomiaux ou de Poisson pour les cohortes | E5, E6 | `gillespie1977exact`, `gillespie2001approximate`, `gibson2000efficient` (a-verifier ; exigence A5) |
| Multi-résolution | V8 | `davis1998multiresolution` (a-verifier ; exigence A3) |
| Calibrage bayésien d'un modèle | Calibrage | `kennedy2001bayesian` (a-verifier ; cité par l'architecture pour B1 ; son emploi pour le calibrage de B5 est à confirmer par JF) |
| Analyse de sensibilité | Rapport de sensibilité | `morris1991factorial`, `sobol2001global` (a-verifier ; interface réservée B5) |
| Modélisation orientée motifs, protocole de description | Validation par motifs, description du modèle | `grimm2005pattern`, `grimm2006standard` (a-verifier ; pertinence à confirmer par JF) |
| Cas historique de validation : émeute née d'une pénurie vitale | Motifs à reproduire | Source à trouver |
| Besoin minimal en eau et conséquences d'une privation | Consommation, mortalité | Source à trouver ; paramètres à sourcer |
| Rationnement : règles et application | E3 | Source à trouver |
| Réponse des forces de sécurité à l'émeute | E6 | Source à trouver |
| Dommages et pertes d'une émeute | E6 | Source à trouver |
| Exode d'une population | V10 | Source à trouver |
| Diffusion des rumeurs | E2, V5 | Source à trouver |
| Normes de l'autorité (A13) : répression, négociation | E3 | Source à trouver |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | E7 (convoi d'aide), E8 (exode) |
| Observer | E2 |
| Transmettre | E3 (annonces, demande d'aide) |
| Contraindre | E6 (répression) |
| Signaler | E3 |
| Mobiliser | E5 |
| Contracter | Aucune |
| Transférer une valeur | Aucune dans le nominal (flux en données) |
| A1 hasard à compteur | Événements de cohorte, décisions ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Volume d'eau, population, dommages |
| A3 multi-résolution | Cohortes ; matérialisation en V8 |
| A4 évaluation paresseuse | Colère, rumeur, peur ; amplification suivie près du seuil |
| A5 événements à la demande, tirages de cohorte | Participation, pillage, blessés |
| A6, A7 | Rejeu, lots accélérés |
| A8 vérité et croyances | Relevés de AUT, rumeurs |
| A11 ordres et délégation | Ordres de L à FS (PNJ ordonnateur) |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | Normes de l'autorité et des cohortes |
| Régime d'amplification | Émeute |
| B5 analyse de sensibilité (réservé) | Rapport de sensibilité |

## 11. Critères d'acceptation

Exécution : en lot, accélérée, sans interface et sans aucun joueur, depuis la fixture de la section 2, pour N graines (N à fixer par JF ; N0, seuil de stabilité, paramètre de conception à fixer par JF).

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C10-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C10-T02 | A6 | L'état reconstruit depuis un instantané pris avant le franchissement du seuil, puis rejoué, est identique à celui du rejeu complet. |
| C10-T03 | Autonomie | Aucun fait du journal n'a une intention de joueur pour origine (`produced_by`) ; le seul fait d'origine non simulée est le fait `admin` du choc, écrit au démarrage et signé par l'identité du banc d'essai ; aucun fait `character.connection_changed` et aucun identifiant de session n'apparaissent ; le monde évolue jusqu'à la fin de la fixture sans intervention. |
| C10-T04 | Granularité, A3 | Aucun fait de perception individuelle n'est produit ; le nombre de faits de perception est borné par le nombre de cohortes et d'organisations et ne croît pas avec les effectifs : multiplier tous les effectifs par un facteur donne le même ordre de grandeur de faits de perception. |
| C10-T05 | A5 | Le nombre de tirages par tick ne dépend pas de l'effectif des cohortes (test par changement d'échelle des effectifs) ; chaque tirage suit la loi des données ; aucun tirage par habitant. |
| C10-T06 | A2 | Population totale (cohortes, blessés, morts, partis) et volume d'eau (stock, consommation, pertes, importations) sont conservés ; aucune création ni perte par arrondi ; V9 : un dommage ne crée pas de volume. |
| C10-T07 | A4, dissipation, accumulation | Lire la colère ou la rumeur à t1 puis à t2 donne la même valeur que lire directement à t2 ; stock et dommages ne changent que par un fait. |
| C10-T08 | Amplification, V1 | Le franchissement du seuil d'émeute produit exactement un fait `regime.threshold_crossed` par sens ; sous le seuil, la valeur lue paresseusement égale un calcul à chaque tick ; avec un choc bref, la fréquence d'émeute sur N graines est nulle pour les données de la fixture. |
| C10-T09 | Seuils | La participation est une fonction de la distribution de seuils des données ; avec tous les seuils au-delà de la pression maximale, aucune émeute ; déplacer la distribution vers des seuils plus bas ne diminue pas la fréquence d'émeute sur N graines (propriété attendue, à confirmer) ; l'ajout d'une fraction organisatrice peut déclencher une cascade, son absence non. |
| C10-T10 | A8 | Test métamorphique : modifier le stock réel sans modifier aucun fait de perception de AUT, des cohortes et du marché ne change aucune intention de L, hors tirages ; une rumeur fausse modifie les prix et les achats sans modifier le stock. |
| C10-T11 | A13 | Avec des normes de AUT excluant la répression, aucune intention de répression n'apparaît sur aucune graine ; avec des normes l'incluant, elle apparaît sur une partie des graines ; aucun choix n'est codé dans le moteur. |
| C10-T12 | Calibrage, motifs | Pour chaque motif extrait du cas historique (au moins deux, à extraire), le rapport de calibrage donne la fréquence simulée, la valeur historique et l'écart ; l'écart est dans la tolérance fixée par JF. En l'absence de motifs extraits, le critère reste non exécutable. |
| C10-T13 | B5, sensibilité | Le plan d'analyse de sensibilité (balayage de paramètres de la fixture) est reproductible : même plan, même graine, même classement des paramètres selon leur effet sur la fréquence d'émeute. |
| C10-T14 | Convergence | L'estimation de la fréquence d'émeute se stabilise : l'écart-type de l'estimation décroît avec N et passe sous le seuil de stabilité au-delà de N0 (propriété attendue, à confirmer). |
| C10-T15 | Délais | L'aide de N1 n'arrive pas avant le délai de transport t = 2√(d/a) ; la demande n'atteint N1 qu'après le délai de la lumière. |
| C10-T16 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé ; le fait `admin` du choc est émis par le composant `admin` et n'est accepté que s'il porte le champ `admin_identity` (identifiant de l'identité signataire, ici celle du banc d'essai) ; sans ce champ, ou avec un champ vide, l'écriture est refusée (test négatif) ; les faits des autres kinds n'ont pas à le porter ; l'identité du banc d'essai est portée par ce champ et non par un composant émetteur ; la forme cryptographique de la signature est définie en phase 3 ; le moteur du monde ne peut pas émettre ce fait. |
| C10-T17 | A12 | Aucun fait ne contient de texte affichable : annonces, règles de rationnement et messages sont des identifiants et des paramètres typés. |
| C10-T18 | A1 | Les tirages sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C10-T19 | A3, observateur | V8 : la matérialisation d'individus près d'un joueur qui arrive conserve les effectifs de cohorte ; l'arrivée du joueur est datée par un fait `character.connection_changed` (kind system, passerelle de sessions), le premier de l'exécution ; sans action du joueur, la distribution des issues sur N graines ne diffère pas de celle du monde non observé, dans une tolérance à fixer par JF. |
| C10-T20 | Durées, k | Les durées du monde (choc, rumeur, crise) sont converties avec k = 24 ; une crise de trois semaines du monde dure environ une journée réelle. |

## 12. Questions ouvertes

- **Q1 — Porte de C10.** La feuille de route ne prévoit pas de calibrage ni d'analyse de sensibilité avant la phase 6 (B5), alors que le cas en exige un rapport. Le critère de calibrage C10-T12 attend aussi un cas historique sourcé.
- **Q2 — fermée par `2026-11-20-faits-systeme-et-securite.md`.** Le choc d'une fixture est un fait `admin`, signé par l'identité du banc d'essai et écrit au démarrage ; en exploitation, c'est un fait `world` émis par le moteur du monde, `produced_by` étant une règle sourcée. Seul le nom du type de fait reste à définir.
- **Q3 — Perception de PNJ exécutant un ordre d'un PNJ.** La décision `2026-11-20-format-des-faits.md` limite la perception individuelle aux personnages joués, aux PNJ proches d'un joueur et aux PNJ exécutant un ordre ; elle ne dit pas si un ordre de PNJ compte. Le cas suppose que non.
- **Q4 — Défaillance du système d'eau.** Les systèmes d'une station suivent `2026-11-20-systemes-vaisseau.md` et `2026-11-20-materiaux-et-reparations.md`, et l'eau est une infrastructure critique gouvernée par une organisation à statuts (décision `2026-11-20-etablissements.md`, §3). Le système d'eau reste ici une donnée de la fixture ; le modèle de défaillance de ce système, tiré de ces décisions, reste à spécifier.
- **Q5 — L'autorité comme individu ou comme organisation.** L est un PNJ individuel simulé dans un monde sans joueur, ce qui contraste avec la simulation par cohortes ; à confirmer.
- **Q6 — Répartition entre cohortes et individus des forces de sécurité.** FS est une cohorte ; les morts et blessés d'une répression sont des tirages de cohorte, sans représentation individuelle. La décision `2026-11-20-mort-et-persistance.md` veut que la mort ne soit jamais instantanée (incapacité d'abord) et s'applique aux PNJ comme aux joueurs ; sa traduction pour des cohortes n'est pas tranchée.
- **Q7 — Termes absents de `docs/glossaire.md`.** Pénurie, émeute, rationnement, ressource vitale, fraction organisatrice, forces de sécurité, exode, rapport de calibrage, banc d'essai.
- **Q8 — Paramètres à sourcer.** Stock, flux, consommation, durée du choc, seuils et distribution, taille des fractions organisatrices, pertes, délais d'analyse et sociaux, demi-vies de la colère et de la rumeur, effectifs, nombre de cohortes m, N, N0, tolérances, durée maximale de la fixture.
