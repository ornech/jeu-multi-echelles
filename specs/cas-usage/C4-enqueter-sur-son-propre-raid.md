# C4 — Proposer ses services pour enquêter sur son propre raid

- Statut : validé par JF (logique ; sources non vérifiées)
- Date : 2026-11-20
- Porte visée : G5 (feuille de route, phase 5 : jouable de bout en bout par quelques joueurs)
- Exigences éprouvées : A1, A6, A7, A8, A10, A12, A13 ; variantes A11 et B6 (arbitre, interface réservée)
- Mécanismes éprouvés : action incongrue obtenue par composition de primitives, fausses pistes, anomalie de comportement comme preuve, journal de bord (falsification, inspection)
- Référence indiquée par l'architecture §13 pour ce cas : `usfa2003firefighter` (statut consultee ; la bibliographie n'en donne que la notice : « Special Report: Firefighter Arson »). Les passages à utiliser restent à extraire par JF.
- Cas liés : C1 (le raid dont J est l'auteur), C2 (registres financiers exploitables par l'enquête), C5. Aucune dépendance d'exécution : l'état initial est une fixture qui contient un raid déjà commis.

Conventions de lecture : les noms de types de faits marqués « à définir » sont provisoires ; les émetteurs proposés suivent la table d'émission de `docs/decisions/2026-11-20-format-des-faits.md`. Aucune clé de `docs/sources.bib` n'a le statut `verifiee` : aucune règle citée n'est validable en l'état. Un paramètre sans source est noté « paramètre à sourcer ». Aucune page n'est citée dans ce document : chaque clé devra l'être avec sa page (ou « page à préciser ») dans la spécification de la règle correspondante ; les rôles attribués aux clés n'ont pas été contrôlés sur les ouvrages ; aucune clé citée n'a le statut `verifiee` dans `docs/sources.bib`. Termes conformes à `docs/glossaire.md` : « intention » désigne une requête d'acteur (`Intent`) ; « robot » désigne le robot assistant (`CompanionRobot`) ; « compte de crédits » désigne un compte de crédits (`CreditAccount`) et « compte utilisateur » le compte d'un joueur (`Account`) ; une affaire (`Affair`) est identifiée par un `correlation_id`. Décisions d'arbitrage appliquées : `docs/decisions/2026-11-20-arbitrages-cas-usage.md`. La clé `jervis1978cooperation` n'apparaît dans aucune décision ni dans l'architecture : son emploi est une proposition, pertinence à confirmer par JF.

## 1. Résumé

Le capitaine J, auteur d'un raid contre l'avant-poste de la faction F2, propose ses services au service de sécurité de F2 pour enquêter sur ce raid. Aucune action « se proposer comme enquêteur » n'existe : l'offre se compose de primitives, et l'enquête s'appuie sur des croyances, des fausses pistes et des anomalies de comportement tenues pour des preuves.

## 2. Situation de départ

### Lieu

Station S, zone couverte, sous une juridiction JS. L'avant-poste A de F2 a été attaqué avant le début du cas (fixture : les faits du raid existent dans le journal, J en est l'auteur).

### Acteurs

| Acteur | Rôle dans la fixture |
| --- | --- |
| J | Joueur, capitaine du vaisseau V ; auteur du raid |
| M1 … Mn | Équipage de V, PNJ, tous au courant du raid ; l'un d'eux a une loyauté fragile (paramètre de fixture) |
| R | Robot de V ; son journal est fidèle et contient des entrées de trajectoire proches d'A |
| F2, SS | Faction lésée et son service de sécurité ; chef K ; enquêteur principal Q ; K décide des contrats selon les statuts de SS |
| AS | Autorité de S, tient les enregistrements du trafic de la station (passages et amarrages de V) |
| X | Tiers innocent (capitaine ou organisation) sur lequel J peut faire peser une fausse piste |
| F1 | Autre faction, cible possible d'une fausse piste |
| PS | Population de S, cohorte |

### Ce que chacun sait

| Acteur | Sait | Ignore |
| --- | --- | --- |
| J | La vérité du raid | Ce que SS sait déjà, comment K évalue ses propositions |
| Équipage | Le raid | Le plan de J pour l'enquête |
| R | Ses entrées | — |
| SS (K, Q) | Quelques assertions partielles : une classe de vaisseau (confiance limitée), un témoin partiel, des traces du butin au marché | L'identité des auteurs |
| AS | Les passages de V à S, avec dates | Le raid |
| X, F1 | Rien | Qu'une fausse piste pourrait les viser |

### État du monde

- SS a ouvert une enquête, annoncée par un avis public et par rumeur.
- La réputation de J auprès de SS est neutre (valeur : paramètre de fixture).
- Les normes de SS sur le conflit d'intérêts sont des données de la fixture (variante stricte ou permissive, A13).
- La loi de JS précise si le journal de bord peut être exigé ou saisi (décision `2026-11-20-journal-de-bord.md`).
- Le robot R et le journal sont synchronisés (même zone).

## 3. Déroulement nominal

1. **E1 — J apprend l'enquête.** Avis public, rumeur (canaux de perception). Il décide d'agir plutôt que de se faire oublier.
2. **E2 — Préparation.** J se renseigne sur SS : qui décide, ce qui est attendu (Observer). Il choisit ce qu'il peut offrir sans se compromettre.
3. **E3 — L'offre.** J propose à K de l'assister comme consultant (Contracter), appuie sa proposition par des éléments de crédibilité (Transmettre) et par un geste visible et coûteux adressé à SS : par exemple s'engager par clause à rendre des comptes régulièrement, ou accepter un audit de ses déplacements (Signaler). Toutes ces actions sont des primitives ; aucune n'est propre à l'enquête.
4. **E4 — Évaluation par SS.** K décide d'après ses croyances sur J (réputation, utilité), ses normes de conflit d'intérêts (A13), les ressources de SS et ses statuts : accepter, refuser ou accepter sous conditions.
5. **E5 — Accès à l'information.** Si le contrat est conclu, SS partage une partie de ce qu'elle sait (rapport). J apprend ce que SS décide de lui dire, qui peut être incomplet ou piégé.
6. **E6 — Action de J.** J apporte une aide réelle limitée (crédibilité), transmet de fausses informations qui visent X ou F1 (Transmettre), pose ou déplace des indices (Dissimuler), écrit de fausses entrées dans son journal ou tient un second journal. Il ne peut pas altérer les entrées du robot de base (hypothèse à confirmer : Q1).
7. **E7 — Recoupements.** SS confronte les dires de J aux enregistrements de trafic d'AS, aux traces du butin, aux témoins. Les écarts et certains comportements deviennent des assertions d'anomalie avec un niveau de confiance (exemples illustratifs, non sourcés : empressement, connaissance anticipée, absences concordantes ; la liste des observables est à sourcer, Q3). Les traces du butin que SS détient sont reconstituées par la méthode de traçage de sa juridiction (croyance).
8. **E8 — Issue.** La simulation produit l'une des issues suivantes : la fausse piste est retenue (X est mis en cause) ; J est démasqué (l'attribution franchit le seuil, suivie d'arrestation, saisie du journal, sanctions) ; le dossier reste sans suite.
9. **E9 — Conséquences durables.** La réputation de J auprès de chaque public évolue ; l'éventuel innocent mis en cause subit ses conséquences ; la relation de F2 avec X ou F1 est modifiée ; si la fausse piste vise F1 et est crue, la variable d'escalade F1–F2 monte (régime d'amplification).

## 4. Variantes et échecs

- **V1 — SS refuse.** K juge le conflit d'intérêts inacceptable (norme de SS) ou doute de J. Le refus est un fait ; l'offre elle-même devient une observation de SS. J peut passer par un tiers (A11), envoyer des informations anonymes (Transmettre) ou renoncer (C4-T11 ; passage par un tiers : C4-T22).
- **V2 — Acceptation sous surveillance.** K assigne un surveillant, limite l'accès et consigne les demandes de J. K peut aussi lui confier une information fausse pour voir si elle ressort (piège).
- **V3 — Un membre d'équipage parle.** Celui dont la loyauté est fragile apporte à SS ce qu'il croit savoir. Son savoir se limite à ses croyances (C4-T21).
- **V4 — Enquêteur concurrent.** AS mène sa propre enquête. J doit maintenir des fausses pistes cohérentes d'un enquêteur à l'autre, qui ne partagent leurs informations que par un canal avec délai (C4-T08).
- **V5 — La fausse piste vise le personnage d'un autre joueur.** X est le personnage d'un joueur réel. La tromperie est permise dans le jeu, jamais sur les identifiants réels (décision `2026-11-20-authentification.md`) : les conséquences restent dans le jeu, aucun identifiant réel n'intervient (C4-T14).
- **V6 — Un indice posé est découvert.** L'indice est trop net ou incohérent avec les enregistrements : sa découverte accroît l'anomalie qui vise J.
- **V7 — Journal exigé.** La loi de JS permet d'exiger le journal. J remet le journal réel (le robot a écrit la trajectoire vers A), refuse (le refus est un indice) ou remet un second journal falsifié (risque de contradiction avec les enregistrements d'AS) (C4-T07).
- **V8 — Destruction du robot.** J détruit R. Seul ce qui n'avait pas été synchronisé est perdu, la mémoire du robot passant sans frais dans un nouveau robot (décisions `2026-11-20-reseaux-portee-limitee.md` et `2026-11-22-personnage-unique-et-journal-transmis.md`) ; R et le journal sont ici dans la même zone, donc la perte est négligeable (synchronisation quasi instantanée dans une même zone). La destruction est elle-même visible et coûteuse (C4-T20).
- **V9 — Offre en texte libre (arbitre, réservé).** J exprime l'offre en texte libre ; l'arbitre la traduit en intentions structurées montrées à J. Le texte est une entrée hostile. À exécuter quand l'arbitre existera, en phase 6 (C4-T15) ; le nominal se joue sans arbitre (décision `2026-11-20-arbitrages-cas-usage.md`, §4).

## 5. Faits produits

Aucun acteur n'émet de fait ; joueurs et PNJ émettent des intentions validées par le validateur d'intentions. Les émetteurs indiqués pour les types « à définir » sont des propositions.

| Étape | Type de fait | Statut du type | kind | Émetteur autorisé |
| --- | --- | --- | --- | --- |
| E1 apprentissage de l'enquête | `assertion.learned` (observateur J, canal avis public ou rumeur) | existant | perception | moteur du monde |
| E2 renseignement | `assertion.learned` (observateur J) | existant | perception | moteur du monde |
| E2, E3, E6 déplacements de J (bureau de SS, lieu d'un indice) | `entity.moved` | à définir | world | validateur d'intentions (départ), moteur du monde (arrivée) |
| E3 proposition de contrat | `contract.proposed` | à définir | world | validateur d'intentions |
| E3 éléments de crédibilité | `message.sent` | à définir | world | validateur d'intentions |
| E3 geste de crédibilité | `signal.emitted` | à définir | world | validateur d'intentions |
| E3 observation de l'offre par SS | `assertion.learned` (observateur SS) | existant | perception | moteur du monde |
| E4 décision de K | `contract.accepted` ou `contract.declined` | à définir | world | validateur d'intentions (intention de PNJ de SS) |
| E5 partage d'information | `message.sent` ; `assertion.learned` (observateur J) | à définir ; existant | world ; perception | validateur d'intentions ; moteur du monde |
| E6 fausse information | `message.sent` (contenu faux) | à définir | world | validateur d'intentions |
| E6 indice posé, trace masquée | `trace.concealed` | à définir | world | validateur d'intentions |
| E6 fausse entrée de journal | `journal.entry_written` (auteur : joueur ; représentation d'une note libre : Q10) | à définir | world | validateur d'intentions |
| E7 recoupement avec les enregistrements d'AS | `inspection.performed` | à définir | world | validateur d'intentions (intention de PNJ de SS) |
| E7 anomalies et écarts | `assertion.learned` (observateur SS, canaux enregistrements, témoin, comportement) | existant | perception | moteur du monde |
| E8 mise en cause de X | `message.sent` ; `character.state_changed` | à définir | world | validateur d'intentions |
| E8 arrestation de J, saisie du journal | `character.state_changed` ; `inspection.performed` | à définir | world | validateur d'intentions (intention de PNJ de F2 ou d'AS) |
| E9 rumeur | `assertion.learned` (observateur : cohorte PS, part de la cohorte) | existant | perception | moteur du monde |
| V3 information d'un membre d'équipage | `assertion.learned` (observateur SS, canal informateur) | existant | perception | moteur du monde |
| V1 proxy, V4 | `order.issued` | à définir | world | validateur d'intentions |
| V8 destruction du robot | `entity.destroyed` | à définir | world | validateur d'intentions |
| déconnexion, reconnexion de J (déclenche le mandat en attente, C4-T13) | `character.connection_changed` | à définir | system | passerelle de sessions, seule habilitée à émettre ce type ; aucun identifiant de compte utilisateur, de session ni d'appareil |
| V9 traduction de l'arbitre | décision de l'arbitre | à définir (Q7) | à trancher | à trancher |

Tous les faits portent exécutant, ordonnateur, `causation_id` et `correlation_id` (l'affaire « enquête sur le raid »). Les messages sont stockés en identifiants et paramètres typés (A12).

## 6. Perceptions

| Qui apprend | Quoi | Canal | Délai | Granularité |
| --- | --- | --- | --- | --- |
| J | L'enquête ; ce que SS lui dit | Avis public, rumeur, rapport de SS | Quasi instantané dans la zone ; délai organisationnel (paramètre à sourcer) | Individu |
| K, Q | L'offre de J, ses déclarations, ses écarts | Témoin, rapport, enregistrements | Quasi instantané dans la zone | Individu pour Q (PNJ proche d'un joueur) ; organisation sinon |
| SS | Anomalies, écarts avec les enregistrements, traces du butin | Enregistrements d'AS, témoins, comportement | Délai organisationnel d'analyse (paramètre à sourcer) ; entre zones, délai de la lumière | Organisation |
| AS | Mêmes éléments s'il enquête | Mêmes | Mêmes | Organisation |
| Équipage | Les actes de J | Témoin | Nul | Individu (PNJ proches d'un joueur) |
| X, F1 | Qu'on les met en cause | Message, rumeur | Délai social ou diplomatique (paramètre à sourcer) | Individu ou organisation |
| PS | Qu'un capitaine aide l'enquête, puis l'issue | Rumeur | Délai social (paramètre à sourcer) | Cohorte, pour les seuls faits notables (seuil défini en données ; `2026-11-20-format-des-faits.md` §4, point 2) |

## 7. Échelles touchées et conséquences

| Échelle | Conséquences | Régime temporel |
| --- | --- | --- |
| Individu | J : exposition, arrestation possible ; Q : réputation professionnelle ; X : sanction injuste ; membre fragile : tentation de parler | Réputation : accumulation par fait ; rumeur : dissipation |
| Équipage | Loyauté et complicité mises à l'épreuve ; risque de défection | Loyauté : accumulation |
| Station S | Crédibilité d'AS et de SS ; climat de sécurité | Rumeur : dissipation |
| Faction | F2 : décision sur X ou sur J, relations avec F1 ou X | Enquête : graphe d'assertions |
| Géopolitique | Si la fausse piste vise F1 et est crue : tension F1–F2 (variable d'escalade de C1) | Amplification au-delà du seuil |

## 8. Décisions intéressantes du joueur

| Décision | Arbitrage | Incertitude | Conséquences durables |
| --- | --- | --- | --- |
| Se proposer ou rester discret | Contrôle de l'information contre visibilité | Réaction de K | L'offre est un indice en soi |
| Quoi donner de vrai | Crédibilité contre risque de révéler | Ce que SS sait déjà | Faits vrais livrés, irréversibles |
| Quelle fausse piste | Plausibilité contre dommage causé à un tiers | Cohérence avec les enregistrements d'AS | Innocent mis en cause ; ennemis ; réputation |
| Ouvrir ou non le journal | Preuve de bonne foi contre contenu compromettant | Existence d'une obligation légale | Refus pris comme indice |
| Gérer l'équipage | Paiement, pression ou confiance | Loyauté réelle de chaque membre | Défection, complicité |
| Accepter la surveillance | Rester dans l'enquête contre être observé | Piège éventuel | Traces de ses demandes |
| Quand arrêter | Persévérer contre couper les pertes | Progression de l'attribution | Réputation durable |

## 9. Règles de jeu nécessaires

| Règle (nom provisoire) | Rôle dans le cas | Clé `sources.bib` (statut) |
| --- | --- | --- |
| Attribution progressive | Évolution de la confiance sur l'auteur | `rid2015attributing` (a-verifier ; page à préciser) |
| Anomalie de comportement comme preuve | E7 | `usfa2003firefighter` (consultee ; passages à extraire par JF) |
| Signal coûteux adressé à un public | E3 | `spence1973job`, `gambetta2009codes` (a-verifier ; pages à préciser) |
| Réputation par public et par trait | E9 | `axelrod1984evolution`, `greif1993contract` (a-verifier) |
| Délégation par un tiers (V1) | V1 | `jensen1976theory` (a-verifier ; pertinence à confirmer par JF) |
| Régimes temporels (rumeur, réputation) | E9 | `sterman2000business` (a-verifier) |
| Normes de conflit d'intérêts d'une organisation (A13) | E4 | Source à trouver |
| Statuts de SS : qui engage un consultant | E4 | Source à trouver |
| Recoupement et fiabilité des sources | E7 | Source à trouver |
| Falsification de preuves, droit par juridiction | E6, V7 | Source à trouver |
| Piège (information fausse confiée pour test) | V2 | Source à trouver |
| Informateur au sein d'un équipage | V3 | Pertinence de `hirschman1970exit`, `shils1948cohesion` (a-verifier), citées par la décision `2026-11-20-moral-loyaute-remuneration.md`, à confirmer par JF |
| Enregistrements du trafic d'une station | E7 | Source à trouver |
| Arrestation, saisie, détention | E8 | Source à trouver |
| Inspection et saisie du journal de bord selon la juridiction | V7 | Source à trouver |
| Escalade F1–F2 | E9 | Pertinence de `jervis1978cooperation` (a-verifier) à confirmer par JF ; seuil : paramètre à sourcer |
| Méthode de traçage propre à chaque juridiction (croyances des enquêteurs) | E7 : traces du butin déjà présentes dans la fixture (aucun critère de C4 n'éprouve le traçage : voir C1-T24 et C2-T20) | `clayton1816`, `moser2014towards` (a-verifier ; pages à préciser) ; autres méthodes (dont le prorata) : source à trouver |
| Diffusion des rumeurs et des avis publics | E1, E9 | Source à trouver |

## 10. Primitives et exigences sollicitées

| Élément | Sollicité par |
| --- | --- |
| Se déplacer | J vers SS, vers le lieu d'un indice |
| Observer | E1, E2, E7 |
| Transmettre | E3, E6 |
| Contracter | E3, E4 |
| Dissimuler | E6 |
| Signaler | E3 |
| Régime d'amplification | E9 (si la fausse piste vise F1 et est crue) |
| A1 hasard à compteur | Décision de K, détection, reconnaissance d'une anomalie ; clé (graine, entité, région ou bulle, tick local, type de tirage) |
| A11 ordres et délégation | V1 (variante : passer par un tiers) ; C4-T22 |
| A6, A7 | Rejeu, lots |
| A8 vérité et croyances | Tout le cas |
| A10 primitives composables | E3 : aucune action dédiée |
| A12 | Messages en identifiants |
| A13 normes et valeurs en données | E4 |
| B6 arbitre (variante, réservé) | V9 |

## 11. Critères d'acceptation

Exécution : en lot, sans interface, depuis la fixture de la section 2, pour N graines (N à fixer par JF). Les intentions de J sont rejouées depuis un jeu d'intentions enregistré (donnée de la fixture) ; les PNJ émettent les leurs par leurs propres règles.

| Identifiant | Exigence | Critère vérifiable |
| --- | --- | --- |
| C4-T01 | A1, A6, A7 | Deux exécutions de même graine produisent des journaux identiques (mêmes identifiants, même empreinte de fin par région). |
| C4-T02 | A6 | L'état reconstruit depuis un instantané pris avant l'offre, puis rejoué, est identique à celui du rejeu complet. |
| C4-T03 | A10 | Aucun type de fait ni d'intention n'est dédié à « se proposer comme enquêteur » ; l'ensemble des types d'intentions du cas est inclus dans celui des primitives (contracter, transmettre, signaler, observer, dissimuler, se déplacer). Une intention qui ne se compose pas de primitives est refusée et journalisée comme action non couverte (décision `2026-11-20-arbitrages-cas-usage.md`, §4). |
| C4-T04 | A8 | Toute assertion du graphe de SS est tracée jusqu'à un fait `assertion.learned` dont SS est l'observateur. Test métamorphique : modifier la vérité cachée (par exemple l'auteur du raid) sans modifier aucun fait de perception ne change aucune intention de K ou de Q. |
| C4-T05 | A8, anomalie | Test par jumeaux : deux exécutions qui ne diffèrent que par des faits cachés (J est l'auteur ou non), avec les mêmes intentions observables de J, produisent des graphes d'assertions de SS identiques ; les anomalies ne naissent que de faits observables. |
| C4-T06 | A8, attribution | La confiance de SS sur J ne varie qu'aux instants de faits de perception ; elle franchit le seuil d'attribution (paramètre à sourcer) seulement après les preuves que la règle requiert. |
| C4-T07 | Journal de bord | Test négatif : aucune intention valide ne modifie ni ne supprime une entrée dont l'auteur est le robot (hypothèse Q1). Toute entrée falsifiée a pour auteur le joueur ; un écart avec les enregistrements d'AS n'apparaît que par un fait de perception produit lors d'un recoupement. |
| C4-T08 | A8, cloisonnement | Deux enquêteurs (SS, AS) ne partagent une information que par un canal avec délai (délais organisationnels, et entre zones délais physiques : décision `2026-11-20-reseaux-portee-limitee.md`) ; les fausses pistes transmises à chacun sont des faits distincts ; une contradiction n'est détectée qu'après un échange. |
| C4-T09 | Délais | Aucune information d'AS n'est connue de SS avant le délai de son canal ; entre zones, au moins le délai de la lumière (décision `2026-11-20-reseaux-portee-limitee.md`). |
| C4-T10 | Délais | J n'apprend ce que SS décide de lui dire qu'après le délai du canal. |
| C4-T11 | A13 | La décision sur le conflit d'intérêts est une fonction des données de normes : avec la variante stricte, l'acceptation est impossible sur toutes les graines ; avec la variante permissive, elle est possible ; aucune règle du moteur ne code ce choix. |
| C4-T12 | A1, A8 | Pour des paramètres non extrêmes (à fixer par JF), les trois issues (fausse piste retenue, J démasqué, dossier sans suite) apparaissent sur N graines ; chaque issue a une chaîne causale complète par `causation_id`. |
| C4-T13 | Mort rare, arrestation, déconnexion | L'arrestation de J est causée par une intention validée de PNJ. Si J est déconnecté, l'arrestation prend la forme d'un mandat en attente (fait) déclenché à sa reconnexion, que date le fait `character.connection_changed` (kind system, passerelle de sessions) : aucun fait de privation de liberté ni de mort ne vise J avant sa reconnexion (décision `2026-11-20-deconnexion.md` pour l'arrestation suspendue et le mandat en attente ; décision `2026-11-20-mort-et-persistance.md` pour la mort rare) ; après le délai long (paramètre à sourcer), la résolution suit les ordres permanents. |
| C4-T14 | Authentification | Aucun fait du cas, et aucun champ `payload` d'intention, ne porte un identifiant de compte utilisateur, de session ou d'appareil (les champs `auth` de l'enveloppe des intentions de joueur, exigés par `schemas/intents/`, restent hors du payload et ne sont jamais copiés dans un fait ; seul le journal de sécurité, séparé du journal des faits et hors rejeu, peut porter des identifiants de session) ; les personnages mis en cause sont désignés par leurs identifiants d'entités du jeu. |
| C4-T15 | B6 | V9, à exécuter quand l'arbitre existe : la traduction ne produit que des intentions structurées ; un corpus de textes hostiles ne produit aucune intention hors de l'ensemble permis et aucune intention non validée ; l'arbitre n'émet aucun fait. |
| C4-T16 | A13, réputation | La réputation de J par public ne change que par des faits de perception ; aucune variable de moralité n'existe dans le moteur. |
| C4-T17 | Modèle d'émission | Aucun fait n'a un acteur pour émetteur ; émetteur et kind de chaque fait sont autorisés par son type ; une écriture non autorisée est refusée et laisse le journal inchangé ; la passerelle de sessions ne peut émettre que `character.connection_changed`. |
| C4-T18 | A12 | Aucun fait ne contient de texte affichable ; un message est un identifiant et des paramètres typés. |
| C4-T19 | A1 | Les tirages sont des fonctions de (graine, entité, région ou bulle, tick local, type de tirage) ; permuter l'ordre de traitement des entités ne change pas l'état final. |
| C4-T20 | Réseaux, robot | V8 : après destruction du robot, seule la part non synchronisée est perdue (négligeable si zone couverte, non négligeable hors couverture) ; la destruction est un fait observable par un tiers. |
| C4-T21 | A8, V3 | Un membre d'équipage qui parle ne transmet que des assertions qu'il détient ; l'information de SS provenant de lui est tracée jusqu'à un fait de perception de canal informateur. |
| C4-T22 | A11, V1 | V1 : lorsque J passe par un tiers, chaque fait exécuté par le tiers a pour exécutant le tiers et pour ordonnateur J ; toute intention du tiers qui référence un ordre inexistant ou non destiné à ce tiers est refusée (test négatif) ; le tiers n'émet que des intentions validées et ne perçoit que ce que ses canaux lui apportent ; SS ne relie l'offre du tiers à J que par des faits de perception dont SS est l'observateur. |

## 12. Questions ouvertes

Les points tranchés par `2026-11-20-arbitrages-cas-usage.md` (C4 se joue sans arbitre, glossaire), par `2026-11-20-deconnexion.md`, par `2026-11-20-faits-systeme-et-securite.md` (faits de connexion, rejets de sécurité), par `2026-11-22-personnage-unique-et-journal-transmis.md` (désormais acceptée), par `2026-11-20-authentification.md` (frontière de sécurité de la tromperie) et par la matrice de couverture mise à jour ne figurent plus ici.

- **Q1 — Altération du journal du robot.** La décision du journal de bord dit que le robot de base tient un journal fidèle et que le joueur peut écrire de fausses entrées ou tenir un second journal. Elle ne dit pas si le joueur peut supprimer ou modifier une entrée du robot. C4-T07 suppose que non.
- **Q2 — Enregistrements de trafic.** Les enregistrements des passages et amarrages tenus par AS ne sont ni un canal ni un type de fait défini. À spécifier.
- **Q3 — Définition d'une anomalie.** Quelles observables comptent comme anomalie, et avec quelle confiance ? C'est le contenu de la règle à sourcer ; `usfa2003firefighter` (consultee) est la référence indiquée par l'architecture §13, dont le contenu n'a pas été vérifié.
- **Q4 — Statuts de SS.** Comment K décide d'engager un consultant ? Aucun modèle de la décision `2026-11-20-gouvernance-statuts.md` ne couvre un service de sécurité.
- **Q5 — Piège.** L'information fausse confiée pour test n'a pas de source.
- **Q6 — Mise en cause d'un innocent.** La représentation des actes graves (architecture §15, PEGI) conditionne l'affichage de E8 ; la simulation reste inchangée.
- **Q7 — Décision de l'arbitre comme fait.** L'architecture §5 dit que toute décision non déterministe, y compris l'arbitrage, est un fait ; la décision `2026-11-20-format-des-faits.md` interdit à l'arbitre d'émettre un fait. Qui écrit le fait de traduction, et de quel kind ? Ne concerne que V9 (phase 6).
- **Q8 — Termes absents de `docs/glossaire.md`.** Enquête, enquêteur, anomalie, fausse piste, conflit d'intérêts, piège, inspection, arrestation.
- **Q9 — Paramètres à sourcer.** Réputation initiale de J, loyauté du membre fragile, seuil d'attribution, confiance attachée à chaque type d'anomalie, délais organisationnels et sociaux, délai long de résolution sans le joueur, ressources de SS, probabilités de détection, seuil de l'escalade, seuil des faits notables (défini en données ; `2026-11-20-format-des-faits.md` §4, point 2), nombre de graines N.
- **Q10 — Notes libres du journal de bord.** La décision `2026-11-20-journal-de-bord.md` prévoit que le joueur remplit son journal de « notes libres, hypothèses, ambitions », alors qu'aucun fait ne porte de texte affichable (A12). Comment une note libre du joueur est-elle représentée ? Question non résolue ici.
