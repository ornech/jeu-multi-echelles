# C6 — Départ sous menace

- Statut : retenu comme cas de conception (à valider à l'approche de sa porte) ; réduit à la décision de partir ou de rester par `docs/decisions/2026-11-30-revue-des-cas-usage.md` : la liste minimale d'équipements, la fatigue, les quarts et le gradient d'autorité sont hors du cas ; texte à réécrire à l'approche de G3
- Date : 2026-11-20
- Porte proposée (non inscrite dans la feuille de route) : G3, sous réserve que les règles de systèmes du vaisseau et de facteurs humains soient prévues en phase 3 (Q1)
- Exigences éprouvées : A1, A2, A4, A6, A7, A8, A11, A12, A13, A15
- Mécanismes éprouvés : vie à bord, liste minimale d'équipements, alarmes peut-être fausses, réparation de fortune, fatigue, quarts, gradient d'autorité, modèle de Reason, décision de départ
- Cas historique de validation : un rapport d'enquête d'accident aérien ou maritime, **source à trouver** (aucune clé de `docs/sources.bib` ne le désigne ; les motifs à reproduire restent à extraire)
- Cas liés : C1 (le poursuivant peut être l'une des réactions d'une faction après un raid), C5 (l'équipage exécute des ordres). Aucune dépendance d'exécution : C6 part de sa propre fixture.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer », un paramètre de conception « à fixer par JF ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés viennent de l'architecture et des décisions, qui les marquent « à vérifier », et n'ont pas été contrôlés sur les ouvrages. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`), « intention du commandement » (`CommanderIntent`) le but d'un ordre ; « robot » désigne le robot assistant (`CompanionRobot`) ; alarme, précaution et information : `Warning`, `Caution`, `Advisory`. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`. L'accélération de 0,1 g est une hypothèse de travail (décision `2026-11-20-valeur-de-k.md`).

## 1. Résumé

Le capitaine J, à quai avec un vaisseau peut-être endommagé, doit décider de partir ou de rester alors qu'une alarme, peut-être fausse, signale un système dégradé et qu'un poursuivant approche. Son second conteste le départ : le cas éprouve ce que J sait vraiment, ce que son équipage fatigué ose lui dire, et ce qu'une réparation de fortune vaut.

## 2. Situation de départ

### Lieu

Station S, zone couverte, sous une juridiction JS ; V est amarré. Un poursuivant P (vaisseau PNJ) approche : sa distance d initiale est un paramètre de fixture, sa durée d'arrivée suit t = 2√(d/a) avec a = 0,1 g (décision `2026-11-20-valeur-de-k.md` ; pour mémoire, stations voisines à environ 10 000 km : environ 1 h 50 du monde, environ 4 min 30 réelles).

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| J | Joueur, capitaine de V |
| SE | Second, PNJ ; cumule les fonctions de pilotage et de navigation (petit équipage) ; conteste le départ |
| CM | Chef mécanicien, PNJ ; cumule propulsion, énergie et support vie ; prépare le compte rendu de départ |
| Équipage restant | Quelques PNJ, effectif en paramètre de fixture ; rythme de quarts et repos réglé par ordres permanents |
| R | Robot de V, lecture A : alerte, exprime son avis avec son degré de certitude, consigne ; ne décide pas ; refuse de piloter un départ illégal sans l'empêcher |
| P | Poursuivant, vaisseau PNJ ; son intention réelle est cachée (interception, ou patrouille de routine) |
| AS | Autorité d'amarrage de S ; peut exiger une vraie réparation avant d'autoriser un départ |
| O | Organisation exploitante de V : sa fiche d'organisation fixe le gradient d'autorité de départ, la MEL propre au vaisseau et la culture de signalement |
| IA | Assureur de V, organisation PNJ |

### État du vaisseau (vérité du moteur, cachée)

- Un système X de V (par exemple l'évacuation de la chaleur ou le support vie : désigné dans la fixture) est soit réellement dégradé, soit intact avec un capteur Sx défaillant. Ce booléen est la **variable cachée** du cas : deux fixtures jumelles, W+ (X dégradé) et W− (X intact, capteur défaillant), qui produisent les mêmes indications au départ.
- Le panneau d'alarmes affiche une indication sur X, d'une classe (alarme, précaution, information) donnée par les données de V. Des fausses alarmes antérieures sur d'autres capteurs ont déjà eu lieu (désensibilisation : paramètre de fixture).
- La MEL de référence de la classe de vaisseau (autorité) et la MEL propre à V (plus stricte ou égale, jamais moins) précisent si X peut être en panne au départ, à quelles conditions, pour combien de temps (catégories et délais : paramètres à sourcer).
- L'état de fatigue des membres et le tableau de quarts sont des faits de la fixture ; l'effectif est proche du minimum de sécurité du modèle OMI (paramètre).

### Ce que chacun sait au départ

| Acteur | Sait | Ignore |
| --- | --- | --- |
| J | L'indication du panneau, l'approche de P (position estimée, avec incertitude) | L'état réel de X, l'intention de P, la fatigue réelle de chacun |
| SE | Les mêmes indications, ses propres risques et ceux de l'équipage | Ce que J décidera |
| CM | Les mesures qu'il a prises, la fiabilité de ses instruments | L'état réel de X (il en forme une croyance par inspection) |
| R | Ses consignations | La vérité du moteur (lecture A) |
| P | Sa mission | L'état de V |
| AS | Le registre, l'état déclaré de V | L'état réel de V |

## 3. Déroulement nominal

1. **E1 — Indication.** Le panneau d'alarmes affiche une indication sur X (perception, avec la fiabilité propre de l'instrument). R signale l'indication et sa certitude, sans désigner la meilleure option.
2. **E2 — Détection du poursuivant.** Les capteurs de V repèrent P (Observer) ; position et vitesse sont estimées avec incertitude, l'intention est une croyance.
3. **E3 — Diagnostic.** J ordonne à CM d'inspecter X. L'inspection produit une croyance dont la confiance dépend de la compétence de CM, du temps passé et de sa fatigue (modèle d'erreur de référence, conditions favorisant l'erreur).
4. **E4 — Compte rendu de départ.** CM ou SE prépare le compte rendu de départ (état des systèmes, écarts à la MEL, alarmes actives), selon un ordre permanent. J décide.
5. **E5 — Contestation.** SE objecte au départ (Transmettre). La probabilité qu'il ose le faire et la force de l'objection dépendent du gradient d'autorité de l'organisation, de sa fatigue et de son histoire avec J.
6. **E6 — Réponse du capitaine.** J écoute, négocie ou passe outre ; il peut sanctionner l'objection. Chaque sanction apprend à l'équipage à se taire (culture juste).
7. **E7 — Réparation de fortune.** CM tente de rétablir la fonction de X (Transformer) sous pression du temps. Le résultat est une fiabilité réduite, une durée de validité et parfois un risque caché ; il est consigné au journal de bord avec ses limitations.
8. **E8 — Décision.** J émet l'intention de partir ou de rester. Le validateur d'intentions l'accepte : le moteur ne bloque jamais un départ, sauf impossibilité physique. Si la station n'a pas autorisé le départ, c'est une infraction.
9. **E9 — Transit.** V quitte S (Se déplacer). Les défaillances en route suivent les lois de fiabilité du réacteur et de la réparation de fortune ; les conditions latentes (fatigue, sous-effectif, gradient trop raide, désensibilisation aux alarmes) et les erreurs ponctuelles peuvent s'aligner jusqu'à l'incident si aucune défense ne l'arrête.
10. **E10 — Issue.** V atteint une destination sûre, subit une défaillance, ou est rejoint par P. La vérité (X réellement dégradé ou non ; intention de P) se révèle progressivement par les faits, jamais d'un coup.
11. **E11 — Conséquences.** Consignation par R du départ avec défauts connus ; effets sur l'assurance, la réputation (recrutement), la loyauté de l'équipage, la situation légale à S.

## 4. Variantes et échecs

- **V1 — Fausse alarme (W−).** X est intact, le capteur est défaillant. Partir était inutile et coûteux ; rester aurait été sûr. Les décisions de J et de SE restent identiques à celles de W+ tant qu'aucun fait de perception ne les distingue (C6-T03).
- **V2 — Désensibilisation.** L'alarme est réelle (W+), mais des fausses alarmes répétées l'ont rendue peu crédible : l'équipage la sous-estime. L'incident survient faute de défense (C6-T13).
- **V3 — Le second refuse.** J passe outre ; SE proteste, refuse d'exécuter ou démissionne de son poste ; l'équipage réagit selon sa loyauté et la justice perçue (protester d'abord, partir ensuite, mutinerie à l'extrême). Aucun résultat n'est scripté (C6-T16).
- **V4 — La station exige une vraie réparation.** AS refuse l'autorisation ; J part quand même : infraction, amende, interdiction de port ou rétention possible (C6-T07, C6-T21).
- **V5 — La réparation de fortune cède.** Son risque caché se réalise en route. J l'apprend par les instruments, avec un délai (C6-T14).
- **V6 — Le poursuivant est une patrouille de routine.** P ne cherchait pas V ; la fuite de V devient un indice de culpabilité pour P et sa faction (conséquence en C1).
- **V7 — Sous-effectif.** L'équipage tombe sous l'effectif minimal de sécurité : cumul de fonctions accru, risque d'erreur accru (C6-T10).
- **V8 — Le robot refuse de piloter.** Le départ est illégal ; R refuse de piloter lui-même et le consigne, mais n'empêche pas J. J pilote seul, fatigué (C6-T06).
- **V9 — Trou de quart.** Personne n'est de quart au moment de l'incident : rien n'est perçu avant sa découverte (C6-T12).
- **V10 — J reste.** Il choisit la vraie réparation à quai, exposé à l'arrivée de P. Le cas s'arrête à l'arrivée de P ; l'affrontement éventuel relève d'une bulle (hors périmètre, Q2).

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions validées par le validateur d'intentions. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 indication du panneau | `assertion.learned` (observateur : poste de veille, canal : instrument, confiance : fiabilité de l'instrument ; la classe alarme, précaution ou information est dans la prétention) | existant | perception | moteur du monde |
| E1 défaillance réelle ou du capteur | `component.failed` | à définir | world | moteur du monde |
| E2 détection de P | `assertion.learned` (observateur : poste de veille, canal : capteur) | existant | perception | moteur du monde |
| E2, E9 mouvement de P et de V | `entity.moved` | à définir | world | validateur d'intentions (départ), moteur du monde (arrivée) |
| E3 inspection de X | `inspection.performed` ; `assertion.learned` (observateur : CM) | à définir ; existant | world ; perception | validateur d'intentions ; moteur du monde |
| E3 erreur d'une tâche | `error.committed` | à définir | world | moteur du monde |
| E4 compte rendu de départ | `report.sent` (compte rendu de départ) | à définir | world | validateur d'intentions (intention de PNJ) |
| E5 objection | `message.sent` | à définir | world | validateur d'intentions (intention de PNJ) |
| E6 sanction d'une objection | `sanction.applied` | à définir | world | validateur d'intentions |
| E7 réparation de fortune | `repair.performed` (fiabilité réduite en ppm, durée de validité, risque caché) | à définir | world | validateur d'intentions (début), moteur du monde (achèvement) |
| E7 consignation | `journal.entry_written` (auteur : robot ou chef mécanicien) | à définir | world | moteur du monde ; validateur d'intentions |
| E8 autorisation de la station | `authorization.decided` | à définir | world | validateur d'intentions (intention de PNJ d'AS) |
| E8 départ avec écart connu | `journal.entry_written` (auteur : robot, avec l'avis du robot et sa certitude) | à définir | world | moteur du monde |
| E8 infraction, amende, interdiction de port | `sanction.applied` | à définir | world | validateur d'intentions (intention de PNJ d'AS) |
| E9 incident, fin de validité d'une réparation | `component.failed` | à définir | world | moteur du monde |
| quarts et repos | `shift.changed` ; `rest.changed` | à définir | world | validateur d'intentions (ordre permanent) |
| E10 découverte de la vérité | `assertion.learned` (observateurs : J, CM) | existant | perception | moteur du monde |
| E11 couverture d'assurance | `assertion.learned` (observateur : IA, canal : journal de bord ou inspection) | existant | perception | moteur du monde |
| V3 refus d'exécuter, démission d'un poste | `post.assigned` (poste vacant) ; `message.sent` | à définir | world | validateur d'intentions |
| V8 refus du robot | `journal.entry_written` (auteur : robot) | à définir | world | moteur du monde |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id` (l'affaire « départ sous menace »). Les messages, comptes rendus et entrées du robot sont stockés en identifiants et paramètres typés (A12).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| Équipage de quart | Indications du panneau ; passage de P | Instruments | Quasi instantané à bord ; les indications peuvent être fausses | Individu (PNJ proches d'un joueur) |
| Équipage hors quart | Rien tant que le fait n'est pas communiqué | — | Délai de communication à bord (paramètre à sourcer) | Individu |
| J | État perçu des composants (valeur, confiance, heure de la dernière information) ; avis de R ; objections | Panneau, rapport, robot | Selon le canal | Individu |
| CM | Résultat d'une inspection | Observation directe | Durée de l'inspection (paramètre à sourcer) | Individu |
| P | Position et signature de V | Capteurs | Délai de la lumière selon la distance (physique) | Organisation (équipage de P) |
| AS | Départ de V ; état déclaré dans le registre | Observation, registre | Nul à S | Organisation |
| IA | Défauts connus consignés, départ sans autorisation | Journal de bord, inspection | Délai organisationnel (paramètre à sourcer) | Organisation |

La structure du vaisseau est toujours visible pour J ; ce qui s'y affiche est ce que le bord sait (A15).

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | Fatigue, erreurs, stress de J, SE et CM ; risque d'incident | Fatigue : processus à deux ou trois composantes ; état du moment |
| Équipage | Gradient d'autorité et culture de signalement évoluent selon la réponse de J ; loyauté et moral ; protestation, démission, mutinerie à l'extrême | Loyauté : accumulation ; moral : dissipation vers un niveau de base |
| Vaisseau | Fiabilité de X et des réparations ; consommables ; écarts à la MEL consignés | Usure et défaillances : accumulation ; loi de fiabilité |
| Station S | Autorisation, inspection, rétention éventuelle, amende | Décisions de PNJ d'AS selon la juridiction |
| Faction | Si P est une patrouille : image de V et de J ; suite en C1 | Graphe d'assertions |
| Géopolitique | Faible ; incident possible si P agit pour une faction | — |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| Partir ou rester | Fuir un danger probable contre risquer une panne en route | État réel de X, intention de P | Dossier légal, assurance, réputation |
| Croire ou non une alarme peu fiable | Prudence contre coût d'une fausse alerte | Fiabilité du capteur | Désensibilisation de l'équipage |
| Passer outre l'avis du second | Autorité contre information | Compétence et sincérité de SE | Culture de signalement, loyauté |
| Réparation de fortune ou vraie réparation | Rapidité contre fiabilité et exposition | Risque caché de la réparation | Journal de bord, validité, panne ultérieure |
| Organisation des quarts et pousser l'équipage | Couverture contre fatigue | Fatigue réelle, qui est de quart | Erreurs, incidents |
| Que consigner | Transparence contre protection | Inspection, assurance | Preuve de départ avec défauts connus |
| Partir sans autorisation | Gain de temps contre infraction | Sévérité de la juridiction | Interdiction de port, réputation |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Conditions latentes et défaillances actives | Alignement jusqu'à l'incident, défenses | `reason1990human`, `reason1997managing` (a-verifier ; pages à préciser) |
| Fiabilité humaine : erreur de référence aggravée par des conditions | Issue d'une tâche de CM, SE, J | `williams1986heart`, `swain1983therp` (a-verifier ; paramètres pris dans leurs tables, pages à préciser) |
| Fatigue | État du moment | `borbely1982two`, `akerstedt1997three`, `icao9966` (a-verifier ; pages à préciser) |
| Quarts | Couverture contre fatigue | `quartsmaritimes` (a-verifier) |
| Gradient d'autorité, gestion des ressources de l'équipage | Objection de SE, réponse de J | `helmreich1999evolution`, `helmreich1998culture`, `hofstede1980culture` (a-verifier) |
| Culture juste et signalement | Effet d'une sanction | `reason1997managing` (a-verifier) |
| Effectif minimal de sécurité, cumul de fonctions | Seuil de sous-effectif | `omi2011manning` (a-verifier) |
| Liste minimale d'équipements à deux niveaux | Écarts, conditions et délais | `easa-mel` (a-verifier ; catégories et délais à sourcer) |
| Désensibilisation aux alarmes | Fausses alarmes répétées | `alarmfatigue` (a-verifier) |
| Loi de fiabilité du réacteur et des réparations de fortune | Défaillance en route | `weibull1951statistical` (a-verifier) |
| Propagation des défaillances | Arbre de défaillance, effets par composant | `milstd1629a`, `nureg0492` (a-verifier) |
| Réparations de fortune | Fiabilité réduite, validité, risque caché | `usaf-abdr`, `usn-nstm079` (a-verifier) |
| Dégradation du réacteur | Exception à l'usure négligeable | `knaster2016materials` (a-verifier) |
| Pièces non approuvées ou d'origine douteuse | Réparation avec pièce récupérée (A9 : quantités entières par affaire ; lien entre étiquette et fiabilité : Q9) | `faa-ac21-29` (a-verifier) |
| Confinement et isolement | Conditions favorisant l'erreur | `mars500` (a-verifier) |
| Rétention d'un vaisseau jugé dangereux | Réaction d'AS | `parismou` (a-verifier) |
| Obligation de navigabilité et assurance | Perte de couverture | `mia1906` (a-verifier) |
| Protester avant de partir ; mutinerie à l'extrême | V3 | `hirschman1970exit` (a-verifier) ; seuils : `granovetter1978threshold` (a-verifier) |
| Justice perçue et moral | Réaction à un passage outre | `colquitt2001dimensionality` (a-verifier) |
| Cas historique de validation : rapport d'accident aérien ou maritime | Motifs à reproduire | Source à trouver |
| Détection d'un poursuivant et estimation de son intention | E2 | Source à trouver |
| Départ sans autorisation : infraction, amende, interdiction | V4 | Source à trouver (droit par juridiction) |
| Désapprobation et avis du robot | E1, V8 | Décision `2026-11-20-mel-et-depart.md` ; choix de conception |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | E9, V10 |
| Observer | E1, E2, E3 |
| Transmettre | E5 (objection), E4 (compte rendu) |
| Transformer | E7 |
| Contraindre | Aucune (la sanction d'une objection est une sanction, non une contrainte physique) |
| Signaler | Aucune |
| A1 hasard à compteur | Erreurs, défaillances, détection ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A2 entiers et conservation | Probabilités en ppm, consommables, fatigue en virgule fixe |
| A4 évaluation paresseuse | Fatigue, moral, usure |
| A8 vérité et croyances | État de X caché, alarme, intention de P |
| A11 ordres et délégation | Ordres permanents (quarts, repos, compte rendu de départ), inspection ordonnée |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | Gradient d'autorité, culture de signalement, MEL propre |
| A15 le client ne reçoit que des croyances | Panneau et vue en coupe |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2 (jumelles W+ et W−), pour N graines (N à fixer par JF). Chaque critère vaut pour chaque graine, sauf mention.

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C6-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C6-T02 | A6 | L'état reconstruit depuis un instantané pris avant l'intention de départ, puis rejoué, est identique à celui du rejeu complet. |
| C6-T03 | A8 | Test par jumeaux : W+ et W−, avec les mêmes faits de perception, produisent les mêmes intentions de SE, CM et R jusqu'à l'intention de départ ; les faits divergent seulement après le premier fait de perception qui distingue W+ de W−. |
| C6-T04 | A15 | La projection de croyances envoyée au client de J contient, pour chaque composant, l'état perçu (valeur, confiance, heure de la dernière information) et jamais l'état réel ; modifier l'état réel sans produire de fait de perception ne change pas la projection d'un octet. |
| C6-T05 | A8, alarmes | Toute indication du panneau est un `assertion.learned` produit à partir des seules données de l'instrument ; un capteur défaillant peut produire une indication fausse ; la classe (alarme, précaution, information) vient des données du vaisseau. |
| C6-T06 | Décision de départ | Le validateur accepte l'intention de partir dans tous les états, sauf impossibilité physique (propulsion détruite) ; test négatif : aucun refus de départ n'a pour motif la MEL, la loi ou l'avis du robot ; R consigne l'avis et sa certitude ; V8 : R refuse de piloter un départ illégal sans modifier l'acceptation de l'intention de J. |
| C6-T07 | Légal, assurance | Un départ sans autorisation produit une sanction selon les données de la juridiction ; l'assureur ne perd la couverture que si la non-navigabilité figure dans un fait de perception de IA (journal de bord, inspection) ; un défaut non consigné et non inspecté ne change pas la couverture. |
| C6-T08 | A13, gradient | Avec deux fiches d'organisation qui ne diffèrent que par le gradient d'autorité (raide, plat), la fréquence d'objection de SE sur N graines est plus basse avec le gradient raide (propriété attendue, à confirmer une fois les règles sourcées) ; aucun gradient n'est codé dans le moteur. |
| C6-T09 | Culture juste, A8 | Après une sanction d'objection, la fréquence d'objection des seuls membres qui l'ont perçue baisse ; celle des membres qui ne l'ont pas perçue ne change pas ; l'effet passe par leurs croyances, non par une variable globale. |
| C6-T10 | A2, fiabilité humaine | La probabilité d'erreur d'une tâche est une valeur entière en ppm, égale à la valeur de base des données, aggravée par les conditions actives selon la forme de calcul des données (produit de facteurs et plafond à 1 000 000 ppm : paramètres de conception, Q6 ; valeurs entières en ppm : `2026-11-20-postes-competences-organisations.md`, §3) ; ajouter une condition ne diminue jamais la probabilité ; la fatigue et le sous-effectif l'augmentent ; arithmétique entière. |
| C6-T11 | Fatigue, k | Le niveau de fatigue suit le modèle des données en virgule fixe ; le repos réglé par ordre permanent s'applique sans intention du joueur ; ne pas dormir augmente la fatigue ; une nuit de huit heures du monde dure vingt minutes réelles à k = 24 (conversion de durées testée). |
| C6-T12 | Quarts, A8 | Un fait observable n'est perçu que par les membres de quart ; avec un trou de quart (V9), aucun fait de perception n'existe avant la découverte ; le tableau de quarts est un fait horodaté. |
| C6-T13 | Reason | Un incident n'est produit que lorsqu'une défaillance active (erreur ou panne) coïncide avec des conditions latentes et qu'aucune défense ne l'arrête ; ajouter une défense (procédure, liste de vérification, redondance, collègue qui parle) réduit la fréquence des incidents sur N graines sans changer les tirages des défaillances actives. |
| C6-T14 | Réparation de fortune | `repair.performed` porte une fiabilité réduite en ppm, une durée de validité et un risque caché ; la fiabilité évolue selon la loi des données ; une entrée du journal mentionne les limitations ; à l'expiration, un fait la marque ; l'équipage ne connaît le risque caché que par sa croyance. |
| C6-T15 | Délais, A2 | Aucune perception de P n'est datée avant le délai physique de détection ; la durée d'arrivée de P est cohérente avec t = 2√(d/a) en virgule fixe. |
| C6-T16 | A13, loyauté | Protestation, refus, démission ou mutinerie ne se produisent que par intentions de PNJ fondées sur leurs données (loyauté, justice perçue, seuil) ; avec des données où la défection est dominée, elle n'apparaît sur aucune graine ; avec des données où elle domine, elle apparaît. |
| C6-T17 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé. |
| C6-T18 | A12 | Aucun fait ne contient de texte affichable : alarmes, comptes rendus, objections et entrées du robot sont des identifiants et des paramètres typés. |
| C6-T19 | A1 | Les tirages sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C6-T20 | A2, A9 | Les consommables conservent leurs quantités ; une pièce récupérée est un bien en quantités entières par affaire (décision `2026-11-20-provenance-etiquetage.md`, §3) ; consommée par une réparation, elle sort du stock par un fait de transformation, ses quantités par affaire sortant au prorata (plus fort reste) sans création ni perte ; le lien entre l'étiquette de la pièce et la fiabilité de la réparation est une règle à spécifier (Q9). |
| C6-T21 | Autorisation | La station peut refuser l'autorisation de départ ; ce refus est un fait ; il ne bloque pas l'intention de J (C6-T06) et fonde la sanction éventuelle. |
| C6-T22 | A11, ordres permanents | Les faits issus d'un ordre permanent (quarts, repos, compte rendu de départ) portent l'exécutant PNJ et l'ordonnateur J ou SE ; un ordre permanent supprimé cesse de produire ses faits. |

## 12. Questions ouvertes

- **Q1 — Porte de C6.** Les règles de systèmes du vaisseau, de fatigue, de fiabilité humaine et de MEL ne figurent dans aucun livrable de phase de `docs/feuille-de-route.md`. À quelle phase les prévoir pour que C6 puisse passer à G3 ?
- **Q2 — Périmètre du cas.** C6 s'arrête à l'arrivée de P : aucun affrontement n'y est spécifié. Si P rejoint V, la suite relève d'une bulle (voir C1) ; à confirmer.
- **Q3 — Autorisation de départ et inspection par AS.** Les systèmes d'une station (support vie, énergie, structure, sas) suivent `2026-11-20-systemes-vaisseau.md` et `2026-11-20-materiaux-et-reparations.md` (décision `2026-11-20-etablissements.md`, §3). Restent à spécifier : l'autorisation de départ et l'inspection par AS, qui s'appuient sur des règles de juridiction (droit écrit et droit appliqué) non encore spécifiées.
- **Q4 — Infraction : fait ou projection.** Un départ sans autorisation est-il un fait `world` (`sanction.applied` dès le départ) ou une projection calculée par l'autorité à partir de faits de perception ? La décision `2026-11-20-mel-et-depart.md` énonce les conséquences sans fixer la représentation.
- **Q5 — Compte rendu de départ.** Sa forme (identifiants de messages, écarts à la MEL en données) et la distinction entre le compte rendu et le journal de bord ne sont pas définies.
- **Q6 — Tables de fiabilité humaine.** `williams1986heart` et `swain1983therp` fournissent des valeurs de référence ; le cas n'en cite aucune. Leur transposition en ppm entiers reste à spécifier.
- **Q7 — Fausses alarmes passées.** La désensibilisation est-elle une variable propre à chaque membre (croyance sur la fiabilité du panneau) ou une variable de l'organisation ? Le cas suppose la première option.
- **Q8 — Termes absents de `docs/glossaire.md`.** Second, chef mécanicien, quart, fatigue, gradient d'autorité, culture de signalement, conditions latentes, défaillance active, autorisation de départ, infraction, poursuivant.
- **Q9 — Lien entre étiquette et fiabilité d'une réparation.** La structure est fixée par `2026-11-20-provenance-etiquetage.md` (§3) : `goods.transferred` porte des quantités entières par affaire, comme `value.transferred`. Reste ouvert : une pièce non approuvée ou d'origine douteuse (décision `2026-11-20-systemes-vaisseau.md`) abaisse-t-elle la fiabilité d'une réparation d'après son étiquette d'affaire, d'après un attribut propre à la pièce (approbation, conformité), ou les deux ? La décision de provenance ne fait pas de l'étiquette un indicateur de qualité.
- **Q10 — Paramètres à sourcer.** Fiabilité des instruments, taux de fausses alarmes, catégories et délais de MEL, effectif minimal de sécurité, durées d'inspection, paramètres des modèles de fatigue, probabilités d'erreur de référence et facteurs aggravants, paramètres de loi de fiabilité, seuils de loyauté et de protestation, distance et durée d'arrivée de P, effectifs de la fixture, nombre de graines N.
